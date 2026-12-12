//! The steps of `error_report.feature`, carried out against
//! `rust/crates/web/src/error_report.rs`, as the site the composition root serves
//! (`rust/crates/web/src/server.rs`) tells it of its failures, over Postgres. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
//!
//! The example routes are those of `errors.feature`, and the example requests and the example
//! range are the application's own examples, so that "the example command" means here what it
//! means in the mediator's features. What the site sends is kept by the harness's stand-in sender.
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
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;

use std::sync::{Arc, LazyLock};

use application::Built;
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use axum::routing::{get, post};
use croquetscores_application::command::Stamp;
use croquetscores_application::email_sender::OutgoingEmail;
use croquetscores_application::mediator::Mediator;
use croquetscores_web::errors::Failed;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::requested_at::RequestedAt;
use cucumber::{World, given, then, when};
use example_requests::{
    ExampleCommand, ExampleCommandValidator, ExampleHandler, ExampleRange, SharedTrace,
};
use jiff::SignedDuration;
use regex::Regex;

// The API answers anything under /api/ as JSON, and anything else as a page, so which of the two a
// route is decides only where it is mounted.
const PAGE_ROUTE: &str = "/example-failure";
const API_ROUTE: &str = "/api/example-failure";

/// A route that fails with `message`, which is what a failure of the server's own carries.
fn failing(message: String) -> Router<Arc<Mediator>> {
    Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let message = message.clone();
            async move { Err::<String, Failed>(Failed(message.into())) }
        }),
    )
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
/// As `Mediator::send` does: where a behaviour or the example command's handler panics.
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

/// What the site answered.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    body: String,
}

/// A scenario of the site telling its administrator of its failures: the application it built, the
/// example route and range it was given, and what the site answered.
#[derive(Debug, Default, World)]
struct ErrorReports {
    built: Option<Built>,
    /// Whether a handler is registered for the example command, until the site is served.
    command_handled: bool,
    trace: SharedTrace,
    range: Option<ExampleRange>,
    /// Where the example route that was mounted last is, which "the example route" asks.
    route: Option<(Method, &'static str)>,
    answered: Option<Answered>,
}

impl ErrorReports {
    /// The application the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn built(&mut self) -> &mut Built {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    /// The example range the scenario was given.
    ///
    /// # Panics
    ///
    /// Where no example range has been given.
    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    /// Mounts `routes` on the site, and keeps where they are as the example route.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn mount(&mut self, method: Method, address: &'static str, routes: Router<Arc<Mediator>>) {
        self.built().mount(routes);
        self.route = Some((method, address));
    }

    // Registered before the site is asked, as the composition root registers it.
    /// Registers the example command's handler where the scenario asked for one, and then serves
    /// the site.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or a handler for the example command is
    /// asked for once the site has been served.
    fn register_handler(&mut self) {
        let trace = Arc::clone(&self.trace);
        if std::mem::take(&mut self.command_handled) {
            self.built()
                .registering()
                .handle_command(ExampleHandler::<ExampleCommand>::new(
                    "the handler",
                    "done",
                    &trace,
                ))
                .expect("registered");
        }
        self.built().mediator();
    }

    /// Asks the site `request`, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, a handler for the example command cannot
    /// be registered, or the site's answer cannot be read as text.
    async fn ask(&mut self, request: Request<Body>) {
        self.register_handler();
        let response = self.built().ask(request).await;
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the body");
        self.answered = Some(Answered {
            status,
            body: String::from_utf8(body.to_vec()).expect("the body is text"),
        });
    }

    /// Asks the site for `address` with `method`, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where `address` is not one a request can be made for, or as `ask` does: where the scenario
    /// has not built the application, a handler for the example command cannot be registered, or
    /// the site's answer cannot be read as text.
    async fn ask_for(&mut self, method: Method, address: &str) {
        let request = Request::builder()
            .method(method)
            .uri(address)
            .body(Body::empty())
            .expect("The request could not be made.");
        self.ask(request).await;
    }

    /// What the site answered the last time it was asked.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked for.
    fn answered(&self) -> &Answered {
        self.answered.as_ref().expect("Nothing has been asked for.")
    }

    /// Every email the site has sent to `address`, once it has sent all it was going to.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    async fn sent_to(&mut self, address: &str) -> Vec<OutgoingEmail> {
        self.built()
            .sent()
            .await
            .into_iter()
            .filter(|email| email.to == address)
            .collect()
    }

    /// The first email the site sent to `address`.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or the site sent nothing to `address`.
    async fn the_email_to(&mut self, address: &str) -> OutgoingEmail {
        self.sent_to(address)
            .await
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("{address} was sent nothing."))
    }
}

/// The English words for `key`.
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

