//! The steps of `maintenance.feature`, carried out against `rust/crates/web/src/maintenance.rs`
//! laid over the application as the composition root builds it
//! (`rust/crates/web/src/server.rs`), with the site's own events, over Postgres, and asked in
//! process. Not a harness of cargo's: cucumber reads the feature and calls these, and there are
//! no tests besides (`AI.md` section 1).
//!
//! The composition root does not yet lay what a request meets before the routes: the placing, the
//! languages, the themes, what knows the reader and the switch for maintenance wait for whatever
//! first serves the site from a socket. So they are laid here, in the order the TypeScript site
//! lays them, over the example routes, as `sitemap.steps.rs` lays the placing.
//!
//! The switch is held in memory, since what it is kept in is `file_database_access.feature`'s to
//! say, and a file would be something written outside the scenario's own database. What says who
//! the reader is stands for the sessions, which are not in Rust yet: it reads which account the
//! reader is signed in to from a cookie of its own, and asks the application for that account's
//! profile, which is what the TypeScript site asks of a session, and which uses the database as a
//! session does.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Included under names the steps beneath never use themselves, as server.steps.rs does, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's, wherever its file is.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::str::FromStr;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use application::Built;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::header::{COOKIE, HOST};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::command::Stamp;
use croquetscores_application::command_handler::CommandHandler;
use croquetscores_application::database_access::{DatabaseAccess, DatabaseAccessState};
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::failure::Failure;
use croquetscores_application::handled_requests::HandledRequests;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::account_profile::{
    AccountProfile, AccountProfileHandler,
};
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::postgres_handled_requests::PostgresHandledRequests;
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_web::assets::{Assets, read_assets};
use croquetscores_web::database_outage::{DatabaseOutage, Log, TellingTheAdministrator};
use croquetscores_web::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::language::{speak_to_requests, speaking_in};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::maintenance::{Maintenance, refuse_while_database_access_is_off};
use croquetscores_web::reader::{Reader, SignedInReader, know_the_reader};
use croquetscores_web::requested_at::RequestedAt;
use croquetscores_web::server::ApplicationEventStore;
use croquetscores_web::site::place_requests;
use croquetscores_web::theme::read_themes;
use cucumber::{World, given, then, when};
use example_requests::{ExampleCommand, ExampleCommandValidator, ExampleRange};
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection};

// Where the example routes are mounted. Under /api/ is answered as the API and anything else as a
// page, so which of the two a route is decides only where it is.
const PAGE_PATH: &str = "/example-database";
const API_PATH: &str = "/api/example-command";
/// The API's own route for the status of database access, which is let through to an
/// administrator.
const STATUS_PATH: &str = "/api/site/database-access";

/// The cookie the scenarios' way of telling reads the account the reader is signed in to from.
/// Nothing in `rust/crates/web` reads it.
const SIGNED_IN_AS: &str = "spec-signed-in-as";

/// The site's own files, read from where the repository keeps them, which nothing here writes to.
static ASSETS: LazyLock<Arc<Assets>> = LazyLock::new(|| {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    Arc::new(read_assets(std::path::Path::new(folder)).expect("the site's files read"))
});

type Accounts = AggregateRepository<AccountState, Arc<ApplicationEventStore<SiteEvents>>>;

fn accounts_of(built: &Built<SiteEvents>) -> Arc<Accounts> {
    Arc::new(AggregateRepository::new(
        Arc::clone(&built.application().event_store),
        |id: AccountId, events: &[Event]| {
            Account::from_stream(id, events).map_err(|failure| failure.code().into())
        },
    ))
}

/// English, which is what the site's pages are said in here, since the reader asks for nothing
/// else.
///
/// # Panics
///
/// Where English has no words for `key`, as `Speaking::say` says.
fn words(key: &str) -> String {
    speaking_in(&ENGLISH, &[]).say(key, &HashMap::new())
}

/// The switch, held in memory, and as the script leaves it: turned off at a moment, with the return
/// expected some minutes after.
#[derive(Debug)]
struct HeldInMemory(Mutex<DatabaseAccessState>);

