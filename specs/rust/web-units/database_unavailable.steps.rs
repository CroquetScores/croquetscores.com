//! The steps of `database_unavailable.feature`, carried out against the site the composition root
//! serves (`rust/crates/web/src/server.rs`), with the site's own events, over Postgres, and asked
//! in process: what the unit of work (`rust/crates/infrastructure/src/unit_of_work.rs`) refuses
//! with when the database is gone or every connection is busy, and what the error mapping
//! (`rust/crates/web/src/errors.rs`) answers each with. Not a harness of cargo's: cucumber reads
//! the feature and calls these, and there are no tests besides (AI.md section 1).
//!
//! The database is the scenario's own, which the harness takes away and gives back as the
//! TypeScript harness does (`support/application.rs`). The example routes are those of
//! `errors.feature`, each reaching the database through the application's own unit of work, and
//! the example requests and the example range are the application's own examples, so that "the
//! example command" means here what it means in the mediator's features.
#![warn(clippy::pedantic)]
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Under names the steps beneath never use themselves, as errors.steps.rs includes them, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "../application/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;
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
use lookup::Lookup;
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

/// How long the site is given to answer before the scenario says it did not. Far longer than it
/// takes, and still an end, so that a site that waits on what it should not, an email held up for
/// good, fails the scenario rather than hanging the run.
const TO_ANSWER: Duration = Duration::from_secs(30);

/// How long a request waits for a connection where every one is in use. Shortened from the ten
/// seconds the site waits, since it is the giving up that is being specified and not how long it
/// takes; long enough that the scenario's own connections are opened before it is up.
const WAIT_FOR_A_CONNECTION: Duration = Duration::from_millis(500);

/// What the site answered.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    body: String,
}

/// A pool every connection of which the scenario holds, and the connections it holds, to be given
/// back when the scenario ends.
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

/// A scenario of the site when its database is unavailable: the application it built, the example
/// route and range, what the site answered, the connections it holds, and the settings it loaded.
#[derive(Debug, Default, World)]
struct DatabaseUnavailable {
    built: Option<Built<SiteEvents>>,
    /// Whether the example page that writes twice takes the database away between the two.
    goes_after_first_write: Arc<AtomicBool>,
    range: Option<ExampleRange>,
    /// Where the example route that was mounted last is, which "the example route" asks.
    route: Option<(Method, &'static str)>,
    answered: Option<Answered>,
    busy: Option<Busy>,
    /// The interval the scenario says the site waits, which the configuration is loaded with.
    interval: Option<String>,
    /// What the configuration was refused with, once it is loaded, or nothing where it was taken.
    refusal: Lookup<Vec<String>>,
}

impl DatabaseUnavailable {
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

    /// The unit of work the application was built with.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn unit_of_work(&mut self) -> Arc<UnitOfWork> {
        Arc::clone(&self.built().application().unit_of_work)
    }

    /// The example range the scenario gave.
    ///
    /// # Panics
    ///
    /// Where the scenario has given no example range.
    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    /// Mounts `routes` on the site, and makes the route at `address`, asked with `method`, the
    /// example route.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or where a route mounted before is at
    /// `address`.
    fn mount(&mut self, method: Method, address: &'static str, routes: Router<Arc<Mediator>>) {
        self.built().mount(routes);
        self.route = Some((method, address));
    }

    /// Asks the site `request`, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, where the site does not answer within
    /// `TO_ANSWER`, or where its answer cannot be read or is not text.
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

    /// Asks the site for the example route.
    ///
    /// # Panics
    ///
    /// Where there is no example route, or as `ask` does: where the scenario has not built the
    /// application, where the site does not answer within `TO_ANSWER`, or where its answer cannot
    /// be read or is not text.
    async fn ask_for_the_route(&mut self) {
        let (method, address) = self.route.clone().expect("There is no example route.");
        let request = Request::builder()
            .method(method)
            .uri(address)
            .body(Body::empty())
            .expect("The request could not be made.");
        self.ask(request).await;
    }