// The site ---------------------------------------------------------------------------------------

/// Builds the application over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or the
/// application cannot be built over it.
#[given(expr = "the application is built")]
async fn the_application_is_built(world: &mut ErrorReports) {
    world.built = Some(Built::stand_up().await);
}

/// Has the site administered by whoever has `email_address`.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the site's administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut ErrorReports, email_address: String) {
    world.built().administered_by(&email_address);
}

/// Sets the server's clock to read `moment`.
///
/// # Panics
///
/// Where the scenario has not built the application, or `moment` cannot be read as a moment, as
/// `ScenarioClock::reads` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the server's clock reads {string}")]
fn the_clock_reads(world: &mut ErrorReports, moment: String) {
    world.built().clock().reads(&moment);
}

/// Moves the server's clock on by `minutes`.
///
/// # Panics
///
/// Where the scenario has not built the application, or `minutes` would take the clock past the
/// last moment it can read.
#[given(expr = "{int} minutes have passed")]
fn minutes_have_passed(world: &mut ErrorReports, minutes: i64) {
    world
        .built()
        .clock()
        .move_on(SignedDuration::from_mins(minutes));
}

/// Has every email the site sends from now on fail.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "emails cannot be sent")]
fn emails_cannot_be_sent(world: &mut ErrorReports) {
    world.built().emails_fail(true);
}

// After what is being sent has failed: a send still under way would otherwise find the sender
// mended, and the try the scenario is about would not have failed at all.
/// Has the emails the site sends go again, once what it was sending has failed.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "emails can be sent again")]
async fn emails_can_be_sent_again(world: &mut ErrorReports) {
    world.built().administrator_told().await;
    world.built().emails_fail(false);
}

// The example routes -------------------------------------------------------------------------------

/// Mounts the example page, which fails as the server's own failures do.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example page that fails")]
fn a_page_that_fails(world: &mut ErrorReports) {
    world.mount(
        Method::GET,
        PAGE_ROUTE,
        failing("The example page failed.".to_owned()),
    );
}

/// Mounts the example page, which fails saying `words`.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example page that fails with the words {string}")]
fn a_page_that_fails_with(world: &mut ErrorReports, words: String) {
    world.mount(Method::GET, PAGE_ROUTE, failing(words));
}

/// Mounts the example API route, which fails as the server's own failures do.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example API route that fails")]
fn an_api_route_that_fails(world: &mut ErrorReports) {
    let routes = Router::new().route(
        API_ROUTE,
        get(|| async { Err::<String, Failed>(Failed("The example route failed.".into())) }),
    );
    world.mount(Method::GET, API_ROUTE, routes);
}

/// Has the scenario's database refuse connections, and ends the ones it has.
///
/// # Panics
///
/// Where the scenario has not built the application, or the database server cannot be reached or
/// will not take the database away.
#[given(expr = "the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut ErrorReports) {
    world.built().take_the_database_away().await;
}

/// A page that reads from the database through the application's unit of work, as a query's
/// handler does.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example page that reads from the database")]
fn a_page_that_reads(world: &mut ErrorReports) {
    let unit_of_work = Arc::clone(&world.built().application().unit_of_work);
    let routes = Router::new().route(
        PAGE_ROUTE,
        get(move || {
            let unit_of_work = Arc::clone(&unit_of_work);
            async move {
                let on = Arc::clone(&unit_of_work);
                unit_of_work
                    .in_read_only_transaction(|| async move {
                        let mut connection = on.connection()?;
                        sqlx::query("select 1").execute(connection.get()).await?;
                        Ok(())
                    })
                    .await?;
                Ok::<_, Failed>("The example page.")
            }
        }),
    );
    world.mount(Method::GET, PAGE_ROUTE, routes);
}

/// Registers the example command's validator with the application.
///
/// # Panics
///
/// Where the scenario has not built the application, or the example command already has a
/// validator.
#[given(expr = "a validator registered for the example command")]
fn a_command_validator(world: &mut ErrorReports) {
    world
        .built()
        .application()
        .validation
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut ErrorReports) {
    world.command_handled = true;
}

/// Mounts the example API route, which sends the example command for the range it is given.
///
/// # Panics
///
/// Where the scenario has not built the application.
#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_api_route_that_sends(world: &mut ErrorReports) {
    world.mount(
        Method::POST,
        API_ROUTE,
        Router::new().route(API_ROUTE, post(sends)),
    );
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut ErrorReports) {
    world.range = Some(ExampleRange::default());
}

/// Has the example range start at `start`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut ErrorReports, start: i64) {
    world.range().start = Some(start);
}

/// Has the example range end at `end`.
///
/// # Panics
///
/// Where no example range has been given.
#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut ErrorReports, end: i64) {
    world.range().end = Some(end);
}