impl Default for HeldInMemory {
    fn default() -> Self {
        Self(Mutex::new(DatabaseAccessState::On))
    }
}

#[async_trait]
impl DatabaseAccess for HeldInMemory {
    async fn current(&self) -> DatabaseAccessState {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Turns the switch off at `at`, with the return expected `minutes` after.
    ///
    /// # Panics
    ///
    /// Where `minutes` are so many that the moment of the return cannot be counted in milliseconds.
    async fn turn_off(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the scenarios give whole minutes; what else may be given is the switch's own \
                      feature's"
        )]
        let back = ReadOnlyDate::from_millis(at.to_millis() + (minutes as i64) * 60 * 1000)?;
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = DatabaseAccessState::Off {
            turned_off_at: at,
            expected_back_at: back,
            words: words.map(str::to_owned),
        };
        Ok(())
    }

    /// Turns the switch off as `turn_off` does, whether it was on or not.
    ///
    /// # Panics
    ///
    /// As `turn_off` does: where `minutes` are so many that the moment of the return cannot be
    /// counted in milliseconds.
    async fn turn_off_if_on(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        self.turn_off(minutes, at, words).await
    }

    async fn move_return(
        &self,
        _minutes: f64,
        _at: ReadOnlyDate,
        _words: Option<&str>,
    ) -> Result<(), Failure> {
        Err("No scenario here moves the return.".into())
    }

    async fn turn_on(&self) -> Result<(), Failure> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = DatabaseAccessState::On;
        Ok(())
    }
}

/// Says who the reader is as the sessions will: the account named by the scenarios' cookie, asked
/// of the application, which asks the database.
struct ProfileOfTheAccount(Arc<Mediator>);

#[async_trait]
impl Reader for ProfileOfTheAccount {
    /// The reader signed in to the account the scenarios' cookie names, where it has a profile.
    ///
    /// # Panics
    ///
    /// Where the account the cookie names has a profile and yet is not written as an account's id,
    /// or as `Mediator::query` does: where a behaviour or the profile's handler panics.
    async fn reader_of(
        &self,
        asked: &Parts,
        _said_back: &mut HeaderMap,
    ) -> Result<Option<SignedInReader>, Failure> {
        let Some(account) = cookie(&asked.headers, SIGNED_IN_AS) else {
            return Ok(None);
        };
        let profile = self
            .0
            .query(AccountProfile {
                account: account.to_owned(),
            })
            .await?;
        Ok(profile.map(|profile| SignedInReader {
            account: AccountId::from_str(account).expect("an account's id"),
            has_password: profile.has_password,
            is_administrator: profile.is_administrator,
        }))
    }
}

fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(named, value)| (named == name).then_some(value))
}

/// A handler of the example command that remembers it as handled, as a command that mints something
/// does, so that a command carried out leaves a row behind.
struct ClaimsTheRequest(Arc<UnitOfWork>);

#[async_trait]
impl CommandHandler for ClaimsTheRequest {
    type Command = ExampleCommand;

    async fn handle(&self, command: &ExampleCommand) -> Result<String, Failure> {
        use croquetscores_application::command::Command;
        let at = command.stamp().requested_at();
        PostgresHandledRequests::new(Arc::clone(&self.0))
            .claim("an example request", at)
            .await?;
        Ok("handled".to_owned())
    }
}

/// Sends nothing anywhere: it keeps what it is handed.
#[derive(Debug, Default)]
struct KeptSender(Mutex<Vec<OutgoingEmail>>);

#[async_trait]
impl EmailSender for KeptSender {
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(email);
        Ok(())
    }
}

// What goes wrong with telling the administrator is not what these scenarios are about.
struct LogNothing;

impl Log for LogNothing {
    fn error(&self, _failure: &Failure, _message: &str) {}
}

/// What the example page is handed: what it reads with, and what tells the administrator when what
/// it reads with cannot reach the database, as the answer to a failure will (`errors.ts`, being
/// converted beside this).
#[derive(Clone)]
struct ExamplePage {
    unit_of_work: Arc<UnitOfWork>,
    outage: Arc<DatabaseOutage>,
}

