//! The application as the composition root builds it (`rust/crates/web/src/server.rs`), for the
//! scenarios about what the web tier puts together, and what they need of it: the example events
//! or the site's own, a database of the scenario's own, the settings it is told besides what every
//! scenario's is, the test control's token where it is given one, the projections it adds once the
//! application is built, the routes it mounts, the server's clock and the zone it is in, what the
//! site logged, the site started again with a setting changed, and a way to ask the site as a
//! reader would. What a later feature needs beyond these comes with that feature and the scenarios
//! that hold it.
//!
//! The site is served as the composition root serves it, errors and all, in English, to a reader
//! nobody has signed in as, unless the scenario serves the public pages, when the reader is told by
//! the session their cookie names, as the site tells it. The administrator is told of a failure,
//! and of the database being out of reach, as the site tells them, by the site's own email writer,
//! and the emails are handed to a stand-in sender that keeps them for the scenario to ask of, and
//! fails or holds on when it is told to.
//!
//! The scenario's database can be taken away and given back, the way a database is lost: it stops
//! accepting connections, and the ones it has are ended. It is done to the real database rather
//! than to a stand-in for it, as `specs/web-units/support/databaseOutage.ts` does it, so that the
//! site is held to what Postgres actually says when it is down, and not to what a stand-in was made
//! to say. Only ever to the scenario's own database, which the harness named and made
//! (`database.rs`), so taking it away is nobody else's loss, and never by stopping the server.
//!
//! Included by the steps of every feature that builds the application. It defines no steps: a step
//! belongs to one world, and each feature has its own, so a feature's steps keep a `Built` in their
//! world and say "the application is built" by standing one up here. The runner that includes this
//! includes the infrastructure's `database.rs` as `scenario_database` beside it, and `clock.rs` as
//! `scenario_clock`.
use std::collections::HashMap;
use std::future::pending;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::header::HOST;
use axum::http::{HeaderValue, Request};
use axum::response::Response;
use croquetscores_application::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::email_writer::EmailWriter;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::projection::Projection;
use croquetscores_application::server_log::Severity;
use croquetscores_application::sessions::Sessions;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_web::assets::{Assets, read_assets};
use croquetscores_web::database_outage::DatabaseOutage;
use croquetscores_web::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::error_report::EmailedErrorReport;
use croquetscores_web::errors::{ErrorMapping, Logger};
use croquetscores_web::help_library::HelpLibrary;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::public::{PublicPages, register_public_pages};
use croquetscores_web::reader::{NobodySignedIn, Reader};
use croquetscores_web::server::{
    Application, Serving, build_application, build_application_with,
    give_the_accounts_their_operations, give_the_admin_its_administration,
    give_the_admin_its_competitions, give_the_admin_its_lists, give_the_admin_its_notes,
    give_the_admin_its_players, give_the_admin_its_teams, give_the_admin_its_tournaments,
    give_the_api_its_operations, give_the_api_keys_their_operations, give_the_control_accounts,
    give_the_control_tournaments, give_the_help_its_search, give_the_home_page_its_operations,
    give_the_notes_and_commentaries_their_operations, give_the_search_its_operations,
    give_the_sitemap_its_operations, give_the_tournament_pages_their_operations, report_failures,
    repository_root, router, signed_links, signing_in, tell_of_outages,
};
use croquetscores_web::session::ReaderFromSessions;
use croquetscores_web::test_locale::offered_with;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tower::ServiceExt;

use crate::scenario_clock::ScenarioClock;
use crate::scenario_database::ScenarioDatabase;

/// The example events the application is built with: one kind, kept under a name no event of the
/// site has, saying only what it is called. They mean nothing, which is the point: what is said of
/// keeping and projecting them is said of the application's store, whatever it keeps.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExampleEvents;

impl EventRegistry for ExampleEvents {
    type Event = String;

    fn write_down(&self, event: &String) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: "example".to_owned(),
            data: json!({ "called": event }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<String, Refused> {
        kept.data["called"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| Refused::new("EventStore.UnknownEvent", "An example with no name."))
    }
}

type Projections = Arc<Mutex<Vec<Arc<dyn Projection<String>>>>>;

/// The scenario's projections, which the application's store is given once, when it is built, and
/// which hands each append to whatever the scenario has added since: a projection is said after the
/// application is built, as a Background, and a store's projections are fixed when it is made.
struct TheScenarios(Projections);

#[async_trait]
impl Projection<String> for TheScenarios {
    /// Hands the append to every projection the scenario has added, in the order they were added.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the scenario's projections.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[String],
    ) -> Result<(), Failure> {
        // Copied out, so that the list is not held while a projection waits on the database.
        let projections = self.0.lock().expect("the projections").clone();
        for projection in projections {
            projection.project(stream, first_event, events).await?;
        }
        Ok(())
    }
}

