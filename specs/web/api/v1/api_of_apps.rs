//! What every scenario about the public API shares: the key an app sends, the address it is said
//! to come from, what it was answered with, and the steps that read an answer for what every
//! answer has (status, code, field, sentence and the headers that say what may be kept). The API
//! is asked as an app asks it, with plain requests and the key as a bearer token, and a key is
//! made as its owner makes one, by the page that makes them, so that nothing of the site's code
//! is named here.
use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::{given, then};
use reqwest::Method;
use reqwest::header::HeaderMap;
use serde_json::{Map, Value};

// Said here, since the steps of the website's own interface take it from here.
pub use crate::api_v1_permissions_permissions::bare;
use crate::support::asking::http::client;
use crate::support::running::control::session_for;
use crate::support::world::WebWorld;

/// What the API answered: its status, its headers, and its body read as JSON, which is an empty
/// object where it said nothing.
#[derive(Clone, Debug)]
pub struct Answer {
    /// The status it answered with.
    pub status: u16,
    /// The headers it answered with.
    pub headers: HeaderMap,
    /// Its body read as JSON, or an empty object where it said nothing.
    pub body: Value,
}

impl Answer {
    /// The value of the header `name`, where the answer has one.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// The field `name` of the body, where it has one.
    pub fn field(&self, name: &str) -> Option<&Value> {
        self.body.get(name)
    }
}

/// What a scenario about the API keeps.
#[derive(Debug, Default)]
pub struct Scene {
    /// The key last made, as its owner was shown it.
    pub key: Option<String>,
    /// The address the next requests are said to come from, if one is said.
    pub address: Option<String>,
    /// What the API last answered.
    pub answer: Option<Answer>,
    /// The answer a request was last made with the mark and date of, to ask again.
    pub earlier: Option<Answer>,
    /// A moment a scenario kept, to ask what changed since.
    #[expect(
        dead_code,
        reason = "a moment to ask what changed since, which no step reads yet"
    )]
    pub kept: Option<String>,
    /// The session of the reader a scenario signed in, as their browser holds it.
    pub session: Option<String>,
    /// The key the caller sends with what it changes, which may be one that does not work.
    pub sends: Option<String>,
}

/// What the scenario keeps about the API, made empty the first time it is asked for.
pub fn scene_of(world: &mut WebWorld) -> &mut Scene {
    world.kept_mut::<Scene>()
}

/// What the scenario keeps about the API, where it has kept anything, without making it.
fn scene_read(world: &WebWorld) -> Option<&Scene> {
    world.kept::<Scene>()
}

/// Headers a request sends, by name, in the order they are said: a later one of the same name
/// is the one sent.
pub type Headers = Vec<(String, String)>;