async fn the_example_page(State(page): State<ExamplePage>, request: Request) -> Response {
    let read = page
        .unit_of_work
        .in_read_only_transaction(|| async {
            let mut connection = page.unit_of_work.connection()?;
            sqlx::query("select 1").execute(connection.get()).await?;
            Ok::<_, Failure>(())
        })
        .await;
    if read.is_ok() {
        "<p>The example page.</p>".into_response()
    } else {
        page.outage.tell(request.extensions(), Arc::new(LogNothing));
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "The example page could not read the database.",
        )
            .into_response()
    }
}

// The range is given after the question mark, as start and end, since nothing here reads a form.
/// A route that sends the example command for the range it is given after the question mark.
///
/// # Panics
///
/// As `Mediator::send` does: where a behaviour or the example command's handler panics.
async fn the_example_command(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Response {
    let mut range = ExampleRange::default();
    for (name, value) in request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
    {
        let value = value.parse().ok();
        match name {
            "start" => range.start = value,
            "end" => range.end = value,
            _ => {}
        }
    }
    let stamp = Stamp::new(requested_at.moment(), None);
    match mediator.send(ExampleCommand::new(stamp, range)).await {
        Ok(answer) => answer.into_response(),
        Err(failure) => (StatusCode::INTERNAL_SERVER_ERROR, failure.to_string()).into_response(),
    }
}

/// What the site answered, as far as these steps read it.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    body: String,
}

/// A scenario of the site while database access is turned off: the application it built, the
/// switch, what was sent to the administrator, the accounts and the reader, the example routes, and
/// what the site answered.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own"
)]
#[derive(Debug, Default, World)]
struct Maintained {
    built: Option<Built<SiteEvents>>,
    access: Arc<HeldInMemory>,
    sender: Arc<KeptSender>,
    outage: Option<Arc<OutageOf>>,
    /// Each account the scenario made, by its email address.
    accounts: HashMap<String, AccountId>,
    signed_in_as: Option<AccountId>,
    /// Whether the example command has a handler, which is registered as the site is served, since
    /// it needs nothing the scenario says after.
    command_handled: bool,
    // The routes the scenario has said there are, in the order it said them.
    page: bool,
    api_route: bool,
    status_route: bool,
    range: Option<ExampleRange>,
    /// The connection the database is watched from, and the moment it was when the watching began.
    watching: Option<(PgConnection, String)>,
    answered: Option<Answered>,
}

// A wrapper, since what tells the administrator holds a writer and a sender that say nothing of
// themselves.
struct OutageOf(Arc<DatabaseOutage>);

impl std::fmt::Debug for OutageOf {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DatabaseOutage")
    }
}

impl Maintained {
    /// The application the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    /// The moment the server's clock reads, which the switch is turned off at, as the script turns
    /// it off at the moment it is run.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the server's clock reads a moment the
    /// site cannot hold.
    fn now(&mut self) -> ReadOnlyDate {
        let reading = (self.built().clock().clock())();
        ReadOnlyDate::from_millis(reading.timestamp().as_millisecond()).expect("a moment")
    }

    fn outage(&mut self) -> Arc<DatabaseOutage> {
        if self.outage.is_none() {
            let writer = WebEmailWriter::new(
                vec![ENGLISH.clone()],
                SendingEmails {
                    from_name: "Croquet Scores".to_owned(),
                },
            );
            let outage = DatabaseOutage::new(TellingTheAdministrator {
                administrator: Some("administrator@example.com".to_owned()),
                from: "site@example.com".to_owned(),
                interval_minutes: NonZeroU32::new(30).expect("not nought"),
                writer: Arc::new(writer),
                sender: Arc::clone(&self.sender) as Arc<dyn EmailSender>,
            });
            self.outage = Some(Arc::new(OutageOf(Arc::new(outage))));
        }
        Arc::clone(&self.outage.as_ref().expect("made above").0)
    }

