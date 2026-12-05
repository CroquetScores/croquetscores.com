// The application as the composition root builds it (rust/crates/web/src/server.rs), for the
// scenarios about what the web tier puts together, and what they need of it: the example events or
// the site's own, a database of the scenario's own, the settings it is told besides what every scenario's is, the test control's
// token where it is given one, the projections it adds once the application is built, the routes
// it mounts, the server's clock and the zone it is in, and a way to ask the site as a reader
// would. What a later feature needs beyond these, such as the site started again, comes with that
// feature and the scenarios that hold it.
//
// Included by the steps of every feature that builds the application. It defines no steps: a step
// belongs to one world, and each feature has its own, so a feature's steps keep a `Built` in their
// world and say "the application is built" by standing one up here. The runner that includes this
// includes the infrastructure's database.rs as `scenario_database` beside it, and clock.rs as
// `scenario_clock`.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::response::Response;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::projection::Projection;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::config::load_config;
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_web::server::{Application, build_application, build_application_with, router};
use serde_json::json;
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

// The scenario's projections, which the application's store is given once, when it is built, and
// which hands each append to whatever the scenario has added since: a projection is said after the
// application is built, as a Background, and a store's projections are fixed when it is made.
struct TheScenarios(Projections);

#[async_trait]
impl Projection<String> for TheScenarios {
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

// What the site is told, among everything the loader insists on before it will answer at all,
// rather than what the .env of whoever runs the scenarios says: what a scenario finds should not
// depend on whose computer it ran on.
// A scenario's own settings are laid over these, for what a feature is about, such as whether
// search engines are welcome.
fn the_settings(database: &ScenarioDatabase, own: &[(&str, &str)]) -> HashMap<String, String> {
    the_settings_over(&database.url(), own)
}

// Apart from `the_settings`, for a site started over a database the scenario did not make, which
// is named and never made.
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

/// The application as a scenario built it, over a database of the scenario's own, with the example
/// events unless the scenario asked for the site's own.
pub struct Built<R: EventRegistry = ExampleEvents> {
    database: ScenarioDatabase,
    projections: Projections,
    // The unit of work the application handed its projections, which a scenario's projection is
    // made over: so that one handed another would fail to find the append's transaction.
    projected_on: Arc<UnitOfWork>,
    application: Application<R>,
    // The mediator once the site has been served and it is shared with the routes, after which
    // nothing more can be registered with it.
    served: Option<Arc<Mediator>>,
    // What the scenario has mounted, which the site is served with.
    routes: Router<Arc<Mediator>>,
    // The site as it is served, put together when it is first asked and kept until something more
    // is mounted, so that a scenario asks one site as a reader does, and not one made again for
    // each request: what is decided as the site is put together is decided once.
    site: Option<Router>,
    // What the server's clock reads, and where, which the application is given as its clock. Not
    // every feature that builds the application sets it.
    #[allow(dead_code)]
    clock: ScenarioClock,
}

impl<R: EventRegistry> std::fmt::Debug for Built<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Built").finish_non_exhaustive()
    }
}

impl Built {
    pub async fn stand_up() -> Self {
        Self::stand_up_with(&[]).await
    }

    /// The application, told `settings` besides what every scenario's is told.
    pub async fn stand_up_with(settings: &[(&str, &str)]) -> Self {
        Self::standing_up(settings, None).await
    }

    /// The application given the test control's token `token`.
    #[allow(dead_code)]
    pub async fn stand_up_given_the_token(token: &str) -> Self {
        Self::standing_up(&[], Some(token)).await
    }

    async fn standing_up(settings: &[(&str, &str)], token: Option<&str>) -> Self {
        let database = ScenarioDatabase::create().await;
        let projections = Projections::default();
        let (application, projected_on) =
            build(&the_settings(&database, settings), token, &projections);
        Self::around(database, projections, projected_on, application)
    }

    /// Adds a projection the application's store hands every append to, made over the unit of
    /// work the application handed its projections.
    pub fn project_with<P: Projection<String>>(&self, made: impl FnOnce(Arc<UnitOfWork>) -> P) {
        let projection = made(Arc::clone(&self.projected_on));
        self.projections
            .lock()
            .expect("the projections")
            .push(Arc::new(projection));
    }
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
    #[allow(dead_code)]
    pub async fn stand_up_as_the_site() -> Self {
        let database = ScenarioDatabase::create().await;
        let config = load_config(&the_settings(&database, &[]))
            .expect("The scenario's settings are refused");
        let application = build_application(config).expect("The application could not be built");
        let projected_on = Arc::clone(&application.unit_of_work);
        Self::around(database, Projections::default(), projected_on, application)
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
        application.clock = clock.clock();
        Self {
            database,
            projections,
            projected_on,
            application,
            served: None,
            routes: Router::new(),
            site: None,
            clock,
        }
    }

    pub fn application(&self) -> &Application<R> {
        &self.application
    }

    pub fn database(&self) -> &ScenarioDatabase {
        &self.database
    }

    /// The server's clock, to set or move on, whether the site has been served or not.
    #[allow(dead_code)]
    pub fn clock(&self) -> &ScenarioClock {
        &self.clock
    }

    /// The mediator, to register a handler with before the site is served.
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
    pub fn mount(&mut self, routes: Router<Arc<Mediator>>) {
        self.routes = std::mem::take(&mut self.routes).merge(routes);
        self.site = None;
    }

    /// What the site answers `request` with, asked in process, so that no socket is opened.
    pub async fn ask(&mut self, request: Request<Body>) -> Response {
        if self.site.is_none() {
            let mediator = self.mediator();
            let clock = Arc::clone(&self.application.clock);
            let test_control = self.application.test_control();
            self.site = Some(router(
                mediator,
                clock,
                self.routes.clone(),
                test_control.as_ref(),
            ));
        }
        self.site
            .clone()
            .expect("The site was put together above.")
            .oneshot(request)
            .await
            .expect("A router does not fail to answer.")
    }

    pub async fn discard(self) {
        self.application.pool.close().await;
        self.database.discard().await;
    }
}

// The application, and the unit of work it handed its projections.
//
// A token is given to the settings once they are read, and not written among them: the loader
// takes one only over a database named as the specs' scratch databases are, and a scenario's
// database is named otherwise (database.rs), so that the TypeScript harness, which drops whatever
// under that name is not shaped as its own, leaves it be. That the loader refuses a token over a
// database the specs did not make is said where the settings are read (config.feature), and of a
// site started over one in test_control.feature, through start_over above. So what
// the loader reads only for a site with a token, such as the help folders and the version, is left
// as it is for a site without one, and a feature that needs one of them sets it here as the token
// is set.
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