/// Keeps the key a page shows its owner, as the owner would copy it.
///
/// # Panics
///
/// Where the page shows no key.
pub fn remember_key_shown_by(world: &mut WebWorld, page: &str) {
    let shown = regex::Regex::new(r#"id="api-key-new">(cs_[^<]+)<"#)
        .expect("the pattern")
        .captures(page)
        .map(|found| found[1].to_owned())
        .expect("The page showed no key.");
    scene_of(world).key = Some(shown);
}

/// Makes a key as `address` makes one on the page that makes them, one that may write where
/// `write` says so, and keeps it as its owner was shown it.
///
/// # Panics
///
/// Where the site will not make it.
pub async fn make_key(world: &mut WebWorld, address: &str, write: bool) {
    let session = session_for(address).await;
    let mut form = vec![("label", "An app")];
    if write {
        form.push(("write", "on"));
    }
    let body: String = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(form)
        .finish();
    let answer = client()
        .post(format!("{}/account/api-keys/new", world.base_url))
        .header("cookie", format!("session={session}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("the page that makes keys answered");
    assert_eq!(
        answer.status().as_u16(),
        200,
        "The site would not make the key."
    );
    let page = answer.text().await.unwrap_or_default();
    remember_key_shown_by(world, &page);
}

/// The key last made.
///
/// # Panics
///
/// Where none was made.
pub fn key_made(world: &WebWorld) -> String {
    scene_read(world)
        .and_then(|scene| scene.key.clone())
        .expect("No key was made.")
}

static ADDRESSES_GIVEN: AtomicUsize = AtomicUsize::new(0);

/// An address no other scenario of the run has asked from.
pub fn next_address() -> String {
    let given = ADDRESSES_GIVEN.fetch_add(1, Ordering::SeqCst) + 1;
    format!("10.20.{}.{}", (given / 250) % 250, (given % 250) + 1)
}

/// What a request sends to be counted against an address the scenario chose.
pub fn as_if_from(world: &WebWorld) -> Headers {
    scene_read(world)
        .and_then(|scene| scene.address.clone())
        .map_or_else(Vec::new, |address| {
            vec![("x-forwarded-for".to_owned(), address)]
        })
}

// Sends what has been made ready, and keeps what it was answered as the answer the steps read.
async fn sent(world: &mut WebWorld, path: &str, request: reqwest::RequestBuilder) -> Answer {
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = answer.status().as_u16();
    let headers = answer.headers().clone();
    let text = answer.text().await.unwrap_or_default();
    let body = if text.is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(&text)
            .unwrap_or_else(|failure| panic!("{path} answered {text}, not JSON ({failure})"))
    };
    let said = Answer {
        status,
        headers,
        body,
    };
    scene_of(world).answer = Some(said.clone());
    said
}

/// Asks the API for `path` with a GET, sending `headers`, and keeps the answer.
///
/// # Panics
///
/// Where the site does not answer, or answers something that is not JSON.
pub async fn asked(world: &mut WebWorld, path: &str, headers: &[(String, String)]) -> Answer {
    // An address of its own, as `told` has, so that a caller with no key or a key that does not
    // work, who is counted by address, is not counted with every other scenario asking at the
    // same moment: they would use up its allowance between them and be answered 429 where the
    // scenario expects 401.
    let scene = scene_of(world);
    if scene.address.is_none() {
        scene.address = Some(next_address());
    }
    let mut request = client().get(format!("{}{path}", world.base_url));
    for (name, value) in as_if_from(world).iter().chain(headers) {
        request = request.header(name, value);
    }
    sent(world, path, request).await
}

/// Changes something as a caller does: with the session of the reader the scenario signed in, as
/// their browser sends it from the site's own pages, and with the key it chose to send, as an app
/// does. Either, both or neither, since which of them a route goes by is what the scenarios are
/// about.
///
/// # Panics
///
/// Where the site does not answer, or answers something that is not JSON.
pub async fn told(world: &mut WebWorld, method: Method, path: &str, body: Option<Value>) -> Answer {
    let body = body.map(|body| ("application/json", body.to_string()));
    told_in(world, method, path, body).await
}

/// The API asked as [`told`] asks it, with a body sent as it is given, of the type given with it,
/// for a scenario about what a body says before it is read, which JSON made here could not say.
pub async fn told_in(
    world: &mut WebWorld,
    method: Method,
    path: &str,
    body: Option<(&str, String)>,
) -> Answer {
    // Each scenario asks from an address of its own unless it chose one, so that what one is
    // refused is not counted against the next: a caller with no key is counted by its address,
    // and they would all be one address here.
    let scene = scene_of(world);
    if scene.address.is_none() {
        scene.address = Some(next_address());
    }
    let (session, sends) = (scene.session.clone(), scene.sends.clone());
    let mut request = client().request(method, format!("{}{path}", world.base_url));
    for (name, value) in as_if_from(world) {
        request = request.header(name, value);
    }
    if let Some(session) = session {
        request = request
            .header("cookie", format!("session={session}"))
            .header("sec-fetch-site", "same-origin");
    }
    if let Some(sends) = sends {
        for (name, value) in bearer(&sends) {
            request = request.header(name, value);
        }
    }
    if let Some((kind, body)) = body {
        request = request.header("content-type", kind).body(body);
    }
    sent(world, path, request).await
}

/// The header that sends `key` as an app sends it.
pub fn bearer(key: &str) -> Headers {
    vec![("authorization".to_owned(), format!("Bearer {key}"))]
}

/// The header that sends the key last made, as an app sends it.
///
/// # Panics
///
/// Where none was made.
pub fn with_that_key(world: &WebWorld) -> Headers {
    bearer(&key_made(world))
}

/// The mark the first full answer gave, which is kept as the answer asked about again, since a
/// 304 repeats none: a scenario that asks again more than once asks about the same thing.
///
/// # Panics
///
/// Where nothing has been asked of the API, or the answer gave no mark.
pub fn the_mark_it_gave(world: &mut WebWorld) -> String {
    if scene_of(world).earlier.is_none() {
        let first = answered(world).clone();
        scene_of(world).earlier = Some(first);
    }
    scene_of(world)
        .earlier
        .as_ref()
        .and_then(|earlier| earlier.header("etag"))
        .expect("The API gave no mark.")
        .to_owned()
}

/// What the API last answered.
///
/// # Panics
///
/// Where nothing has been asked of it.
pub fn answered(world: &WebWorld) -> &Answer {
    scene_read(world)
        .and_then(|scene| scene.answer.as_ref())
        .expect("Nothing has been asked of the API.")
}

/// What a field of an answer says, written as JavaScript's `String` writes it: a string as it is,
/// and anything else as JSON.
pub fn said_as_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(said)) => said.clone(),
        Some(other) => other.to_string(),
        None => "undefined".to_owned(),
    }
}

