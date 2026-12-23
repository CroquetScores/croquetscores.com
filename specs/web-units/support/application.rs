//! The application as the composition root builds it (`src/crates/web/src/serving/server.rs`), for
//! the scenarios about what the web tier puts together, and what they need of it: the example
//! events or the site's own, a database of the scenario's own, the settings it is told besides what
//! every scenario's is, the test control's token where it is given one, the projections it adds
//! once the application is built, the routes it mounts, the server's clock and the zone it is in,
//! what the site logged, the site started again with a setting changed, and a way to ask the site
//! as a reader would. What a later feature needs beyond these comes with that feature and the
//! scenarios that hold it.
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
//! than to a stand-in for it, so that the site is held to what Postgres actually says when it is
//! down, and not to what a stand-in was made to say. Only ever to the scenario's own database,
//! which the harness named and made (`database.rs`), so taking it away is nobody else's loss, and
//! never by stopping the server.
//!
//! Included by the steps of every feature that builds the application. It defines no steps: a step
//! belongs to one world, and each feature has its own, so a feature's steps keep a `Built` in their
//! world and say "the application is built" by standing one up here. The runner that includes this
//! includes the infrastructure's `database.rs` as `scenario_database` beside it, and `clock.rs` as
//! `scenario_clock`.

// The parts, a module for each.
#[path = "application/as_the_site.rs"]
mod as_the_site;
#[path = "application/database_access.rs"]
mod database_access;
#[path = "application/events.rs"]
mod events;
#[path = "application/settings.rs"]
mod settings;
#[path = "application/stand_ins.rs"]
mod stand_ins;

pub use database_access::{start_over, take_away};
pub use events::ExampleEvents;
pub use stand_ins::Logged;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::body::Body;
use axum::http::header::HOST;
use axum::http::{HeaderValue, Request};
use axum::response::Response;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_application::ports::email::email_sender::{EmailSender, OutgoingEmail};
use croquetscores_application::ports::email::email_writer::EmailWriter;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::EventRegistry;
use croquetscores_web::email::email_writer::{SendingEmails, WebEmailWriter};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::languages::test_locale::offered_with;
use croquetscores_web::readers::reader::{NobodySignedIn, Reader};
use croquetscores_web::readers::session::ReaderFromSessions;
use croquetscores_web::serving::errors::ErrorMapping;
use croquetscores_web::serving::server::{
    Application, Serving, build_application_with, report_failures, router, tell_of_outages,
};
use tower::ServiceExt;

use crate::scenario_clock::ScenarioClock;
use crate::scenario_database::ScenarioDatabase;
use events::{Projections, TheScenarios};
use settings::{ASSETS, switch_of, the_settings};
use stand_ins::{Kept, KeptEmails, Telling};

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
    /// site, so what one counted goes with it; and every one kept, since what an earlier one told
    /// may still be on its way.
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

impl<R: EventRegistry> Built<R> {
    fn around(
        database: ScenarioDatabase,
        projections: Projections,
        projected_on: Arc<UnitOfWork>,
        mut application: Application<R>,
    ) -> Self {
        let clock = ScenarioClock::default();
        // A site given the token keeps the clock its control sets, over the machine's: a scenario
        // of it sets the time through the control, and has it put back to the machine's.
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
/// database is named otherwise (`database.rs`). That the loader refuses a token over a database the
/// specs did not make is said where the settings are read (`config.feature`), and of a site started
/// over one in `test_control.feature`, through `start_over` above. So what the loader reads only
/// for a site with a token, such as the help folders and the version, is left as it is for a site
/// without one, and a feature that needs one of them sets it here as the token is set.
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