    /// What the site answered.
    ///
    /// # Panics
    ///
    /// Where the scenario has asked for nothing.
    fn answered(&self) -> &Answered {
        self.answered.as_ref().expect("Nothing has been asked for.")
    }

    /// Every email the site has sent to `address`.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or where nothing was sent to `address`.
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

    /// Everything the site has logged so far.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn logged(&mut self) -> Vec<Logged> {
        self.built().logged()
    }

    /// The line the site logged when every connection was in use.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or where the log has no warning that every
    /// connection was in use.
    fn busy_warning(&mut self) -> Logged {
        self.logged()
            .into_iter()
            .find(|line| line.details["code"] == "Database.Busy")
            .expect("The log has no warning that it was busy.")
    }

    /// Gives back what the scenario held, and drops its database, whether it passed or not.
    ///
    /// # Panics
    ///
    /// As `Built::discard` does: where no `DATABASE_URL` is set and the repository's `.env` cannot
    /// be read or has none, or where the database server cannot be reached.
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

/// The words English has for `key`.
///
/// # Panics
///
/// Where English has no words for `key`.
fn words(key: &str) -> String {
    ENGLISH
        .words
        .get(key)
        .unwrap_or_else(|| panic!("English has no words for {key}."))
        .clone()
}

// The example routes ----------------------------------------------------------------------------

/// Runs `sql` on the connection of the request being served, as a repository does.
async fn run(unit_of_work: &UnitOfWork, sql: &'static str) -> Result<(), Failure> {
    let mut connection = unit_of_work.connection()?;
    sqlx::query(sql).execute(connection.get()).await?;
    Ok(())
}

/// A page that reads from the database through `unit_of_work`, as a query's handler does.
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

/// Mounts an example page that reads from the database through the application's unit of work.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example page that reads from the database")]
fn a_page_that_reads(world: &mut DatabaseUnavailable) {
    let routes = reading_through(world.unit_of_work());
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

/// Mounts an example page that reads from a table nobody made.
///
/// # Panics
///
/// Where the scenario has not built the application.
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

/// A page that writes in two goes inside one transaction, and takes the database away between them
/// where the scenario says so: the one way to have it go while a request is part way through.
///
/// # Panics
///
/// Where the scenario has not built the application, or where the table the page writes to cannot
/// be made.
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

/// What a service that is not there says, as the operating system says it, failed while the request
/// holds its connection: not the database's.
///
/// # Panics
///
/// Where the scenario has not built the application.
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

/// A range as a caller sends it, as a form's fields, as `errors.steps.rs` reads one.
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

/// A route that sends the example command for the range it is given, as any route sends a command.
///
/// # Panics
///
/// As `Mediator::send` does: where a behaviour, or the handler the example command is sent to,
/// panics.
async fn sends(
    State(mediator): State<Arc<Mediator>>,
    at: RequestedAt,
    body: Bytes,
) -> Result<String, Failed> {
    let stamp = Stamp::new(at.moment(), None);
    Ok(mediator
        .send(ExampleCommand::new(stamp, range_from(&body)))
        .await?)
}

/// Mounts an example API route that sends the example command for the range it is given.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_api_route_that_sends(world: &mut DatabaseUnavailable) {
    world.mount(
        Method::POST,
        API_ROUTE,
        Router::new().route(API_ROUTE, post(sends)),
    );
}

/// Gives the scenario an example range with nothing in it.
#[given(expr = "an example range")]
fn an_example_range(world: &mut DatabaseUnavailable) {
    world.range = Some(ExampleRange::default());
}

/// Has the example range start at `start`.
///
/// # Panics
///
/// Where the scenario has given no example range.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut DatabaseUnavailable, start: i64) {
    world.range().start = Some(start);
}

/// Has the example range end at `end`.
///
/// # Panics
///
/// Where the scenario has given no example range.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut DatabaseUnavailable, end: i64) {
    world.range().end = Some(end);
}

// The site and its database --------------------------------------------------------------------

/// Builds the application as the site runs it, over a database of the scenario's own.
///
/// # Panics
///
/// As `Built::stand_up_as_the_site` does: where the scenario's database cannot be made, where
/// its settings cannot be made or are refused, or where the application cannot be built from them.
#[given(expr = "the application is built with the site's own events and read models")]
async fn the_application_is_built(world: &mut DatabaseUnavailable) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

