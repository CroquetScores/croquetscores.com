// The steps of database_unavailable.feature, carried out against the site the composition root
// serves (rust/crates/web/src/server.rs), with the site's own events, over Postgres, and asked in
// process: what the unit of work (rust/crates/infrastructure/src/unit_of_work.rs) refuses with
// when the database is gone or every connection is busy, and what the error mapping
// (rust/crates/web/src/errors.rs) answers each with. Not a harness of cargo's: cucumber reads the
// feature and calls these, and there are no tests besides (AI.md section 1).
//
// The database is the scenario's own, which the harness takes away and gives back as the
// TypeScript harness does (support/application.rs). The example routes are those of
// errors.feature, each reaching the database through the application's own unit of work, and the
// example requests and the example range are the application's own examples, so that "the example
// command" means here what it means in the mediator's features.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Under names the steps beneath never use themselves, as errors.steps.rs includes them, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use application::{Built, Logged};
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use axum::response::Html;
use axum::routing::{get, post};
use croquetscores_application::command::Stamp;
use croquetscores_application::email_sender::OutgoingEmail;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::server_log::Severity;
use croquetscores_infrastructure::pool::{PoolSettings, create_pool};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use croquetscores_web::errors::Failed;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::requested_at::RequestedAt;
use cucumber::{World, given, then, when};
use example_requests::{ExampleCommand, ExampleRange};
use regex::Regex;
use serde_json::Value;
use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};

// The API answers anything under /api/ as JSON, and anything else as a page, so which of the two a
// route is decides only where it is mounted.
const PAGE_ROUTE: &str = "/example-database";
const API_ROUTE: &str = "/api/example-database";

const INTERVAL_SETTING: &str = "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES";

const EXAMPLE_PAGE: &str = "<p>The example page.</p>";

// How long the site is given to answer before the scenario says it did not. Far longer than it
// takes, and still an end, so that a site that waits on what it should not, an email held up for
// good, fails the scenario rather than hanging the run.
const TO_ANSWER: Duration = Duration::from_secs(30);

// How long a request waits for a connection where every one is in use. Shortened from the ten
// seconds the site waits, since it is the giving up that is being specified and not how long it
// takes; long enough that the scenario's own connections are opened before it is up.
const WAIT_FOR_A_CONNECTION: Duration = Duration::from_millis(500);

// What the site answered.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    body: String,
}

// A pool every connection of which the scenario holds, and the connections it holds, to be given
// back when the scenario ends.
struct Busy {
    pool: PgPool,
    limit: u32,
    held: Vec<PoolConnection<Postgres>>,
}

impl std::fmt::Debug for Busy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Busy").finish_non_exhaustive()
    }
}

#[derive(Debug, Default, World)]
struct DatabaseUnavailable {
    built: Option<Built<SiteEvents>>,
    // Whether the example page that writes twice takes the database away between the two.
    goes_after_first_write: Arc<AtomicBool>,
    range: Option<ExampleRange>,
    // Where the example route that was mounted last is, which "the example route" asks.
    route: Option<(Method, &'static str)>,
    answered: Option<Answered>,
    busy: Option<Busy>,
    // The interval the scenario says the site waits, which the configuration is loaded with.
    interval: Option<String>,
    // What the configuration was refused with, once it is loaded, or nothing where it was taken.
    refusal: Option<Option<Vec<String>>>,
}

impl DatabaseUnavailable {
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    fn unit_of_work(&mut self) -> Arc<UnitOfWork> {
        Arc::clone(&self.built().application().unit_of_work)
    }

    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    fn mount(&mut self, method: Method, address: &'static str, routes: Router<Arc<Mediator>>) {
        self.built().mount(routes);
        self.route = Some((method, address));
    }

    async fn ask(&mut self, request: Request<Body>) {
        let response = tokio::time::timeout(TO_ANSWER, self.built().ask(request))
            .await
            .expect("The site did not answer.");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the body");
        self.answered = Some(Answered {
            status,
            body: String::from_utf8(body.to_vec()).expect("the body is text"),
        });
    }