/// What the site is told, among everything the loader insists on before it will answer at all,
/// rather than what the `.env` of whoever runs the scenarios says: what a scenario finds should not
/// depend on whose computer it ran on.
/// A scenario's own settings are laid over these, for what a feature is about, such as whether
/// search engines are welcome.
///
/// The switch for database access is kept beside the scenario's database, in a file named for it,
/// rather than where the site keeps it, which is the root of the checkout the scenarios are run in:
/// a scenario that turns access off would otherwise turn it off for whoever runs the site there.
///
/// # Panics
///
/// Where the path of this machine's temporary folder is not in UTF-8, or where the database's
/// address cannot be told, as `ScenarioDatabase::url` says.
fn the_settings(database: &ScenarioDatabase, own: &[(&str, &str)]) -> HashMap<String, String> {
    let access = switch_of(database);
    let access = access.to_str().expect("a path in UTF-8");
    let mut settings: Vec<(&str, &str)> = vec![("DATABASE_ACCESS_FILE", access)];
    settings.extend_from_slice(own);
    the_settings_over(&database.url(), &settings)
}

/// Where the switch for database access of the site over `database` is kept.
fn switch_of(database: &ScenarioDatabase) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("{}.database-access", database.name()))
}

/// Apart from `the_settings`, for a site started over a database the scenario did not make, which
/// is named and never made.
fn the_settings_over(database_url: &str, own: &[(&str, &str)]) -> HashMap<String, String> {
    [
        ("DATABASE_URL", database_url),
        ("SESSION_COOKIE_SECRET", "not a secret"),
        ("TOKEN_SIGNING_KEY", "not a key"),
        ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
        ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
        ("ADMINISTRATOR_EMAIL_ADDRESS", "administrator@example.com"),
        ("ADMINISTRATOR_EMAIL_FROM_NAME", "The administrator"),
    ]
    .into_iter()
    .chain(own.iter().copied())
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

/// The salt the old site added to every password, as a site given the test control's token is told
/// it: the scenarios' own, as the TypeScript specs' is, so that an account brought over can be
/// made and checked whether or not whoever runs them has the real one, which is a secret and is
/// never needed.
const OLD_SITE_SALT_FOR_SCENARIOS: &str = "the old site's site-wide salt";

/// The site's own files, read once for every scenario, since they are the same for each and are
/// only read.
static ASSETS: LazyLock<Arc<Assets>> = LazyLock::new(|| {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets");
    Arc::new(read_assets(&folder).expect("the site's files read"))
});

/// A line the site logged: how severe it was, what it said, and what it carried. Not every
/// feature that builds the application asks what was logged, nor all of what a line holds.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Logged {
    /// How severe it was.
    pub severity: Severity,
    /// What it said.
    pub message: String,
    /// What it carried.
    pub details: Value,
}

/// What the site logs, kept for the scenario to ask of, rather than written where the server's
/// logger writes.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<Logged>>>);

impl Logger for Kept {
    /// Keeps the line for the scenario to ask of.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the log.
    fn write(&self, severity: Severity, message: &str, details: Value) {
        self.0.lock().expect("the log").push(Logged {
            severity,
            message: message.to_owned(),
            details,
        });
    }
}

/// Sends nothing anywhere: it keeps what it is handed, as the site's sender would have sent it,
/// fails while a scenario says emails cannot be sent, and never finishes while it says they are
/// held up.
#[derive(Default)]
struct KeptEmails {
    sent: Mutex<Vec<OutgoingEmail>>,
    failing: AtomicBool,
    held: AtomicBool,
}

#[async_trait]
impl EmailSender for KeptEmails {
    /// Keeps `email`, unless the scenario has said that emails fail or are held up.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the emails kept.
    async fn send(&self, email: OutgoingEmail, _at: ReadOnlyDate) -> Result<(), Failure> {
        // Held for good: what is held is a mail provider that does not answer, and a scenario
        // about it is about the reader being answered all the same, so nothing waits for it.
        if self.held.load(Ordering::SeqCst) {
            pending::<()>().await;
        }
        if self.failing.load(Ordering::SeqCst) {
            return Err("The stand-in sender was told to fail.".into());
        }
        self.sent.lock().expect("the emails").push(email);
        Ok(())
    }
}

