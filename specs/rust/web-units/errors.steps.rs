// The steps of errors.feature, carried out against the site as the composition root serves it
// (rust/crates/web/src/server.rs), over Postgres. Not a harness of cargo's: cucumber reads the
// feature and calls these, and there are no tests besides (AI.md section 1).
//
// The example requests and the example range are the application's own examples, so that "the
// example command" means here what it means in the mediator's features.
// Not everything the harness offers is asked for here: no projection, and no database read back.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// The files of the steps beneath are included under names those steps never use themselves,
// since the check that nothing beneath names the web tier (layers.feature) counts every module a
// runner of the web tier's has as the web tier's, wherever its file is, and the steps beneath say
// `crate::database` and `crate::examples` of their own.
#[path = "../application/support/examples.rs"]
#[allow(dead_code)]
mod example_requests;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
// The server's clock, which the application's harness gives the application, under the name the
// harness knows it by. Nothing in this feature sets it.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use std::sync::{Arc, LazyLock};

use application::Built;
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum::routing::{get, post};
use croquetscores_application::command::Stamp;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::server_log::Severity;
use croquetscores_web::errors::{Failed, WithStatus};
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::requested_at::RequestedAt;
use cucumber::{World, given, then, when};
use example_requests::{
    ExampleCommand, ExampleCommandValidator, ExampleHandler, ExampleQuery, ExampleQueryValidator,
    ExampleRange, SharedTrace,
};
use regex::Regex;
use serde_json::Value;

// The API answers anything under /api/ as JSON, and anything else as a page, so which of the two a
// route is decides only where it is mounted.
const API_ROUTE: &str = "/api/example";
const PAGE_ROUTE: &str = "/example";

// A range as a caller sends it, as a form's fields: whatever the scenario gave, and nothing for
// what it did not, or for what is not a whole number. Read field by field rather than handed to a
// deserializer, since nothing here needs more than three numbers out of it.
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

// A route that sends the example command for the range it is given, as any route sends a command:
// stamped with the moment the request arrived, and answering with whatever failed for the errors
// to say.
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

async fn asks(State(mediator): State<Arc<Mediator>>, body: Bytes) -> Result<String, Failed> {
    Ok(mediator
        .query(ExampleQuery {
            range: range_from(&body),
        })
        .await?)
}

// A failure that carries a status chosen by whatever failed.
async fn chooses_its_status() -> Result<String, Failed> {
    Err(Failed(Box::new(WithStatus::new(
        StatusCode::CONFLICT,
        "Something chose this.",
    ))))
}

// A page that says to wait, as a limit on requests says it.
async fn says_to_wait() -> Result<String, Failed> {
    Err(Failed(Box::new(WithStatus::new(
        StatusCode::TOO_MANY_REQUESTS,
        "Wait a while.",
    ))))
}

// What the site answered.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