    async fn ask_for_the_route(&mut self) {
        let (method, address) = self.route.clone().expect("There is no example route.");
        let request = Request::builder()
            .method(method)
            .uri(address)
            .body(Body::empty())
            .expect("The request could not be made.");
        self.ask(request).await;
    }

    fn answered(&self) -> &Answered {
        self.answered.as_ref().expect("Nothing has been asked for.")
    }

    async fn sent_to(&mut self, address: &str) -> Vec<OutgoingEmail> {
        let sent: Vec<OutgoingEmail> = self
            .built()
            .sent()
            .await
            .into_iter()
            .filter(|email| email.to == address)
            .collect();
        assert!(!sent.is_empty(), "{address} was sent nothing.");
        sent
    }

    fn logged(&mut self) -> Vec<Logged> {
        self.built().logged()
    }

    fn busy_warning(&mut self) -> Logged {
        self.logged()
            .into_iter()
            .find(|line| line.details["code"] == "Database.Busy")
            .expect("The log has no warning that it was busy.")
    }

    // Gives back what the scenario held, and drops its database, whether it passed or not.
    async fn end(&mut self) {
        if let Some(busy) = self.busy.take() {
            drop(busy.held);
            busy.pool.close().await;
        }
        if let Some(built) = self.built.take() {
            built.discard().await;
        }
    }
}

fn words(key: &str) -> String {
    ENGLISH
        .words
        .get(key)
        .unwrap_or_else(|| panic!("English has no words for {key}."))
        .clone()
}

// The example routes ----------------------------------------------------------------------------

// Runs `sql` on the connection of the request being served, as a repository does.
async fn run(unit_of_work: &UnitOfWork, sql: &'static str) -> Result<(), Failure> {
    let mut connection = unit_of_work.connection()?;
    sqlx::query(sql).execute(connection.get()).await?;
    Ok(())
}

// A page that reads from the database through `unit_of_work`, as a query's handler does.
fn reading_through(unit_of_work: Arc<UnitOfWork>) -> Router<Arc<Mediator>> {
    Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let unit_of_work = Arc::clone(&unit_of_work);
            async move {
                let on = Arc::clone(&unit_of_work);
                unit_of_work
                    .in_read_only_transaction(|| async move { run(&on, "select 1").await })
                    .await?;
                Ok::<_, Failed>(Html(EXAMPLE_PAGE))
            }
        }),
    )
}

#[given(expr = "an example page that reads from the database")]
fn a_page_that_reads(world: &mut DatabaseUnavailable) {
    let routes = reading_through(world.unit_of_work());
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

#[given(expr = "an example page that asks the database for something that is not there")]
fn a_page_that_asks_for_what_is_not_there(world: &mut DatabaseUnavailable) {
    let unit_of_work = world.unit_of_work();
    let routes = Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let unit_of_work = Arc::clone(&unit_of_work);
            async move {
                let on = Arc::clone(&unit_of_work);
                unit_of_work
                    .in_read_only_transaction(|| async move {
                        run(&on, "select * from a_table_nobody_made").await
                    })
                    .await?;
                Ok::<_, Failed>(Html(EXAMPLE_PAGE))
            }
        }),
    );
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

// A page that writes in two goes inside one transaction, and takes the database away between them
// where the scenario says so: the one way to have it go while a request is part way through.
#[given(expr = "an example page that writes twice to the database")]
async fn a_page_that_writes_twice(world: &mut DatabaseUnavailable) {
    let database = world.built().database().clone();
    sqlx::query("create table example_writes (written integer not null)")
        .execute(&database.pool())
        .await
        .expect("the table written to");
    let unit_of_work = world.unit_of_work();
    let goes = Arc::clone(&world.goes_after_first_write);
    let routes = Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let (unit_of_work, goes, database) = (
                Arc::clone(&unit_of_work),
                Arc::clone(&goes),
                database.clone(),
            );
            async move {
                let on = Arc::clone(&unit_of_work);
                unit_of_work
                    .in_transaction(|| async move {
                        run(&on, "insert into example_writes values (1)").await?;
                        if goes.load(Ordering::SeqCst) {
                            application::take_away(&database).await;
                        }
                        run(&on, "insert into example_writes values (2)").await
                    })
                    .await?;
                Ok::<_, Failed>(Html(EXAMPLE_PAGE))
            }
        }),
    );
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