    /// The site, put together from what the scenario said, with the layers a request meets before
    /// the routes laid over them in the order the TypeScript site lays them: placed on a website,
    /// spoken to, its theme read, refused while access is off, and then its reader known.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the site has already been served, which
    /// an earlier request in the scenario does.
    fn serve(&mut self) {
        let unit_of_work = Arc::clone(&self.built().application().unit_of_work);
        let accounts = accounts_of(self.built());
        let command_handled = self.command_handled;
        let registering = self.built().registering();
        registering
            .handle_query(AccountProfileHandler::new(accounts))
            .expect("registered");
        if command_handled {
            registering
                .handle_command(ClaimsTheRequest(Arc::clone(&unit_of_work)))
                .expect("registered");
        }
        let mediator = self.built().mediator();
        let outage = self.outage();

        let mut routes = Router::new();
        if self.page {
            routes = routes.route(
                PAGE_PATH,
                get(the_example_page).with_state(ExamplePage {
                    unit_of_work,
                    outage,
                }),
            );
        }
        if self.api_route {
            routes = routes.route(API_PATH, post(the_example_command));
        }
        if self.status_route {
            // Stands for the route of databaseStatus.feature, which is not in Rust yet: what it
            // answers is its own, and here only whether it is reached is asked.
            routes = routes.route(
                STATUS_PATH,
                get(|| async { "The status of database access." }),
            );
        }
        let reader: Arc<dyn Reader> = Arc::new(ProfileOfTheAccount(mediator));
        let config = &self.built().application().config;
        let administrator_email_address = config.administrator_email_address.clone();
        let routes = know_the_reader(routes, Arc::clone(&reader));
        let routes = refuse_while_database_access_is_off(
            routes,
            Maintenance {
                access: Arc::clone(&self.access) as Arc<dyn DatabaseAccess>,
                administrators: reader,
                also_served: Vec::new(),
                assets: Arc::clone(&ASSETS),
                administrator_email_address,
                version: None,
            },
        );
        let routes = place_requests(
            speak_to_requests(read_themes(routes), vec![ENGLISH.clone()]),
            &[],
        );
        self.built().mount(routes);
    }

    /// Serves the site and asks it for `address` with `method`, as the reader the scenario signed
    /// in, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where `address` is not one a request can be made for, or where the scenario has not built
    /// the application, the site has already been served, which an earlier request in the scenario
    /// does, the database's address cannot be found, or the answer cannot be read as text.
    async fn ask(&mut self, method: Method, address: String) {
        self.serve();
        let mut request = Request::builder()
            .method(method)
            .uri(address)
            .header(HOST, "croquetscores.com");
        if let Some(account) = &self.signed_in_as {
            request = request.header(COOKIE, format!("{SIGNED_IN_AS}={}", account.value()));
        }
        let request = request
            .body(Body::empty())
            .expect("The request could not be made.");
        self.begin_watching().await;
        let response = self.built().ask(request).await;
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("The answer could not be read.");
        self.answered = Some(Answered {
            status,
            body: String::from_utf8(body.to_vec()).expect("The answer is not text."),
        });
    }

    /// Watched from a connection of the scenario's own, which is left out of what is counted, and
    /// which is held until the counting is done: one let go would be seen going idle after the
    /// watching began. Where the database cannot be reached there is nothing to watch.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, the database's address cannot be found, as
    /// `ScenarioDatabase::url` says, or the database is reached and cannot say the moment.
    async fn begin_watching(&mut self) {
        let url = self.built().database().url();
        let Ok(mut connection) = PgConnection::connect(&url).await else {
            return;
        };
        let since: String = sqlx::query_scalar("select clock_timestamp()::text")
            .fetch_one(&mut connection)
            .await
            .expect("the moment");
        self.watching = Some((connection, since));
    }

    /// What the site answered the last time it was asked.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked for.
    fn answered(&self) -> &Answered {
        self.answered.as_ref().expect("Nothing has been asked for.")
    }

