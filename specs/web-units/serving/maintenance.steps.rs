//! The steps of `maintenance.feature`, carried out against
//! `src/crates/web/src/serving/maintenance.rs` laid over the application as the composition root
//! builds it (`src/crates/web/src/serving/server.rs`), with the site's own events, over Postgres,
//! and asked in process. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
//!
//! The composition root does not yet lay what a request meets before the routes: the placing, the
//! languages, the themes, what knows the reader and the switch for maintenance wait for whatever
//! first serves the site from a socket. So they are laid here, in the order the site lays them,
//! over the example routes, as `sitemap.steps.rs` lays the placing.
//!
//! The switch is held in memory, since what it is kept in is `file_database_access.feature`'s to
//! say, and a file would be something written outside the scenario's own database. What says who
//! the reader is stands for the sessions: it reads which account the reader is signed in to from
//! a cookie of its own, and asks the application of that account what a session asks, which uses
//! the database as a session does.

// The parts, a module for each.
#[path = "support/maintenance/building_and_readers.rs"]
mod building_and_readers;
#[path = "support/maintenance/example_handlers.rs"]
mod example_handlers;
#[path = "support/maintenance/routes_and_asking.rs"]
mod routes_and_asking;
#[path = "support/maintenance/stand_ins.rs"]
mod stand_ins;
#[path = "support/maintenance/the_switch.rs"]
mod the_switch;
#[path = "support/maintenance/what_came_of_it.rs"]
mod what_came_of_it;

pub use what_came_of_it::carried_out;

use crate::application;
use crate::example_requests;

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::{Arc, LazyLock};

use application::Built;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::{COOKIE, HOST};
use axum::http::{Method, StatusCode};
use axum::routing::{get, post};
use croquetscores_application::aggregate_repository::AggregateRepository;
use croquetscores_application::operations::accounts::signing_in::signed_in_account::SignedInAccountHandler;
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_application::ports::email::email_sender::EmailSender;
use croquetscores_domain::accounts::account::{Account, AccountId, AccountState};
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::events::site_events::SiteEvents;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use croquetscores_web::alerts::database_outage::{DatabaseOutage, TellingTheAdministrator};
use croquetscores_web::email::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::page_words::{speak_to_requests, speaking_in};
use croquetscores_web::page::theme::read_themes;
use croquetscores_web::readers::reader::{Reader, know_the_reader};
use croquetscores_web::serving::assets::{Assets, read_assets};
use croquetscores_web::serving::maintenance::{Maintenance, refuse_while_database_access_is_off};
use croquetscores_web::serving::server::ApplicationEventStore;
use croquetscores_web::serving::site::place_requests;
use cucumber::World;
use example_handlers::{ExamplePage, the_example_command, the_example_page};
use example_requests::ExampleRange;
use sqlx::{Connection, PgConnection};
use stand_ins::{AccountNamed, ClaimsTheRequest, HeldInMemory, KeptSender};

// Where the example routes are mounted. Under /api/ is answered as the API and anything else as a
// page, so which of the two a route is decides only where it is.
const PAGE_PATH: &str = "/example-database";
const API_PATH: &str = "/api/example-command";
/// The API's own route for the status of database access, which is let through to an
/// administrator.
const STATUS_PATH: &str = "/api/site/database-access";

/// The cookie the scenarios' way of telling reads the account the reader is signed in to from.
/// Nothing in `src/crates/web` reads it.
const SIGNED_IN_AS: &str = "spec-signed-in-as";

/// The site's own files, read from where the repository keeps them, which nothing here writes to.
static ASSETS: LazyLock<Arc<Assets>> = LazyLock::new(|| {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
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
    /// the routes laid over them in the order the site lays them: placed on a website, spoken to,
    /// its theme read, refused while access is off, and then its reader known.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the site has already been served, which
    /// an earlier request in the scenario does.
    fn serve(&mut self) {
        let unit_of_work = Arc::clone(&self.built().application().unit_of_work);
        let confirmed = Arc::new(ConfirmedAccounts::new(Arc::clone(&unit_of_work)));
        let command_handled = self.command_handled;
        let registering = self.built().registering();
        registering
            .handle_query(SignedInAccountHandler::new(confirmed))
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
            // Stands for the route of database_status.feature, whose answers are specified there:
            // here only whether it is reached is asked.
            routes = routes.route(
                STATUS_PATH,
                get(|| async { "The status of database access." }),
            );
        }
        let reader: Arc<dyn Reader> = Arc::new(AccountNamed(mediator));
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

// Accounts and readers ------------------------------------------------------------------------

// The switch ------------------------------------------------------------------------------------

// The example routes ------------------------------------------------------------------------------

// Asking ------------------------------------------------------------------------------------------

// What came of it ---------------------------------------------------------------------------------