#[derive(Debug, Default, World)]
struct Errors {
    built: Option<Built>,
    // Whether a handler is registered for each, until the site is served.
    command_handled: bool,
    query_handled: bool,
    trace: SharedTrace,
    range: Option<ExampleRange>,
    route: Option<(Method, &'static str)>,
    answered: Option<Answered>,
    // How many rules the scenario has named so far, so that "no other rule" knows how many there
    // should be; and the fields it has said the last of them reads.
    rules_named: usize,
    fields_named: Vec<String>,
}

impl Errors {
    fn built(&mut self) -> &mut Built {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    fn range(&mut self) -> &mut ExampleRange {
        self.range
            .as_mut()
            .expect("No example range has been given.")
    }

    // Registered before the site is asked, as the composition root registers them.
    fn register_handlers(&mut self) {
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
        if std::mem::take(&mut self.query_handled) {
            self.built()
                .registering()
                .handle_query(ExampleHandler::<ExampleQuery>::new(
                    "the handler",
                    "done",
                    &trace,
                ))
                .expect("registered");
        }
        self.built().mediator();
    }

    async fn ask(&mut self, request: Request<Body>) {
        self.register_handlers();
        let response = self.built().ask(request).await;
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("the body");
        self.answered = Some(Answered {
            status,
            headers,
            body: String::from_utf8(body.to_vec()).expect("the body is text"),
        });
    }

    fn answered(&self) -> &Answered {
        self.answered
            .as_ref()
            .expect("The example route was not requested.")
    }

    fn mount(&mut self, method: Method, address: &'static str, routes: Router<Arc<Mediator>>) {
        self.built().mount(routes);
        self.route = Some((method, address));
    }

    // The API's answer, read as the JSON it is sent as.
    fn refusal(&self) -> Value {
        serde_json::from_str(&self.answered().body).expect("The answer is not JSON.")
    }

    // The rules the refusal names, as the API sends them: each rule's code and the fields it
    // reads.
    fn broken(&self) -> Vec<Value> {
        self.refusal()["broken"]
            .as_array()
            .cloned()
            .expect("The refusal names no rules.")
    }

    // "That rule" is the one the scenario named last.
    fn that_rule(&self) -> Value {
        assert!(
            self.rules_named > 0,
            "No rule the refusal names has been named yet."
        );
        self.broken()[self.rules_named - 1].clone()
    }

    fn header(&self, name: impl axum::http::header::AsHeaderName) -> String {
        self.answered()
            .headers
            .get(name)
            .map(|value| value.to_str().expect("a header of text").to_owned())
            .unwrap_or_default()
    }
}

// Building it ----------------------------------------------------------------------------------

#[given(expr = "the application is built")]
async fn the_application_is_built(world: &mut Errors) {
    world.built = Some(Built::stand_up().await);
}

#[given(expr = "the site's administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut Errors, email_address: String) {
    world.built().administered_by(&email_address);
}

// Handlers and validators ------------------------------------------------------------------------

#[given(expr = "a handler registered for the example command")]
fn a_command_handler(world: &mut Errors) {
    world.command_handled = true;
}

#[given(expr = "a handler registered for the example query")]
fn a_query_handler(world: &mut Errors) {
    world.query_handled = true;
}

// Registered with the application's validation, which is the one in front of both lines.
#[given(expr = "a validator registered for the example command")]
fn a_command_validator(world: &mut Errors) {
    world
        .built()
        .application()
        .validation
        .register_command(ExampleCommandValidator)
        .expect("registered");
}

#[given(expr = "a validator registered for the example query")]
fn a_query_validator(world: &mut Errors) {
    world
        .built()
        .application()
        .validation
        .register_query(ExampleQueryValidator)
        .expect("registered");
}

#[given(expr = "an example range")]
fn an_example_range(world: &mut Errors) {
    world.range = Some(ExampleRange::default());
}

#[given(expr = "it starts at {int}")]
fn it_starts_at(world: &mut Errors, start: i64) {
    world.range().start = Some(start);
}

#[given(expr = "it ends at {int}")]
fn it_ends_at(world: &mut Errors, end: i64) {
    world.range().end = Some(end);
}

// The routes -----------------------------------------------------------------------------------------

#[given(expr = "an example API route that sends the example command for the range it is given")]
fn an_api_route_that_sends(world: &mut Errors) {
    world.mount(
        Method::POST,
        API_ROUTE,
        Router::new().route(API_ROUTE, post(sends)),
    );
}

#[given(expr = "an example API route that asks the example query for the range it is given")]
fn an_api_route_that_asks(world: &mut Errors) {
    world.mount(
        Method::POST,
        API_ROUTE,
        Router::new().route(API_ROUTE, post(asks)),
    );
}

#[given(expr = "an example page that sends the example command for the range it is given")]
fn a_page_that_sends(world: &mut Errors) {
    world.mount(
        Method::POST,
        PAGE_ROUTE,
        Router::new().route(PAGE_ROUTE, post(sends)),
    );
}

#[given(expr = "an example API route that fails with a status of its own")]
fn an_api_route_that_chooses_its_status(world: &mut Errors) {
    world.mount(
        Method::GET,
        API_ROUTE,
        Router::new().route(API_ROUTE, get(chooses_its_status)),
    );
}

#[given(expr = "an example page that says to wait")]
fn a_page_that_says_to_wait(world: &mut Errors) {
    world.mount(
        Method::GET,
        PAGE_ROUTE,
        Router::new().route(PAGE_ROUTE, get(says_to_wait)),
    );
}

#[when(expr = "the example range is sent to the example route")]
async fn the_range_is_sent(world: &mut Errors) {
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

#[when(expr = "the example route is asked for")]
async fn the_route_is_asked_for(world: &mut Errors) {
    let (method, address) = world.route.clone().expect("There is no example route.");
    let request = Request::builder()
        .method(method)
        .uri(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    world.ask(request).await;
}

// What the route answered ---------------------------------------------------------------------

// Understood, and refused for what it said: not that it could not be understood, and not that the
// server failed.
#[then(expr = "the route refuses it as the caller's mistake")]
fn refused_as_the_callers_mistake(world: &mut Errors) {
    let Answered { status, body, .. } = world.answered();
    assert_eq!(
        *status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "The route answered {status}: {body}"
    );
}

#[then(expr = "the refusal is {string}")]
fn the_refusal_is(world: &mut Errors, code: String) {
    assert_eq!(world.refusal()["error"], Value::from(code));
}

#[then(regex = r#"^the (first|second|third) rule the refusal names is "([^"]*)"$"#)]
fn the_rule_named(world: &mut Errors, which: String, code: String) {
    let index = ["first", "second", "third"]
        .iter()
        .position(|each| *each == which)
        .expect("an ordinal");
    let broken = world.broken();
    assert_eq!(
        broken.get(index).map(|rule| rule["code"].clone()),
        Some(Value::from(code)),
        "The refusal names {broken:?}."
    );
    world.rules_named = index + 1;
    world.fields_named.clear();
}

#[then(expr = "the refusal names no other rule")]
fn no_other_rule(world: &mut Errors) {
    let broken = world.broken();
    assert_eq!(
        broken.len(),
        world.rules_named,
        "The refusal names {broken:?}."
    );
}

#[then(expr = "the refusal says that rule reads the field {string}")]
fn that_rule_reads(world: &mut Errors, field: String) {
    let rule = world.that_rule();
    assert!(
        rule["fields"]
            .as_array()
            .is_some_and(|fields| fields.contains(&Value::from(field.as_str()))),
        "{} is said to read {}.",
        rule["code"],
        rule["fields"]
    );
    world.fields_named.push(field);
}

#[then(expr = "the refusal says that rule reads no other field")]
fn that_rule_reads_no_other(world: &mut Errors) {
    let rule = world.that_rule();
    let others: Vec<&Value> = rule["fields"]
        .as_array()
        .expect("the fields it reads")
        .iter()
        .filter(|field| {
            !world
                .fields_named
                .iter()
                .any(|named| *field == &Value::from(named.as_str()))
        })
        .collect();
    assert!(
        others.is_empty(),
        "{} is said to read {}.",
        rule["code"],
        rule["fields"]
    );
}

// A page, and not the one that says the server failed.
#[then(expr = "the page does not say the server failed")]
fn the_page_does_not_say_the_server_failed(world: &mut Errors) {
    assert!(
        world.header(CONTENT_TYPE).starts_with("text/html"),
        "The route did not answer with a page."
    );
    assert!(!world.answered().body.contains(&words("errors.failed")));
}

#[then(expr = "the route answers that the server failed")]
fn the_server_failed(world: &mut Errors) {
    let Answered { status, body, .. } = world.answered();
    assert_eq!(
        *status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "The route answered {status}: {body}"
    );
}

static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}").expect("a pattern")
});