/// Takes the scenario's database away.
///
/// # Panics
///
/// Where the scenario has not built the application, or as `take_away` does: where the database
/// server cannot be found or reached, or will not do what is asked of it.
#[given(expr = "the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut DatabaseUnavailable) {
    world.built().take_the_database_away().await;
}

/// Serves the site as administered by whoever has `email_address`.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the site's administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut DatabaseUnavailable, email_address: String) {
    world.built().administered_by(&email_address);
}

/// Has every email the site sends from now on held up for good.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "emails are held up")]
fn emails_are_held_up(world: &mut DatabaseUnavailable) {
    world.built().emails_held_up();
}

/// A pool made as the site makes its own, holding as many connections as the site's does, all of
/// them held by the scenario, and a page that reads through a unit of work over it: the page is the
/// request that waits for a connection and is given none. A pool of its own, since how long a
/// pool's request waits is fixed when the pool is made, and the site's waits ten seconds.
///
/// # Panics
///
/// Where the scenario has not built the application, where the database's address cannot be told,
/// as `ScenarioDatabase::url` says, or where the pool cannot be made or will not give out every
/// connection it holds.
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

/// Asks the site for the example route.
///
/// # Panics
///
/// As `ask_for_the_route` does: where there is no example route, where the scenario has not built
/// the application, where the site does not answer within `TO_ANSWER`, or where its answer cannot
/// be read or is not text.
#[when(expr = "the example page is asked for")]
#[when(expr = "a page is asked for")]
async fn the_page_is_asked_for(world: &mut DatabaseUnavailable) {
    world.ask_for_the_route().await;
}

/// Sends the example range to the example route, as a form's fields.
///
/// # Panics
///
/// Where there is no example route or no example range, or as `ask` does: where the scenario has
/// not built the application, where the site does not answer within `TO_ANSWER`, or where its
/// answer cannot be read or is not text.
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

/// Checks that the site answered that it is unavailable, and that the page says so.
///
/// # Panics
///
/// Where the scenario has asked for nothing, where the answer's status is not 503 Service
/// Unavailable, or where the page does not say the site is unavailable in English's words.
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

/// Checks that the answer says to try again later, in English's words.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or where the answer does not say to try again later.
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

/// Checks that the page answered that the server failed, and says so.
///
/// # Panics
///
/// Where the scenario has asked for nothing, where the answer's status is not 500 Internal
/// Server Error, or where the page does not say the server failed in English's words.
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

/// Checks that the page does not say the site is unavailable.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or where the page says the site is unavailable.
#[then(expr = "the page does not say the site is unavailable")]
fn the_page_does_not_say_unavailable(world: &mut DatabaseUnavailable) {
    assert!(!world.answered().body.contains(&words("errors.unavailable")));
}

/// Checks that the route answered that the server failed.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or where the answer's status is not 500 Internal
/// Server Error.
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

/// Checks that the answer gives a reference shaped as a UUID, which the log can be searched by.
///
/// # Panics
///
/// Where the scenario has asked for nothing, where the answer is not JSON, or where it gives no
/// reference shaped as one.
#[then(expr = "the answer gives a reference to find it by")]
fn the_answer_gives_a_reference(world: &mut DatabaseUnavailable) {
    let answer: Value = serde_json::from_str(&world.answered().body).expect("the answer is JSON");
    let reference = answer["correlationId"].as_str().unwrap_or_default();
    assert!(
        REFERENCE.is_match(reference),
        "The answer gives the reference {reference:?}."
    );
}

/// Gives the database back, and checks that nothing the page wrote is in it.
///
/// # Panics
///
/// Where the scenario has not built the application, where the database cannot be given back, as
/// `give_back` says, or where what was written cannot be counted; or where the page left something
/// it wrote.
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
/// Checks that an email sent to `address` says the site failed.
///
/// # Panics
///
/// Where the scenario has not built the application, where nothing was sent to `address`, or where
/// no email sent to it says in its subject that the site failed.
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
/// Checks that no email sent to `address` says the database cannot be reached.
///
/// # Panics
///
/// Where the scenario has not built the application, where nothing was sent to `address`, or where
/// an email sent to it says in its subject that the database cannot be reached.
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

