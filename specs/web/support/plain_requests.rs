//! What the features that ask the site with plain requests share: the answer last given, how the
//! site is asked, and what is said of an answer in the same words by more than one of them. Plain
//! requests, since what is read is what the site sends and not how a browser draws it. Here rather
//! than beside one feature, because two definitions of the same words leave cucumber unable to
//! choose. The TypeScript harness's was `specs/web/support/plainRequests.ts`.
use cucumber::{given, then, when};
use reqwest::header::HeaderMap;
use serde_json::Value;

use super::http::client;
use super::world::WebWorld;

/// What the site answered.
#[derive(Clone, Debug)]
pub struct Answered {
    /// Its HTTP status.
    pub status: u16,
    /// Its headers.
    pub headers: HeaderMap,
    /// Its body, as text.
    pub body: String,
}

impl Answered {
    /// The value of the header `name`, where the answer has one.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// Every `Set-Cookie` the answer carries.
    pub fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all("set-cookie")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .map(str::to_owned)
            .collect()
    }
}

/// Keeps what the site answered, as the answer the scenario's steps read.
pub fn keep_answer(world: &mut WebWorld, answer: Answered) {
    world.keep(answer);
}

/// What the site last answered the scenario.
///
/// # Panics
///
/// Where nothing has been asked for.
pub fn answered_of(world: &WebWorld) -> &Answered {
    world
        .kept::<Answered>()
        .expect("Nothing has been asked for.")
}

/// What the site last answered, read as the JSON it is.
///
/// # Panics
///
/// Where nothing has been asked for, or the answer is not JSON.
pub fn json_of(world: &WebWorld) -> Value {
    let body = &answered_of(world).body;
    serde_json::from_str(body).unwrap_or_else(|failure| panic!("{body} is not JSON ({failure})"))
}

/// How a plain request is sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlainMethod {
    /// A GET.
    #[default]
    Get,
    /// A POST.
    Post,
}

/// What a plain request carries besides its address.
#[derive(Clone, Debug, Default)]
pub struct Plainly {
    /// How it asks.
    pub method: PlainMethod,
    /// What it sends, where it sends anything.
    pub body: Option<String>,
    /// Whether the body is a form, as a browser sends one, rather than JSON.
    pub form: bool,
}

/// Asks the site for `path` as the scenario's reader would: with the session they hold as the
/// cookie, the languages their browser asks for, and the website a proxy says was asked for. A
/// change is said to come from the site's own page, as a form posted from it does, so that what is
/// asked about is the answer and not the guard against other sites.
///
/// # Panics
///
/// Where the site does not answer.
pub async fn ask_plainly(world: &mut WebWorld, path: &str, options: Plainly) {
    let url = format!("{}{path}", world.base_url);
    let mut request = match options.method {
        PlainMethod::Get => client().get(&url),
        PlainMethod::Post => client().post(&url),
    };
    for (name, value) in &world.extra_headers {
        request = request.header(name, value);
    }
    request = request.header("x-forwarded-host", "croquetscores.com");
    if let Some(session) = &world.api_session {
        request = request.header("cookie", format!("session={session}"));
    }
    if options.method == PlainMethod::Post {
        request = request.header("sec-fetch-site", "same-origin").header(
            "content-type",
            if options.form {
                "application/x-www-form-urlencoded"
            } else {
                "application/json"
            },
        );
    }
    if let Some(body) = options.body {
        request = request.body(body);
    }
    let response = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let body = response.text().await.unwrap_or_default();
    keep_answer(
        world,
        Answered {
            status,
            headers,
            body,
        },
    );
}

// Said literally, so that a changed wording fails the scenarios that say it.
const UNAVAILABLE: &str = "The site is unavailable";
const FAILED: &str = "Something went wrong";

// Asking ------------------------------------------------------------------------------------------

// Said as a Given as well as a When by being defined once, which cucumber lets either keyword use
// only where it is defined for each: so it is given to each.
#[given("the home page is asked for")]
#[when("the home page is asked for")]
async fn the_home_page_is_asked_for(world: &mut WebWorld) {
    ask_plainly(world, "/", Plainly::default()).await;
}

#[given("the tournaments are asked for through the API")]
#[when("the tournaments are asked for through the API")]
async fn the_tournaments_are_asked_for_through_the_api(world: &mut WebWorld) {
    ask_plainly(world, "/api/v1/tournaments?year=2026", Plainly::default()).await;
}

// What an answer says -------------------------------------------------------------------------------

#[then("the reader is told the site is unavailable")]
fn the_reader_is_told_the_site_is_unavailable(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 503, "{}", answered.body);
    assert!(
        answered.body.contains(UNAVAILABLE),
        "The page does not say so."
    );
}

#[then("the route answers that the site is unavailable")]
fn the_route_answers_that_the_site_is_unavailable(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 503, "{}", answered.body);
}

// The website's own API names a refusal as its error and the apps' as its code.
#[then(expr = "the answer says {string}")]
fn the_answer_says(world: &mut WebWorld, code: String) {
    let said = json_of(world);
    let named = said
        .get("error")
        .filter(|error| !error.is_null())
        .or_else(|| said.get("code"));
    assert_eq!(named, Some(&Value::String(code)), "{said}");
}

#[then("the home page is answered")]
fn the_home_page_is_answered(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
    assert!(
        answered
            .header("content-type")
            .unwrap_or_default()
            .starts_with("text/html")
    );
}

#[then("the page does not say the server failed")]
fn the_page_does_not_say_the_server_failed(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert!(
        answered
            .header("content-type")
            .unwrap_or_default()
            .starts_with("text/html")
    );
    assert!(!answered.body.contains(FAILED), "{}", answered.body);
}

#[then("the answer does not take the session cookie away")]
fn the_answer_does_not_take_the_session_cookie_away(world: &mut WebWorld) {
    let touched: Vec<String> = answered_of(world)
        .set_cookies()
        .into_iter()
        .filter(|cookie| cookie.starts_with("session="))
        .collect();
    assert!(touched.is_empty(), "{touched:?}");
}

#[then("the account menu does not offer the account's own pages")]
fn the_account_menu_does_not_offer_the_accounts_own_pages(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(!body.contains(r#"href="/account/profile""#));
    assert!(!body.contains(r#"action="/account/sign-out""#));
}

#[then("the answer is kept for the one reader only")]
fn the_answer_is_kept_for_the_one_reader_only(world: &mut WebWorld) {
    assert_eq!(
        answered_of(world).header("cache-control"),
        Some("private, no-cache")
    );
}

#[then("the answer is kept by nobody")]
fn the_answer_is_kept_by_nobody(world: &mut WebWorld) {
    assert_eq!(answered_of(world).header("cache-control"), Some("no-store"));
}