#[then(expr = "the answer gives a reference to find it by")]
fn the_answer_gives_a_reference(world: &mut Errors) {
    let reference = world.refusal()["correlationId"].clone();
    let reference = reference.as_str().unwrap_or_default();
    assert!(
        REFERENCE
            .find(reference)
            .is_some_and(|found| found.as_str() == reference),
        "The answer gives the reference {reference:?}."
    );
}

#[then(expr = "the answer does not name {string}")]
fn the_answer_does_not_name(world: &mut Errors, code: String) {
    let body = &world.answered().body;
    assert!(!body.contains(&code), "The answer names {code}: {body}");
}

// What a page where the server failed offers the reader ------------------------------------------

fn words(key: &str) -> String {
    ENGLISH
        .words
        .get(key)
        .unwrap_or_else(|| panic!("English has no words for {key}."))
        .clone()
}

// The message the page offers, as a browser would open it: who it is to, and what its subject and
// body already say.
struct Message {
    to: String,
    subject: String,
    body: String,
}

static MAILTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="mailto:([^"?]*)\?([^"]*)""#).expect("a pattern"));
static FOOTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<footer.*</footer>").expect("a pattern"));

// Nothing where the page offers none.
fn message_of(world: &Errors) -> Option<Message> {
    // Not the footer's, which every page has and which is about a bug in the site
    // (layout.feature), not about this failure.
    let page = FOOTER.replace(&world.answered().body, "");
    let found = MAILTO.captures(&page)?;
    // The attribute is escaped as HTML, so its & is &amp; until it is read.
    let query = found[2].replace("&amp;", "&");
    let mut message = Message {
        to: url::form_urlencoded::parse(found[1].as_bytes())
            .map(|(name, _)| name.into_owned())
            .collect(),
        subject: String::new(),
        body: String::new(),
    };
    for (name, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match name.as_ref() {
            "subject" => message.subject = value.into_owned(),
            "body" => message.body = value.into_owned(),
            _ => {}
        }
    }
    Some(message)
}

fn offered(world: &Errors) -> Message {
    message_of(world).expect("The page offers no message.")
}

#[then(expr = "the page says the failure has been recorded for the administrator")]
fn recorded_for_the_administrator(world: &mut Errors) {
    assert!(world.answered().body.contains(&words("errors.recorded")));
}

#[then(expr = "the page offers a message to {string}")]
fn offers_a_message_to(world: &mut Errors, email_address: String) {
    assert_eq!(offered(world).to, email_address);
}

#[then(expr = "the page offers no message to the administrator")]
fn offers_no_message(world: &mut Errors) {
    assert!(message_of(world).is_none(), "The page offers a message.");
}

#[then(expr = "the page gives a reference to find the failure by")]
fn the_page_gives_a_reference(world: &mut Errors) {
    assert!(REFERENCE.is_match(&world.answered().body));
}

#[then(expr = "the subject of the message names that reference")]
fn the_subject_names_the_reference(world: &mut Errors) {
    let body = &world.answered().body;
    let reference = REFERENCE
        .find(body)
        .expect("The page gives no reference.")
        .as_str();
    let subject = offered(world).subject;
    assert!(subject.contains(reference), "The subject is \"{subject}\".");
}

#[then(expr = "the message asks what the reader was doing")]
fn the_message_asks(world: &mut Errors) {
    assert_eq!(offered(world).body, words("errors.messageBody"));
}

// What an answer says about keeping it --------------------------------------------------------

#[then(expr = "the answer is kept for the one reader only")]
fn kept_for_the_one_reader(world: &mut Errors) {
    assert_eq!(world.header(CACHE_CONTROL), "private, no-cache");
}

// Named among what it varies by, rather than the whole header, so that adding something else to
// vary by does not fail a scenario about cookies.
fn varies_by(world: &Errors, what: &str) {
    let vary = world.header(VARY);
    assert!(
        vary.split(',')
            .any(|each| each.trim().eq_ignore_ascii_case(what)),
        "The answer varies by {vary}."
    );
}

#[then(expr = "the answer says it varies by the reader's cookies")]
fn varies_by_cookies(world: &mut Errors) {
    varies_by(world, "Cookie");
}

#[then(expr = "the answer says it varies by the languages the browser asks for")]
fn varies_by_languages(world: &mut Errors) {
    varies_by(world, "Accept-Language");
}

#[then(expr = "the answer is kept by nobody")]
fn kept_by_nobody(world: &mut Errors) {
    assert_eq!(world.header(CACHE_CONTROL), "no-store");
}

// What the server logs ----------------------------------------------------------------------------

#[then(expr = "a warning is logged")]
fn a_warning_is_logged(world: &mut Errors) {
    let logged = world.built().logged();
    assert!(
        logged.iter().any(|line| line.severity == Severity::Warn),
        "Nothing was logged as a warning: {logged:?}"
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Errors::cucumber()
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
            "/../../../specs/rust/web-units/errors.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