/// What tells the administrator, as the site was put together with it, which is what a scenario
/// waits on before it asks what was sent.
struct Telling {
    failures: Arc<EmailedErrorReport>,
    outage: Arc<DatabaseOutage>,
}

/// The application as a scenario built it, over a database of the scenario's own, with the example
/// events unless the scenario asked for the site's own.
pub struct Built<R: EventRegistry = ExampleEvents> {
    database: ScenarioDatabase,
    projections: Projections,
    /// The unit of work the application handed its projections, which a scenario's projection is
    /// made over: so that one handed another would fail to find the append's transaction.
    projected_on: Arc<UnitOfWork>,
    application: Application<R>,
    /// The mediator once the site has been served and it is shared with the routes, after which
    /// nothing more can be registered with it.
    served: Option<Arc<Mediator>>,
    /// What the scenario has mounted, which the site is served with.
    routes: Router<Arc<Mediator>>,
    /// The site as it is served, put together when it is first asked and kept until something more
    /// is mounted, so that a scenario asks one site as a reader does, and not one made again for
    /// each request: what is decided as the site is put together is decided once.
    site: Option<Router>,
    /// What the server's clock reads, and where, which the application is given as its clock,
    /// unless it was given the token. Not every feature that builds the application sets it.
    #[allow(dead_code)]
    clock: ScenarioClock,
    /// What the site has logged.
    log: Kept,
    /// What the site has sent the administrator.
    emails: Arc<KeptEmails>,
    /// What tells the administrator, each time the site has been put together. Made again with the
    /// site, as the TypeScript site's is when it is started again, so what one counted goes with
    /// it; and every one kept, since what an earlier one told may still be on its way.
    telling: Vec<Telling>,
    /// Where the sessions are kept, and looked up, once the public pages are served, which the
    /// reader of a request is then told by. Nobody is signed in until then.
    sessions: Option<(Arc<dyn Sessions>, Arc<dyn Transactions>)>,
}

impl<R: EventRegistry> std::fmt::Debug for Built<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Built").finish_non_exhaustive()
    }
}

impl Built {
    /// The application, told only what every scenario's is told.
    ///
    /// # Panics
    ///
    /// As `standing_up` does: where the scenario's database cannot be made, where its settings
    /// cannot be made or are refused, or where the application cannot be built from them.
    pub async fn stand_up() -> Self {
        Self::stand_up_with(&[]).await
    }

    /// The application, told `settings` besides what every scenario's is told.
    ///
    /// # Panics
    ///
    /// As `standing_up` does: where the scenario's database cannot be made, where its settings
    /// cannot be made or are refused, or where the application cannot be built from them.
    pub async fn stand_up_with(settings: &[(&str, &str)]) -> Self {
        Self::standing_up(settings, None).await
    }

    /// The application given the test control's token `token`.
    ///
    /// # Panics
    ///
    /// As `standing_up` does: where the scenario's database cannot be made, where its settings
    /// cannot be made or are refused, or where the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn stand_up_given_the_token(token: &str) -> Self {
        Self::standing_up(&[], Some(token)).await
    }

    /// The application over a database of the scenario's own, told `settings` besides what every
    /// scenario's is told, and given the test control's token where there is one.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says; where the
    /// scenario's settings cannot be made, as `the_settings` says, or are refused; or where the
    /// application cannot be built from them, as `build` says.
    async fn standing_up(settings: &[(&str, &str)], token: Option<&str>) -> Self {
        let database = ScenarioDatabase::create().await;
        let projections = Projections::default();
        let (application, projected_on) =
            build(&the_settings(&database, settings), token, &projections);
        Self::around(database, projections, projected_on, application)
    }

    /// Adds a projection the application's store hands every append to, made over the unit of
    /// work the application handed its projections.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the scenario's projections.
    pub fn project_with<P: Projection<String>>(&self, made: impl FnOnce(Arc<UnitOfWork>) -> P) {
        let projection = made(Arc::clone(&self.projected_on));
        self.projections
            .lock()
            .expect("the projections")
            .push(Arc::new(projection));
    }
}