#[given(expr = "the database goes after the first write")]
fn the_database_goes_after_the_first_write(world: &mut DatabaseUnavailable) {
    world.goes_after_first_write.store(true, Ordering::SeqCst);
}

// What a service that is not there says, as the operating system says it, failed while the request
// holds its connection: not the database's.
#[given(expr = "an example page that fails reaching another service while it holds the database")]
fn a_page_that_fails_reaching_another_service(world: &mut DatabaseUnavailable) {
    let unit_of_work = world.unit_of_work();
    let routes = Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let unit_of_work = Arc::clone(&unit_of_work);
            async move {
                unit_of_work
                    .in_read_only_transaction(|| async {
                        Err::<(), Failure>(Box::new(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "connect ETIMEDOUT 203.0.113.1:443",
                        )))
                    })
                    .await?;
                Ok::<_, Failed>(Html(EXAMPLE_PAGE))
            }
        }),
    );
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

// A range as a caller sends it, as a form's fields, as errors.steps.rs reads one.
fn range_from(body: &Bytes) -> ExampleRange {
    let mut range = ExampleRange::default();
    for (name, value) in url::form_urlencoded::parse(body) {
        let number = value.parse().ok();
        match name.as_ref() {
            "start" => range.start = number,
            "end" => range.end = number,
            "step" => range.step = number,
            _ => {}
        }
    }
    range
}

// A route that sends the example command for the range it is given, as any route sends a command.
async fn sends(
    State(mediator): State<Arc<Mediator>>,
    at: RequestedAt,
    body: Bytes,
) -> Result<String, Failed> {
    let stamp = Stamp::new(Some(at.moment()), None).map_err(|refused| Failed(Box::new(refused)))?;
    Ok(mediator
        .send(ExampleCommand::new(stamp, range_from(&body)))
        .await?)
}

#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_api_route_that_sends(world: &mut DatabaseUnavailable) {
    world.mount(
        Method::POST,
        API_ROUTE,
        Router::new().route(API_ROUTE, post(sends)),
    );
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut DatabaseUnavailable) {
    world.range = Some(ExampleRange::default());
}

#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut DatabaseUnavailable, start: i64) {
    world.range().start = Some(start);
}

#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut DatabaseUnavailable, end: i64) {
    world.range().end = Some(end);
}

// The site and its database --------------------------------------------------------------------

#[given(expr = "the application is built with the site's own events and read models")]
async fn the_application_is_built(world: &mut DatabaseUnavailable) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

#[given(expr = "the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut DatabaseUnavailable) {
    world.built().take_the_database_away().await;
}

#[given(expr = "the site's administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut DatabaseUnavailable, email_address: String) {
    world.built().administered_by(&email_address);
}

#[given(expr = "emails are held up")]
fn emails_are_held_up(world: &mut DatabaseUnavailable) {
    world.built().emails_held_up();
}

// A pool made as the site makes its own, holding as many connections as the site's does, all of
// them held by the scenario, and a page that reads through a unit of work over it: the page is the
// request that waits for a connection and is given none. A pool of its own, since how long a
// pool's request waits is fixed when the pool is made, and the site's waits ten seconds.
#[given(expr = "every connection to the database is in use")]
async fn every_connection_is_in_use(world: &mut DatabaseUnavailable) {
    let limit = world.built().application().config.database_connection_limit;
    let pool = create_pool(
        &world.built().database().url(),
        PoolSettings {
            connection_timeout: WAIT_FOR_A_CONNECTION,
            connection_limit: limit,
        },
    )
    .expect("the pool");
    let mut held = Vec::new();
    for _ in 0..limit {
        held.push(pool.acquire().await.expect("a connection held"));
    }
    let routes = reading_through(Arc::new(UnitOfWork::new(pool.clone())));
    world.mount(Method::GET, PAGE_ROUTE, routes);
    world.busy = Some(Busy { pool, limit, held });
}