    /// Saves `account` to the site's events.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the account cannot be saved.
    async fn keep(&mut self, account: &mut Account) {
        let unit_of_work = Arc::clone(&self.built().application().unit_of_work);
        let accounts = accounts_of(self.built());
        unit_of_work
            .in_transaction(|| accounts.save(account))
            .await
            .expect("the account kept");
    }

    /// The account the scenario made for `address`, as the site's events have it now.
    ///
    /// # Panics
    ///
    /// Where the scenario made no account for `address`, has not built the application, or the
    /// account cannot be read or is not there.
    async fn account_at(&mut self, address: &str) -> Account {
        let id = self
            .accounts
            .get(address)
            .unwrap_or_else(|| panic!("{address} has no account."))
            .clone();
        let unit_of_work = Arc::clone(&self.built().application().unit_of_work);
        let accounts = accounts_of(self.built());
        unit_of_work
            .in_read_only_transaction(|| accounts.load(&id))
            .await
            .expect("the account read")
            .expect("the account is there")
    }
}

// Building it ---------------------------------------------------------------------------------

/// Builds the application as the site runs it, over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or the
/// application cannot be built over it as the site.
#[given(expr = "the application is built with the site's own events and read models")]
async fn the_application_is_built(world: &mut Maintained) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

/// Sets the server's clock to read `moment`.
///
/// # Panics
///
/// Where the scenario has not built the application, or `moment` cannot be read as a moment, as
/// `ScenarioClock::reads` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the server's clock reads {string}")]
fn the_servers_clock_reads(world: &mut Maintained, moment: String) {
    world.built().clock().reads(&moment);
}

// Accounts and readers ------------------------------------------------------------------------

/// Registers and confirms an account for `address` at the moment the server's clock reads, and
/// keeps it.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, `address` is not an email address, or the account cannot be confirmed or kept.
/// Otherwise never in practice: only where `Account::confirm` or `Account::register` does, and each
/// says why it does not.
#[given(expr = "{string} has an account, confirmed")]
async fn has_an_account_confirmed(world: &mut Maintained, address: String) {
    let at = world.now();
    let id = AccountId::mint();
    let mut account = Account::register(
        id.clone(),
        &EmailAddress::new(&address).expect("an email address"),
        &format!("a hash of {address}"),
        at,
    );
    account
        .confirm(
            &PersonName::new("Sam Someone").expect("a name"),
            Some("a password hash"),
            at,
        )
        .expect("confirmed");
    world.keep(&mut account).await;
    world.accounts.insert(address, id);
}

/// Gives the account for `address` the role called `role`, and keeps it.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, there is no role called `role`, the scenario made no account for `address`, or the
/// account cannot be read, given the role or kept. Otherwise never in practice: only where
/// `Account::add_role` does, and it says why it does not.
#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Maintained, address: String, role: String) {
    let at = world.now();
    let role = Role::from_str(&role.to_lowercase().replace(' ', "-"))
        .unwrap_or_else(|_| panic!("There is no role called {role}."));
    let mut account = world.account_at(&address).await;
    account
        .add_role(role, &AccountId::mint(), at)
        .expect("given");
    world.keep(&mut account).await;
}

/// Has every request from now on come from the reader signed in to the account for `address`.
///
/// # Panics
///
/// Where the scenario made no account for `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader is signed in as {string}")]
fn the_reader_is_signed_in_as(world: &mut Maintained, address: String) {
    let id = world
        .accounts
        .get(&address)
        .unwrap_or_else(|| panic!("{address} has no account."))
        .clone();
    world.signed_in_as = Some(id);
}

// The switch ------------------------------------------------------------------------------------

/// Turns database access off at the moment the server's clock reads, for `minutes`.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, or the return `minutes` after it is one the site cannot hold.
#[given(expr = "database access is turned off for {int} minutes")]
async fn database_access_is_turned_off(world: &mut Maintained, minutes: u32) {
    let at = world.now();
    world
        .access
        .turn_off(f64::from(minutes), at, None)
        .await
        .expect("turned off");
}

#[given(expr = "database access is turned on")]
async fn database_access_is_turned_on(world: &mut Maintained) {
    world.access.turn_on().await.expect("turned on");
}