// Asked of the server rather than of the scenario's database, which is the one being taken away:
// a database that has stopped accepting connections would not take the connection to say so. At
// the database the harness makes and drops every scenario's from.
/// Has the database server do `sql`.
///
/// # Panics
///
/// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
/// `server_url` says; or where the database server cannot be reached, or will not do `sql`.
async fn through_the_server(sql: &str) {
    let mut connection = PgConnection::connect(&crate::scenario_database::server_url())
        .await
        .expect("the server reached");
    // The name in it is the harness's own making, never anything a scenario says.
    sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
        .execute(&mut connection)
        .await
        .unwrap_or_else(|failure| panic!("The server would not do {sql:?}: {failure}"));
    let _ = connection.close().await;
}

/// Has `database` refuse connections, and ends the ones it has. A connection the application's
/// pool held is found ended when it is next given out, and one opened in its place is refused, as
/// after an outage that has gone on for a while.
///
/// # Panics
///
/// As `through_the_server` does: where no `DATABASE_URL` is set and the repository's `.env` cannot
/// be read or has none, as `server_url` says; or where the database server cannot be reached, or
/// will not do what is asked of it.
pub async fn take_away(database: &ScenarioDatabase) {
    let name = database.name();
    through_the_server(&format!(
        "alter database \"{name}\" with allow_connections false; \
             select pg_terminate_backend(pid) from pg_stat_activity \
              where datname = '{name}' and pid <> pg_backend_pid()"
    ))
    .await;
}

/// Has `database` take connections again.
///
/// # Panics
///
/// As `through_the_server` does: where no `DATABASE_URL` is set and the repository's `.env` cannot
/// be read or has none, as `server_url` says; or where the database server cannot be reached, or
/// will not do what is asked of it.
pub async fn give_back(database: &ScenarioDatabase) {
    let name = database.name();
    through_the_server(&format!(
        "alter database \"{name}\" with allow_connections true"
    ))
    .await;
}

/// Starts the site over the database at `database_url`, given the test control's token `token`
/// among its settings, as a site is given it, and built as the site is built, and answers what its
/// settings were refused with if it would not start. Nothing is connected to, so the database need
/// not be there: what is said of it is what it is called. What is started is let go at once, since
/// a scenario that asks this is about whether the site starts and not about what it then answers.
///
/// # Panics
///
/// When the settings are taken and the site still cannot be built, since that is not the refusal
/// a scenario is asking about, and would otherwise pass for it.
#[allow(dead_code)]
pub fn start_over(database_url: &str, token: &str) -> Result<(), String> {
    let settings = the_settings_over(database_url, &[("TEST_CONTROL_TOKEN", token)]);
    let config = load_config(&settings).map_err(|refused| refused.to_string())?;
    build_application(config).expect("The application could not be built");
    Ok(())
}