/// Checks that the site has sent no email.
///
/// # Panics
///
/// Where the scenario has not built the application, or where the site has sent an email.
#[then(expr = "the administrator is not emailed")]
async fn the_administrator_is_not_emailed(world: &mut DatabaseUnavailable) {
    let sent = world.built().sent().await;
    assert!(sent.is_empty(), "{sent:?} was sent.");
}

// What was logged -------------------------------------------------------------------------------

/// Checks that the site has logged no unhandled error.
///
/// # Panics
///
/// Where the scenario has not built the application, or where the site logged an unhandled error.
#[then(expr = "no unhandled error is logged")]
fn no_unhandled_error_is_logged(world: &mut DatabaseUnavailable) {
    let unhandled: Vec<Logged> = world
        .logged()
        .into_iter()
        .filter(|line| line.message == "Unhandled error")
        .collect();
    assert!(unhandled.is_empty(), "The log has {unhandled:?}");
}

/// Checks that the site logged, as a warning, that every connection was in use.
///
/// # Panics
///
/// Where the scenario has not built the application, where the log has nothing saying every
/// connection was in use, or where what says so is not a warning.
#[then(expr = "a warning is logged that the connections were all in use")]
fn a_warning_is_logged(world: &mut DatabaseUnavailable) {
    assert_eq!(world.busy_warning().severity, Severity::Warn);
}

/// Checks that the warning gives as many connections as the pool holds.
///
/// # Panics
///
/// Where the scenario holds no connection, where the log has no warning that every connection was
/// in use, or where the warning gives any other number.
#[then(expr = "the warning says how many connections the pool holds")]
fn the_warning_says_how_many_it_holds(world: &mut DatabaseUnavailable) {
    let limit = world.busy.as_ref().expect("No connection is held.").limit;
    assert_eq!(world.busy_warning().details["connections"], limit);
}

/// Checks that the warning says no connection is free.
///
/// # Panics
///
/// Where the scenario has not built the application, where the log has no warning that every
/// connection was in use, or where the warning says some are free.
#[then(expr = "the warning says how many connections are free")]
fn the_warning_says_how_many_are_free(world: &mut DatabaseUnavailable) {
    assert_eq!(world.busy_warning().details["free"], 0);
}

/// Checks that the warning says no request is waiting.
///
/// # Panics
///
/// Where the scenario has not built the application, where the log has no warning that every
/// connection was in use, or where the warning says some are waiting.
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

/// Loads the settings with the interval the scenario said, and keeps what they were refused with.
///
/// # Panics
///
/// Where the scenario has not built the application, or where the scenario's settings cannot be
/// made, as `the_settings` says.
#[when(expr = "the configuration is loaded")]
fn the_configuration_is_loaded(world: &mut DatabaseUnavailable) {
    let interval = world.interval.clone().unwrap_or_default();
    let loaded = world
        .built()
        .settings_told(&[(INTERVAL_SETTING, &interval)]);
    world.refusal = loaded
        .err()
        .map(|refused| refused.problems().to_vec())
        .into();
}

/// What the configuration was refused with.
///
/// # Panics
///
/// Where the configuration has not been loaded, or was taken.
fn refusal(world: &DatabaseUnavailable) -> Vec<String> {
    world
        .refusal
        .expect_found(
            "The configuration has not been loaded.",
            "The configuration was not refused.",
        )
        .clone()
}

/// Checks that the configuration was refused.
///
/// # Panics
///
/// Where the configuration has not been loaded, or was taken.
#[then(expr = "the configuration is refused")]
fn the_configuration_is_refused(world: &mut DatabaseUnavailable) {
    refusal(world);
}

/// Checks that what the configuration was refused with names `name`.
///
/// # Panics
///
/// Where the configuration has not been loaded or was taken, or where nothing it was refused with
/// names `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