// Asking ----------------------------------------------------------------------------------------

#[when(expr = "the example page is asked for")]
#[when(expr = "a page is asked for")]
async fn the_page_is_asked_for(world: &mut DatabaseUnavailable) {
    world.ask_for_the_route().await;
}

#[when(expr = "the example range is sent to the example route")]
async fn the_range_is_sent(world: &mut DatabaseUnavailable) {
    let (method, address) = world.route.clone().expect("There is no example route.");
    let range = *world.range();
    let sent: String = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(
            [
                ("start", range.start),
                ("end", range.end),
                ("step", range.step),
            ]
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?.to_string()))),
        )
        .finish();
    let request = Request::builder()
        .method(method)
        .uri(address)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(sent))
        .expect("The request could not be made.");
    world.ask(request).await;
}

// What the page and the answer say ----------------------------------------------------------------

#[then(expr = "the reader is told the site is unavailable")]
#[then(expr = "the site says it is unavailable")]
fn the_site_is_unavailable(world: &mut DatabaseUnavailable) {
    let Answered { status, body } = world.answered();
    assert_eq!(
        *status,
        StatusCode::SERVICE_UNAVAILABLE,
        "The route answered {status}: {body}"
    );
    assert!(
        body.contains(&words("errors.unavailable")),
        "The page does not say the site is unavailable."
    );
}

#[then(expr = "the answer says to try again later")]
fn the_answer_says_to_try_again_later(world: &mut DatabaseUnavailable) {
    assert!(
        world
            .answered()
            .body
            .contains(&words("errors.unavailableDetail")),
        "The page does not say to try again later."
    );
}

#[then(expr = "the page says the server failed")]
fn the_page_says_the_server_failed(world: &mut DatabaseUnavailable) {
    let Answered { status, body } = world.answered();
    assert_eq!(
        *status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "The page answered {status}: {body}"
    );
    assert!(body.contains(&words("errors.failed")));
}

#[then(expr = "the page does not say the site is unavailable")]
fn the_page_does_not_say_unavailable(world: &mut DatabaseUnavailable) {
    assert!(!world.answered().body.contains(&words("errors.unavailable")));
}

#[then(expr = "the route answers that the server failed")]
fn the_route_answers_that_the_server_failed(world: &mut DatabaseUnavailable) {
    let Answered { status, body } = world.answered();
    assert_eq!(
        *status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "The route answered {status}: {body}"
    );
}

static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$").expect("a pattern")
});

#[then(expr = "the answer gives a reference to find it by")]
fn the_answer_gives_a_reference(world: &mut DatabaseUnavailable) {
    let answer: Value = serde_json::from_str(&world.answered().body).expect("the answer is JSON");
    let reference = answer["correlationId"].as_str().unwrap_or_default();
    assert!(
        REFERENCE.is_match(reference),
        "The answer gives the reference {reference:?}."
    );
}

#[then(expr = "nothing the page wrote is there when the database is back")]
async fn nothing_written_is_there(world: &mut DatabaseUnavailable) {
    world.built().give_the_database_back().await;
    let written: i64 = sqlx::query_scalar("select count(*) from example_writes")
        .fetch_one(&world.built().database().pool())
        .await
        .expect("what was written");
    assert_eq!(written, 0, "The page left what it wrote.");
}

// Telling the administrator ---------------------------------------------------------------------