impl Built<SiteEvents> {
    /// The application as the site runs it, with the site's own events and every read model, for
    /// a scenario that keeps what the site keeps, such as an account. It has no projections of
    /// the scenario's, since the site's read models are the ones it is about. Not every feature
    /// that builds the application builds it as the site.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
    /// `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site() -> Self {
        Self::stand_up_as_the_site_told(&[]).await
    }

    /// The application as the site runs it, as [`Self::stand_up_as_the_site`] stands it up, told
    /// `settings` besides what every scenario's is told.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or as
    /// `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_told(settings: &[(&str, &str)]) -> Self {
        let database = ScenarioDatabase::create().await;
        let application = build_as_the_site(&database, settings);
        let projected_on = Arc::clone(&application.unit_of_work);
        Self::around(database, Projections::default(), projected_on, application)
    }

    /// The application as the site runs it, given the test control's token `token`, with the
    /// control given what it makes accounts with (server.rs), which write as the site writes and
    /// would send to the stand-in sender the administrator's emails go to. It is told the
    /// scenarios' own salt of the old site's, as the TypeScript specs tell a site they give the
    /// control, so that it can bring an account over from the old site. The token is given as
    /// `build` gives it, once the settings are read.
    ///
    /// # Panics
    ///
    /// As `stand_up_as_the_site_given_the_token_told` does:
    ///
    /// - Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
    /// - Where the scenario's settings cannot be made, as `the_settings` says, or are refused.
    /// - Where the application cannot be built from them.
    /// - Where it cannot be given the operations its control sends: the accounts', the admin's
    ///   tournaments, the control's accounts and tournaments, or the notes' and commentaries'.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_given_the_token(token: &str) -> Self {
        Self::stand_up_as_the_site_given_the_token_told(token, &[]).await
    }

    /// The application as [`Self::stand_up_as_the_site_given_the_token`] stands it up, told
    /// `settings` besides what every scenario's is told.
    ///
    /// # Panics
    ///
    /// - Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
    /// - Where the scenario's settings cannot be made, as `the_settings` says, or are refused.
    /// - Where the application cannot be built from them.
    /// - Where it cannot be given the operations its control sends: the accounts', the admin's
    ///   tournaments, the control's accounts and tournaments, or the notes' and commentaries'.
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site_given_the_token_told(
        token: &str,
        settings: &[(&str, &str)],
    ) -> Self {
        let database = ScenarioDatabase::create().await;
        // The scenarios' salt of the old site's first, so that a scenario's own settings could
        // tell it another.
        let told: Vec<(&str, &str)> = [("OLD_SITE_PASSWORD_SALT", OLD_SITE_SALT_FOR_SCENARIOS)]
            .into_iter()
            .chain(settings.iter().copied())
            .collect();
        let mut config = load_config(&the_settings(&database, &told))
            .expect("The scenario's settings are refused");
        config.test_control_token = Some(token.to_owned());
        let application = build_application(config).expect("The application could not be built");
        let projected_on = Arc::clone(&application.unit_of_work);
        let mut built = Self::around(database, Projections::default(), projected_on, application);
        let writer = built.writer();
        let sender = Arc::clone(&built.emails) as Arc<dyn EmailSender>;
        give_the_accounts_their_operations(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The accounts could not be given their operations");
        give_the_admin_its_tournaments(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The admin could not be given its tournaments");
        give_the_control_accounts(
            &mut built.application,
            Arc::clone(&writer),
            Arc::clone(&sender),
        )
        .expect("The control could not be given accounts");
        give_the_control_tournaments(&mut built.application)
            .expect("The control could not be given tournaments");
        // Starting a commentary and adding, editing and deleting a comment are the public pages',
        // which the control sends as they do, so a site with the control has them even where it is
        // given none of the rest of the site's operations.
        give_the_notes_and_commentaries_their_operations(&mut built.application)
            .expect("The notes and commentaries could not be given their operations");
        built
    }

    /// Gives the site the operations its pages, its API and its admin send and ask, as the site
    /// gives them (src/bin/site.rs), for a scenario that asks for the home page or a tournament's
    /// page, or has the test control send what the site's own dialogs send. Given before anything
    /// is asked of the site, since nothing can be registered once it is served.
    ///
    /// # Panics
    ///
    /// Where the site has already been served, or where it cannot be given one of its operations.
    #[allow(dead_code)]
    pub fn give_the_site_its_operations(&mut self) {
        assert!(
            self.served.is_none(),
            "The site has been served, and nothing more can be registered with its mediator."
        );
        let application = &mut self.application;
        // A site with the control was given the notes' and commentaries' when it was built, and
        // one without is given them here, so that every site has them, as every site does.
        if application.test_control().is_none() {
            give_the_notes_and_commentaries_their_operations(application)
                .expect("The notes and commentaries could not be given their operations");
        }
        // Every other one the site is given, in the order it is given them.
        give_the_api_its_operations(application)
            .and_then(|()| give_the_sitemap_its_operations(application))
            .and_then(|()| give_the_home_page_its_operations(application))
            .and_then(|()| give_the_search_its_operations(application))
            .and_then(|()| give_the_tournament_pages_their_operations(application))
            .and_then(|()| give_the_help_its_search(application))
            .and_then(|()| give_the_api_keys_their_operations(application))
            .and_then(|()| give_the_admin_its_lists(application))
            .and_then(|()| give_the_admin_its_players(application))
            .and_then(|()| give_the_admin_its_teams(application))
            .and_then(|()| give_the_admin_its_competitions(application))
            .and_then(|()| give_the_admin_its_notes(application))
            .and_then(|()| give_the_admin_its_administration(application))
            .expect("The site could not be given its operations");
    }

    /// Serves the site's public pages beside whatever was mounted, as the site serves them, with
    /// the reader of each request told by the session their cookie names, as the site tells it.
    /// Served once: asked again, nothing more is done.
    ///
    /// # Panics
    ///
    /// Where something already mounted is at an address one of the public pages is served at; or
    /// where the settings trust a proxy that is neither an address nor a range, as `signing_in`
    /// says, which the loader of the settings refuses before anything is built.
    #[allow(dead_code)]
    pub fn serve_the_public_pages(&mut self) {
        if self.sessions.is_some() {
            return;
        }
        let signing_in = signing_in(&self.application);
        self.sessions = Some((
            Arc::clone(&signing_in.sessions),
            Arc::clone(&signing_in.transactions),
        ));
        let config = &self.application.config;
        let pages = Arc::new(PublicPages {
            assets: Arc::clone(&ASSETS),
            administrator_email_address: config.administrator_email_address.clone(),
            version: None,
            // Where the build writes the help, which no scenario served this way reads yet.
            help: HelpLibrary::in_folder(repository_root().join("dist").join("help")),
            reader_check: Arc::clone(&self.application.reader_check),
            links: signed_links(config),
            signing_in,
            // No scenario served this way signs in with Google, and the way to Google is not
            // mounted here, so the pages offer it as a site without Google's credentials does.
            google_offered: false,
        });
        self.mount(register_public_pages(Router::new(), &pages));
    }

    /// The site started again over the same database, told `settings` besides what every
    /// scenario's is told, as a deployment is started again with a setting changed. What was
    /// mounted and registered goes with the application it was mounted on, the site is
    /// administered by whoever the settings say, and the clock, the log and what was sent are
    /// kept. Not every
    /// feature that builds the application as the site starts it again.
    ///
    /// # Panics
    ///
    /// As `build_as_the_site` does: where the scenario's settings cannot be made, as `the_settings`
    /// says, or are refused, or the application cannot be built from them.
    #[allow(dead_code)]
    pub async fn restart_with(&mut self, settings: &[(&str, &str)]) {
        self.application.pool.close().await;
        let mut application = build_as_the_site(&self.database, settings);
        application.clock = self.clock.clock();
        self.projected_on = Arc::clone(&application.unit_of_work);
        self.application = application;
        self.served = None;
        self.routes = Router::new();
        self.site = None;
        self.sessions = None;
    }
}

/// The application as the site runs it, over `database`, told `settings` besides what every
/// scenario's is told.
///
/// # Panics
///
/// Where the scenario's settings cannot be made, as `the_settings` says, or are refused, or where
/// the application cannot be built from them.
fn build_as_the_site(database: &ScenarioDatabase, settings: &[(&str, &str)]) -> Application {
    let config = load_config(&the_settings(database, settings))
        .expect("The scenario's settings are refused");
    build_application(config).expect("The application could not be built")
}

impl<R: EventRegistry> Built<R> {
    fn around(
        database: ScenarioDatabase,
        projections: Projections,
        projected_on: Arc<UnitOfWork>,
        mut application: Application<R>,
    ) -> Self {
        let clock = ScenarioClock::default();
        // A site given the token keeps the clock its control sets, over the machine's, as the
        // TypeScript steps give such a site no clock of their own: a scenario of it sets the time
        // through the control, and has it put back to the machine's.
        if application.test_control().is_none() {
            application.clock = clock.clock();
        }
        Self {
            database,
            projections,
            projected_on,
            application,
            served: None,
            routes: Router::new(),
            site: None,
            clock,
            log: Kept::default(),
            emails: Arc::default(),
            telling: Vec::new(),
            sessions: None,
        }
    }

    /// The application as it was built.
    pub fn application(&self) -> &Application<R> {
        &self.application
    }

    /// The scenario's own database, which the application is built over.
    pub fn database(&self) -> &ScenarioDatabase {
        &self.database
    }

    /// Has the scenario's database refuse connections, and ends the ones it has.
    ///
    /// # Panics
    ///
    /// As `take_away` does: where the database server cannot be found or reached, or will not do
    /// what is asked of it.
    #[allow(dead_code)]
    pub async fn take_the_database_away(&self) {
        take_away(&self.database).await;
    }

    /// Has the scenario's database take connections again.
    ///
    /// # Panics
    ///
    /// As `give_back` does: where the database server cannot be found or reached, or will not do
    /// what is asked of it.
    #[allow(dead_code)]
    pub async fn give_the_database_back(&self) {
        give_back(&self.database).await;
    }

    /// What every scenario's settings are read as, over the scenario's database, told `own`
    /// besides, or what they are refused with. Not what the application was built with, where a
    /// scenario told it more, such as a token or an administrator. Nothing is built from them:
    /// whether they are taken is the question.
    ///
    /// # Panics
    ///
    /// As `the_settings` does: where the path of this machine's temporary folder is not in UTF-8,
    /// or where the database's address cannot be told.
    #[allow(dead_code)]
    pub fn settings_told(&self, own: &[(&str, &str)]) -> Result<Config, ConfigError> {
        load_config(&the_settings(&self.database, own))
    }

    /// The server's clock, to set or move on, whether the site has been served or not.
    ///
    /// # Panics
    ///
    /// On a site given the token, which does not read it but the clock its control sets (above),
    /// so that a scenario cannot set a clock the site ignores and pass or fail for that.
    #[allow(dead_code)]
    pub fn clock(&self) -> &ScenarioClock {
        assert!(
            self.application.test_control().is_none(),
            "A site given the token tells the time by its control, which is where it is set."
        );
        &self.clock
    }

    /// The mediator, to register a handler with before the site is served.
    ///
    /// # Panics
    ///
    /// Where the site has already been served.
    pub fn registering(&mut self) -> &mut Mediator {
        assert!(
            self.served.is_none(),
            "The site has been served, and nothing more can be registered with its mediator."
        );
        &mut self.application.mediator
    }

    /// The mediator as the routes have it, which a request is sent to. Once this is asked for,
    /// nothing more can be registered.
    pub fn mediator(&mut self) -> Arc<Mediator> {
        let application = &mut self.application;
        Arc::clone(
            self.served
                .get_or_insert_with(|| Arc::new(std::mem::take(&mut application.mediator))),
        )
    }

    /// Mounts `routes` on the site, beside whatever was mounted before.
    ///
    /// # Panics
    ///
    /// Where something already mounted is at an address `routes` has, as `Router::merge` says.
    pub fn mount(&mut self, routes: Router<Arc<Mediator>>) {
        self.routes = std::mem::take(&mut self.routes).merge(routes);
        self.site = None;
    }

    /// Serves the site as administered by whoever has `email_address`.
    #[allow(dead_code)]
    pub fn administered_by(&mut self, email_address: &str) {
        // Told as the site is told it, by its settings, so that whatever reads them reads it.
        email_address.clone_into(&mut self.application.config.administrator_email_address);
        self.site = None;
    }

    /// Everything the site has logged so far.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the log.
    #[allow(dead_code)]
    pub fn logged(&self) -> Vec<Logged> {
        self.log.0.lock().expect("the log").clone()
    }

    /// Every email the site has sent, once everything it has told the administrator so far has
    /// been sent or has failed, since a reader's answer does not wait for it.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the emails kept.
    #[allow(dead_code)]
    pub async fn sent(&self) -> Vec<OutgoingEmail> {
        self.administrator_told().await;
        self.emails.sent.lock().expect("the emails").clone()
    }

    /// Ends once everything the site has told the administrator so far has been sent or has
    /// failed.
    #[allow(dead_code)]
    pub async fn administrator_told(&self) {
        for telling in &self.telling {
            telling.failures.settled().await;
            telling.outage.settled().await;
        }
    }

    /// Has the emails the site sends fail, or be sent again.
    #[allow(dead_code)]
    pub fn emails_fail(&self, failing: bool) {
        self.emails.failing.store(failing, Ordering::SeqCst);
    }

    /// Has every email the site sends from now on held up for good. Nothing that waits for what was
    /// told, `sent` or `administrator_told`, is to be asked after, since it would wait for ever.
    #[allow(dead_code)]
    pub fn emails_held_up(&self) {
        self.emails.held.store(true, Ordering::SeqCst);
    }

    /// What the site answers `request` with, asked in process, so that no socket is opened. A
    /// request that says no host it was sent to is sent to the site as it is developed, since the
    /// site answers only a host that is one of its websites', and what a scenario asks of it is
    /// seldom which website it was.
    ///
    /// # Panics
    ///
    /// As `site` does: where the settings trust a proxy that is neither an address nor a range,
    /// which the loader of the settings refuses before anything is built.
    pub async fn ask(&mut self, mut request: Request<Body>) -> Response {
        request
            .headers_mut()
            .entry(HOST)
            .or_insert(HeaderValue::from_static("localhost"));
        self.site()
            .oneshot(request)
            .await
            .expect("A router does not fail to answer.")
    }

    /// The site as it is served, put together the first time it is asked for, for a scenario
    /// that serves it on a socket for a browser to open as well as asking it in process: the one
    /// site either way, so that what is decided as it is put together is decided once.
    ///
    /// # Panics
    ///
    /// As `router` does: where the settings trust a proxy that is neither an address nor a range,
    /// which the loader of the settings refuses before anything is built.
    pub fn site(&mut self) -> Router {
        if self.site.is_none() {
            let serving = self.serving();
            self.site = Some(router(serving, self.routes.clone()));
        }
        self.site.clone().expect("The site was put together above.")
    }

    /// What the site writes its emails with: in English, from the name its settings give.
    fn writer(&self) -> Arc<dyn EmailWriter> {
        Arc::new(WebEmailWriter::new(
            vec![ENGLISH.clone()],
            SendingEmails {
                from_name: self
                    .application
                    .config
                    .administrator_email_from_name
                    .clone(),
            },
        ))
    }

    /// What the site is served with besides its routes.
    fn serving(&mut self) -> Serving {
        let administrator = self.application.config.administrator_email_address.clone();
        let writer = self.writer();
        let config = &self.application.config;
        let sender = Arc::clone(&self.emails) as Arc<dyn EmailSender>;
        let telling = Telling {
            failures: Arc::new(report_failures(
                config,
                Arc::clone(&writer),
                Arc::clone(&sender),
            )),
            outage: Arc::new(tell_of_outages(config, writer, sender)),
        };
        let trusted_proxies = config.trusted_proxies.clone();
        let search_engines_welcome = config.search_engines_welcome;
        let mediator = self.mediator();
        let reader: Arc<dyn Reader> = match &self.sessions {
            Some((sessions, transactions)) => Arc::new(ReaderFromSessions {
                sessions: Arc::clone(sessions),
                transactions: Arc::clone(transactions),
                mediator: Arc::clone(&mediator),
            }),
            None => Arc::new(NobodySignedIn),
        };
        let serving = Serving {
            mediator,
            clock: Arc::clone(&self.application.clock),
            // English, and the test locale beside it where the site has the test control, as the
            // site offers it.
            languages: offered_with(
                vec![ENGLISH.clone()],
                self.application.test_control().is_some(),
            ),
            reader,
            trusted_proxies,
            errors: ErrorMapping {
                assets: Arc::clone(&ASSETS),
                database_outage: Arc::clone(&telling.outage),
                error_report: Arc::clone(&telling.failures) as _,
                administrator,
                version: None,
                logger: Arc::new(self.log.clone()),
            },
            test_control: self.application.test_control(),
            search_engines_welcome,
            // Laid by the scenarios of maintenance.feature themselves, over the routes they serve.
            maintenance: None,
            // Sent in process, with no address of a connection to count a page by: laid by the
            // scenarios of page_rate_limit.feature themselves, over the routes they serve.
            page_requests_a_minute: None,
        };
        self.telling.push(telling);
        serving
    }

    /// Closes the application's connections and drops the scenario's database.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::discard` does: where no `DATABASE_URL` is set and the repository's
    /// `.env` cannot be read or has none, as `server_url` says; or where the database server cannot
    /// be reached.
    pub async fn discard(self) {
        self.application.pool.close().await;
        // Not there unless the scenario threw the switch, which is no failure of the scenario's.
        let _ = std::fs::remove_file(switch_of(&self.database));
        self.database.discard().await;
    }
}

/// The application, and the unit of work it handed its projections.
///
/// A token is given to the settings once they are read, and not written among them: the loader
/// takes one only over a database named as the specs' scratch databases are, and a scenario's
/// database is named otherwise (`database.rs`), so that the TypeScript harness, which drops
/// whatever under that name is not shaped as its own, leaves it be. That the loader refuses a token
/// over a database the specs did not make is said where the settings are read (`config.feature`),
/// and of a site started over one in `test_control.feature`, through `start_over` above. So what
/// the loader reads only for a site with a token, such as the help folders and the version, is left
/// as it is for a site without one, and a feature that needs one of them sets it here as the token
/// is set.
///
/// # Panics
///
/// Where `settings` are refused, where the application cannot be built from them, or where it
/// hands its projections no unit of work.
fn build(
    settings: &HashMap<String, String>,
    token: Option<&str>,
    projections: &Projections,
) -> (Application<ExampleEvents>, Arc<UnitOfWork>) {
    let mut config = load_config(settings).expect("The scenario's settings are refused");
    if let Some(token) = token {
        config.test_control_token = Some(token.to_owned());
    }
    let given = Arc::clone(projections);
    let mut handed = None;
    let application = build_application_with(config, ExampleEvents, |unit_of_work| {
        handed = Some(Arc::clone(unit_of_work));
        vec![Box::new(TheScenarios(given)) as Box<dyn Projection<String>>]
    })
    .expect("The application could not be built");
    (
        application,
        handed.expect("The application handed its projections no unit of work."),
    )
}