// Asking -------------------------------------------------------------------------------------------

/// Asks the site for the example page.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, a handler for the example
/// command cannot be registered, or the site's answer cannot be read as text.
#[given(expr = "the example page is asked for")]
#[when(expr = "the example page is asked for")]
async fn the_page_is_asked_for(world: &mut ErrorReports) {
    world.ask_for(Method::GET, PAGE_ROUTE).await;
}

/// Asks the site for the example API route.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, a handler for the example
/// command cannot be registered, or the site's answer cannot be read as text.
#[given(expr = "the example API route is asked for")]
#[when(expr = "the example API route is asked for")]
async fn the_api_route_is_asked_for(world: &mut ErrorReports) {
    world.ask_for(Method::GET, API_ROUTE).await;
}

/// Asks the site for the example page with `query` after the question mark.
///
/// # Panics
///
/// Where `query` cannot be put in an address, or as `ask` does: where the scenario has not built
/// the application, a handler for the example command cannot be registered, or the site's answer
/// cannot be read as text.
#[when(expr = "the example page is asked for with {string} after the question mark")]
async fn the_page_is_asked_for_with(world: &mut ErrorReports, query: String) {
    world
        .ask_for(Method::GET, &format!("{PAGE_ROUTE}?{query}"))
        .await;
}

/// Asks the site for a page it does not have.
///
/// # Panics
///
/// As `ask` does: where the scenario has not built the application, a handler for the example
/// command cannot be registered, or the site's answer cannot be read as text.
#[when(expr = "a page that is not there is asked for")]
async fn a_page_not_there(world: &mut ErrorReports) {
    world.ask_for(Method::GET, "/not-there").await;
}

/// Sends the example range to the example route as a form's fields.
///
/// # Panics
///
/// Where no example route has been mounted, no example range has been given, or as `ask` does:
/// where the scenario has not built the application, a handler for the example command cannot be
/// registered, or the site's answer cannot be read as text.
#[when(expr = "the example range is sent to the example route")]
async fn the_range_is_sent(world: &mut ErrorReports) {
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

// What was sent ------------------------------------------------------------------------------------

/// Checks that the site sent something to `address`.
///
/// # Panics
///
/// Where the scenario has not built the application, or the site sent nothing to `address`.
#[then(expr = "an email is sent to {string}")]
async fn an_email_is_sent(world: &mut ErrorReports, address: String) {
    assert!(
        !world.sent_to(&address).await.is_empty(),
        "{address} was sent nothing."
    );
}

/// Checks how many emails the site sent to `address`.
///
/// # Panics
///
/// Where the scenario has not built the application, or the site sent `address` some other number
/// of emails than `count`.
#[then(expr = "{int} emails are sent to {string}")]
async fn emails_are_sent(world: &mut ErrorReports, count: usize, address: String) {
    assert_eq!(world.sent_to(&address).await.len(), count);
}

/// Checks that the site sent nothing to anybody.
///
/// # Panics
///
/// Where the scenario has not built the application, or the site sent an email.
#[then(expr = "no email is sent")]
async fn no_email_is_sent(world: &mut ErrorReports) {
    let sent = world.built().sent().await;
    assert!(sent.is_empty(), "{sent:?} was sent.");
}

// By the subject, as the TypeScript steps tell it: the words of an email that says the site failed
// say that it failed, and no other email the administrator is sent does.
/// Checks that the first email to `address` says in its subject that the site failed.
///
/// # Panics
///
/// Where the scenario has not built the application, the site sent nothing to `address`, or the
/// subject of the first email it sent there does not say the site failed.
#[then(expr = "the email sent to {string} says the site failed")]
async fn says_the_site_failed(world: &mut ErrorReports, address: String) {
    let email = world.the_email_to(&address).await;
    assert!(
        email.subject.to_lowercase().contains("failed"),
        "The subject is {:?}.",
        email.subject
    );
}

// Of every email sent to the address, and not only the first, since an email that said the site
// failed beside the one that said something else could come first or second.
/// Checks that `address` was sent something, and that no email sent there says the site failed.
///
/// # Panics
///
/// Where the scenario has not built the application, the site sent nothing to `address`, or the
/// subject of an email it sent there says the site failed.
#[then(expr = "the email sent to {string} does not say the site failed")]
async fn does_not_say_the_site_failed(world: &mut ErrorReports, address: String) {
    let sent = world.sent_to(&address).await;
    assert!(!sent.is_empty(), "{address} was sent nothing.");
    let subjects: Vec<&str> = sent.iter().map(|email| email.subject.as_str()).collect();
    assert!(
        subjects
            .iter()
            .all(|subject| !subject.to_lowercase().contains("failed")),
        "The subjects are {subjects:?}."
    );
}

/// Checks that an email to `address` says in its subject that the database cannot be reached.
///
/// # Panics
///
/// Where the scenario has not built the application, or no email the site sent to `address` names
/// the database in its subject.
#[then(expr = "the email sent to {string} says the database cannot be reached")]
async fn says_the_database_cannot_be_reached(world: &mut ErrorReports, address: String) {
    let sent = world.sent_to(&address).await;
    let subjects: Vec<&str> = sent.iter().map(|email| email.subject.as_str()).collect();
    assert!(
        subjects
            .iter()
            .any(|subject| subject.to_lowercase().contains("database")),
        "The subjects are {subjects:?}."
    );
}

/// Checks that the first email to `address` names `moment` as the site writes a moment.
///
/// # Panics
///
/// Where the scenario has not built the application, `moment` cannot be read as a moment, the site
/// sent nothing to `address`, or the body of the first email it sent there does not name `moment`.
#[then(expr = "the email sent to {string} names the moment {string}")]
async fn names_the_moment(world: &mut ErrorReports, address: String, moment: String) {
    let email = world.the_email_to(&address).await;
    // The moment as the site writes one, to the millisecond, whichever way the scenario wrote it.
    let written = moment
        .parse::<jiff::Timestamp>()
        .unwrap_or_else(|_| panic!("{moment} is not a moment."))
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    assert!(
        email.body.contains(&written),
        "The body does not name {written}: {}",
        email.body
    );
}

/// Checks that the first email to `address` names the address of the example page.
///
/// # Panics
///
/// Where the scenario has not built the application, the site sent nothing to `address`, or the
/// body of the first email it sent there does not name the example page's address.
#[then(expr = "the email sent to {string} names the address asked for")]
async fn names_the_address(world: &mut ErrorReports, address: String) {
    let email = world.the_email_to(&address).await;
    assert!(
        email.body.contains(PAGE_ROUTE),
        "The body does not name {PAGE_ROUTE}: {}",
        email.body
    );
}

/// Checks that the first email to `address` does not hold `words`.
///
/// # Panics
///
/// Where the scenario has not built the application, the site sent nothing to `address`, or the
/// body of the first email it sent there holds `words`.
#[then(expr = "the email sent to {string} does not name {string}")]
async fn does_not_name(world: &mut ErrorReports, address: String, words: String) {
    let email = world.the_email_to(&address).await;
    assert!(
        !email.body.contains(&words),
        "The body names {words}: {}",
        email.body
    );
}

static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}").expect("a pattern")
});