#[given(expr = "{string} has made a key that may read and write")]
async fn has_made_a_key_that_may_read_and_write(world: &mut WebWorld, address: String) {
    make_key(world, &address, true).await;
}

#[given(expr = "{string} has made a key that may only read")]
async fn has_made_a_key_that_may_only_read(world: &mut WebWorld, address: String) {
    make_key(world, &address, false).await;
}

#[given(expr = "the caller is signed in as {string}")]
async fn the_caller_is_signed_in_as(world: &mut WebWorld, address: String) {
    let session = session_for(&address).await;
    scene_of(world).session = Some(session);
}

// The session the browser held, given up, as signing out gives it up.
#[given("the caller is signed out")]
async fn the_caller_is_signed_out(world: &mut WebWorld) {
    scene_of(world).session = None;
}

#[given("the caller sends that key")]
async fn the_caller_sends_that_key(world: &mut WebWorld) {
    let key = key_made(world);
    scene_of(world).sends = Some(key);
}

#[given(expr = "the caller sends the key {string}")]
async fn the_caller_sends_the_key(world: &mut WebWorld, key: String) {
    scene_of(world).sends = Some(key);
}

#[given(expr = "the caller is at the address {string}")]
async fn the_caller_is_at_the_address(world: &mut WebWorld, address: String) {
    scene_of(world).address = Some(address);
}

#[then(expr = "the API answers {int}")]
async fn the_api_answers(world: &mut WebWorld, status: u16) {
    let answer = answered(world);
    assert_eq!(answer.status, status, "{}", answer.body);
}

#[then(expr = "the API's code is {string}")]
async fn the_apis_code_is(world: &mut WebWorld, code: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("code"),
        Some(&Value::String(code)),
        "{}",
        answer.body
    );
}

#[then(expr = "the API says the field at fault is {string}")]
async fn the_api_says_the_field_at_fault_is(world: &mut WebWorld, field: String) {
    let answer = answered(world);
    assert_eq!(
        answer.field("field"),
        Some(&Value::String(field)),
        "{}",
        answer.body
    );
}

#[then("the API says no field was at fault")]
async fn the_api_says_no_field_was_at_fault(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.field("field"), None, "{}", answer.body);
}

#[then("the API says a sentence")]
async fn the_api_says_a_sentence(world: &mut WebWorld) {
    let message = answered(world).field("message");
    assert!(
        message
            .and_then(Value::as_str)
            .is_some_and(|said| !said.is_empty()),
        "The API said no sentence."
    );
}

#[then("the API says nothing more")]
async fn the_api_says_nothing_more(world: &mut WebWorld) {
    assert_eq!(answered(world).body, Value::Object(Map::new()));
}

#[then("the API asks for a bearer token")]
async fn the_api_asks_for_a_bearer_token(world: &mut WebWorld) {
    let asks = answered(world)
        .header("www-authenticate")
        .unwrap_or_default();
    assert!(asks.starts_with("Bearer"), "{asks}");
}

#[then("the API says the answer is not to be kept")]
async fn the_api_says_the_answer_is_not_to_be_kept(world: &mut WebWorld) {
    assert_eq!(answered(world).header("cache-control"), Some("no-store"));
}

#[then("the API says the answer depends on the Authorization header")]
async fn the_api_says_the_answer_depends_on_the_authorization_header(world: &mut WebWorld) {
    let vary = answered(world).header("vary").unwrap_or_default();
    assert!(vary.to_lowercase().contains("authorization"), "{vary}");
}