// By the subject, as the TypeScript steps tell it.
#[then(expr = "the email sent to {string} says the site failed")]
async fn says_the_site_failed(world: &mut DatabaseUnavailable, address: String) {
    let subjects: Vec<String> = world
        .sent_to(&address)
        .await
        .into_iter()
        .map(|email| email.subject)
        .collect();
    assert!(
        subjects
            .iter()
            .any(|subject| subject.to_lowercase().contains("failed")),
        "The subjects are {subjects:?}."
    );
}

// Of every email sent to the address, and not only the first, since one that said the database
// cannot be reached beside the one that said the site failed could come first or second.
#[then(expr = "the email sent to {string} does not say the database cannot be reached")]
async fn does_not_say_the_database(world: &mut DatabaseUnavailable, address: String) {
    let subjects: Vec<String> = world
        .sent_to(&address)
        .await
        .into_iter()
        .map(|email| email.subject)
        .collect();
    assert!(
        subjects
            .iter()
            .all(|subject| !subject.to_lowercase().contains("database")),
        "The subjects are {subjects:?}."
    );
}

#[then(expr = "the administrator is not emailed")]
async fn the_administrator_is_not_emailed(world: &mut DatabaseUnavailable) {
    let sent = world.built().sent().await;
    assert!(sent.is_empty(), "{sent:?} was sent.");
}

// What was logged -------------------------------------------------------------------------------

#[then(expr = "no unhandled error is logged")]
fn no_unhandled_error_is_logged(world: &mut DatabaseUnavailable) {
    let unhandled: Vec<Logged> = world
        .logged()
        .into_iter()
        .filter(|line| line.message == "Unhandled error")
        .collect();
    assert!(unhandled.is_empty(), "The log has {unhandled:?}");
}

#[then(expr = "a warning is logged that the connections were all in use")]
fn a_warning_is_logged(world: &mut DatabaseUnavailable) {
    assert_eq!(world.busy_warning().severity, Severity::Warn);
}

#[then(expr = "the warning says how many connections the pool holds")]
fn the_warning_says_how_many_it_holds(world: &mut DatabaseUnavailable) {
    let limit = world.busy.as_ref().expect("No connection is held.").limit;
    assert_eq!(world.busy_warning().details["connections"], limit);
}

#[then(expr = "the warning says how many connections are free")]
fn the_warning_says_how_many_are_free(world: &mut DatabaseUnavailable) {
    assert_eq!(world.busy_warning().details["free"], 0);
}

#[then(expr = "the warning says how many requests are waiting")]
fn the_warning_says_how_many_are_waiting(world: &mut DatabaseUnavailable) {
    assert_eq!(world.busy_warning().details["waiting"], 0);
}

// How long the site waits, and how it is set --------------------------------------------------

// Said and not acted on: a value that is not a whole number of minutes stops the site starting, so
// loading the settings with it is the very thing the scenario is about, and is done by the step
// that says so.
#[given(expr = "the database unreachable email interval is {string}")]
fn the_interval_is(world: &mut DatabaseUnavailable, setting: String) {
    world.interval = Some(setting);
}

#[when(expr = "the configuration is loaded")]
fn the_configuration_is_loaded(world: &mut DatabaseUnavailable) {
    let interval = world.interval.clone().unwrap_or_default();
    let loaded = world
        .built()
        .settings_told(&[(INTERVAL_SETTING, &interval)]);
    world.refusal = Some(loaded.err().map(|refused| refused.problems().to_vec()));
}

fn refusal(world: &DatabaseUnavailable) -> Vec<String> {
    world
        .refusal
        .clone()
        .expect("The configuration has not been loaded.")
        .expect("The configuration was not refused.")
}

#[then(expr = "the configuration is refused")]
fn the_configuration_is_refused(world: &mut DatabaseUnavailable) {
    refusal(world);
}

#[then(expr = "the configuration names the setting {string}")]
fn the_configuration_names(world: &mut DatabaseUnavailable, name: String) {
    let problems = refusal(world);
    assert!(
        problems.iter().any(|problem| problem.contains(&name)),
        "The refusal says {problems:?}."
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = DatabaseUnavailable::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(world) = world {
                    world.end().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/database_unavailable.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