/// The database, taken away the way a database is lost: it stops accepting connections, and the
/// ones it has are ended. Done to the real database rather than to a stand-in, as the TypeScript
/// harness does it (`specs/web-units/support/databaseOutage.ts`), so that the site is held to what
/// Postgres says when it is down. Each scenario has a database of its own, so taking it away is
/// nobody else's loss, and it is dropped once the scenario is over all the same.
///
/// # Panics
///
/// Where the scenario has not built the application, the database's address cannot be found or
/// read, or the database server cannot be reached or will not close the database to connections or
/// end the ones it has.
#[given(expr = "the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut Maintained) {
    let name = world.built().database().name().to_owned();
    // Asked of the server rather than of the scenario's database, which Postgres will not close to
    // connections from inside, at the database every server has.
    let server: PgConnectOptions = world
        .built()
        .database()
        .url()
        .parse()
        .expect("the database's address");
    let mut connection = PgConnection::connect_with(&server.database("postgres"))
        .await
        .expect("the server reached");
    // The name is the harness's own making, never anything a scenario says.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "alter database \"{name}\" with allow_connections false"
    )))
    .execute(&mut connection)
    .await
    .expect("the database closed to connections");
    sqlx::query("select pg_terminate_backend(pid) from pg_stat_activity where datname = $1")
        .bind(&name)
        .execute(&mut connection)
        .await
        .expect("the connections ended");
}

// The example routes ------------------------------------------------------------------------------

/// Registers the example command's validator with the application.
///
/// # Panics
///
/// Where the scenario has not built the application, or the example command already has a
/// validator.
#[given(expr = "a validator registered for the example command")]
fn a_validator_for_the_example_command(world: &mut Maintained) {
    world
        .built()
        .application()
        .validation
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

#[given(expr = "a handler registered for the example command")]
fn a_handler_for_the_example_command(world: &mut Maintained) {
    world.command_handled = true;
}

#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_example_api_route(world: &mut Maintained) {
    world.api_route = true;
}

#[given(expr = "an example page that reads from the database")]
fn an_example_page(world: &mut Maintained) {
    world.page = true;
}

#[given(expr = "the route for the status of database access")]
fn the_route_for_the_status(world: &mut Maintained) {
    world.status_route = true;
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut Maintained) {
    world.range = Some(ExampleRange::default());
}

/// Has the example range start at `start`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Maintained, start: i64) {
    world.range.as_mut().expect("No example range.").start = Some(start);
}

/// Has the example range end at `end`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut Maintained, end: i64) {
    world.range.as_mut().expect("No example range.").end = Some(end);
}

// Asking ------------------------------------------------------------------------------------------

/// Sends the example range to the example API route, after the question mark.
///
/// # Panics
///
/// Where no example range has been given, or as `ask` does: where the scenario has not built the
/// application, the site has already been served, which an earlier request in the scenario does,
/// the database's address cannot be found, or the answer cannot be read as text.
#[when(expr = "the example range is sent to the example route")]
async fn the_example_range_is_sent(world: &mut Maintained) {
    let range = world.range.expect("No example range.");
    let mut asked = Vec::new();
    if let Some(start) = range.start {
        asked.push(format!("start={start}"));
    }
    if let Some(end) = range.end {
        asked.push(format!("end={end}"));
    }
    world
        .ask(Method::POST, format!("{API_PATH}?{}", asked.join("&")))
        .await;
}

/// Asks the site for the example page.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, the site has already been
/// served, which an earlier request in the scenario does, the database's address cannot be found,
/// or the answer cannot be read as text.
#[when(expr = "the example page is asked for")]
async fn the_example_page_is_asked_for(world: &mut Maintained) {
    world.ask(Method::GET, PAGE_PATH.to_owned()).await;
}

/// Asks the site for the route for the status of database access.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, the site has already been
/// served, which an earlier request in the scenario does, the database's address cannot be found,
/// or the answer cannot be read as text.
#[when(expr = "the route for the status of database access is asked for")]
async fn the_status_route_is_asked_for(world: &mut Maintained) {
    world.ask(Method::GET, STATUS_PATH.to_owned()).await;
}