// Found in what the reader was shown, which is the only place the scenario can see the reference:
// a page prints it, and an API route answers with it.
/// Checks that the first email to `address` gives the reference the reader was shown.
///
/// # Panics
///
/// Where nothing has been asked for, the reader was shown no reference, the scenario has not built
/// the application, the site sent nothing to `address`, or the body of the first email it sent
/// there does not give the reference.
#[then(expr = "the email sent to {string} gives the reference the reader was given")]
async fn gives_the_reference(world: &mut ErrorReports, address: String) {
    let reference = REFERENCE
        .find(&world.answered().body)
        .map(|found| found.as_str().to_owned())
        .expect("The reader was given no reference.");
    let email = world.the_email_to(&address).await;
    assert!(
        email.body.contains(&reference),
        "The body does not give {reference}: {}",
        email.body
    );
}

// What the reader was shown and what was logged ---------------------------------------------------

/// Checks that the site answered as a server that failed, with the words that say so.
///
/// # Panics
///
/// Where nothing has been asked for, the answer's status is not that the server failed, English has
/// no words for a failure, or the page does not say them.
#[then(expr = "the page says the server failed")]
fn the_page_says_the_server_failed(world: &mut ErrorReports) {
    let Answered { status, body } = world.answered();
    assert_eq!(
        *status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "The page answered {status}: {body}"
    );
    assert!(body.contains(&words("errors.failed")));
}

/// Checks how many lines of the log hold `message`, once the site has told its administrator all it
/// was going to.
///
/// # Panics
///
/// Where the scenario has not built the application, or some other number of lines than `times`
/// hold `message`.
#[then(expr = "the log says {string} {int} times")]
async fn the_log_says(world: &mut ErrorReports, message: String, times: usize) {
    world.built().administrator_told().await;
    let logged = world.built().logged();
    let saying = logged
        .iter()
        .filter(|line| line.message.contains(&message))
        .count();
    assert_eq!(saying, times, "The log has {logged:?}");
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = ErrorReports::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(built) = world.and_then(|world| world.built.take()) {
                    built.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/error_report.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