// What came of it ---------------------------------------------------------------------------------

/// Checks that the route answered that the site is unavailable.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer's status is not that the site is unavailable.
#[then(expr = "the route answers that the site is unavailable")]
fn the_route_answers_unavailable(world: &mut Maintained) {
    let answered = world.answered();
    assert_eq!(
        answered.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "The route answered {}: {}",
        answered.status,
        answered.body
    );
}

/// Checks the code of the error the answer gives.
///
/// # Panics
///
/// Where nothing has been asked for, the answer is not JSON, or it gives no error or another code
/// than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer says {string}")]
fn the_answer_says(world: &mut Maintained, code: String) {
    let answer: serde_json::Value =
        serde_json::from_str(&world.answered().body).expect("The answer is not JSON.");
    assert_eq!(answer["error"].as_str(), Some(code.as_str()));
}

/// Checks that the page says the site is down for maintenance.
///
/// # Panics
///
/// Where nothing has been asked for, English has no words for maintenance, or the page does not say
/// them.
#[then(expr = "the page says the site is down for maintenance")]
fn the_page_says_maintenance(world: &mut Maintained) {
    assert!(
        world.answered().body.contains(&words("errors.maintenance")),
        "The page does not say the site is down for maintenance."
    );
}

/// Checks that the page does not say the site is down for maintenance.
///
/// # Panics
///
/// Where nothing has been asked for, English has no words for maintenance, or the page says them.
#[then(expr = "the page does not say the site is down for maintenance")]
fn the_page_does_not_say_maintenance(world: &mut Maintained) {
    assert!(
        !world.answered().body.contains(&words("errors.maintenance")),
        "The page says the site is down for maintenance."
    );
}

/// Told by the database itself: no connection to it but the one watching has begun a query, or
/// been opened, since the watching began. What a backend is doing is known to the server the moment
/// it changes, unlike its counts, which are sent on only now and then.
///
/// # Panics
///
/// Where the database was not being watched, cannot say what it was asked, or was asked something
/// since the watching began.
#[then(expr = "the database was asked nothing")]
async fn the_database_was_asked_nothing(world: &mut Maintained) {
    let (mut connection, since) = world
        .watching
        .take()
        .expect("The database was not being watched.");
    let asked: i64 = sqlx::query_scalar(
        "select count(*) from pg_stat_activity
          where datname = current_database() and pid <> pg_backend_pid()
            and (backend_start >= $1::timestamptz or state_change >= $1::timestamptz)",
    )
    .bind(&since)
    .fetch_one(&mut connection)
    .await
    .expect("what the database was asked");
    assert_eq!(
        asked, 0,
        "{asked} connection(s) asked the database something."
    );
}

/// Checks that the database records no request as handled.
///
/// # Panics
///
/// Where the scenario has not built the application, the database cannot be reached, as
/// `ScenarioDatabase::connect` says, or cannot say what it records, or it records a request as
/// handled.
#[then(expr = "no request is recorded as handled")]
async fn no_request_is_recorded_as_handled(world: &mut Maintained) {
    let mut connection = world.built().database().connect().await;
    let handled: i64 = sqlx::query_scalar("select count(*) from handled_requests")
        .fetch_one(&mut connection)
        .await
        .expect("the handled requests");
    assert_eq!(handled, 0, "{handled} request(s) are recorded as handled.");
}

/// Checks that nothing was sent to the administrator, once what tells them has settled.
///
/// # Panics
///
/// Where an email was sent to the administrator.
#[then(expr = "no email is sent to the administrator")]
async fn no_email_is_sent(world: &mut Maintained) {
    world.outage().settled().await;
    let sent = world
        .sender
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len();
    assert_eq!(sent, 0, "{sent} email(s) were sent.");
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Maintained::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(world) = world {
                    world.watching = None;
                    if let Some(built) = world.built.take() {
                        built.discard().await;
                    }
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/maintenance.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
