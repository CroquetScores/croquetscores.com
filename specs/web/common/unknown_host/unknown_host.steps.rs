//! The steps of `unknown_host.feature`: what the site answers a request for a website it does not
//! serve, asked in the browser as a proxy in front of the site would forward it.
use std::collections::HashMap;

use cucumber::{given, then, when};
use playwright_rs::protocol::FetchOptions;

use crate::support::asking::headers::telling;
use crate::support::running::site::site_told;
use crate::support::world::WebWorld;

/// What the site last answered the scenario, as the page was opened or as a request was made
/// without one.
struct Answered {
    status: u16,
    content_type: String,
    body: String,
}

fn answered_of(world: &WebWorld) -> &Answered {
    world
        .kept::<Answered>()
        .expect("Nothing has been asked of the site.")
}

/// The value of the header `name` among `headers`, whatever case they were written in.
fn header_in(headers: &HashMap<String, String>, name: &str) -> String {
    headers
        .iter()
        .find(|(each, _)| each.eq_ignore_ascii_case(name))
        .map_or_default(|(_, value)| value.clone())
}

// Said to come from the site itself, as a form posted from its own page is, so that what the
// scenario is about is the host and not the guard that turns away other sites.
const FROM_THE_SITE: (&str, &str) = ("sec-fetch-site", "same-origin");

// As something in front of the site asks: the host the reader typed is forwarded by the proxy the
// site trusts, which the browser's address is.
fn forwarded_for(host: &str) -> HashMap<String, String> {
    HashMap::from([("x-forwarded-host".to_owned(), host.to_owned())])
}

async fn opened(world: &mut WebWorld, host: &str, path: &str) {
    telling(world, "x-forwarded-host", host).await;
    let response = world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"))
        .expect("The page gave no answer.");
    let answered = Answered {
        status: response.status(),
        content_type: header_in(response.headers(), "content-type"),
        body: response.text().await.expect("the page's body"),
    };
    world.keep(answered);
}

/// Asks with the browser's own request context, which does not draw what it is answered, and
/// keeps the answer.
async fn requested(world: &mut WebWorld, path: &str, options: FetchOptions, post: bool) {
    let request = world
        .context()
        .request()
        .await
        .expect("the browser's request context");
    let url = format!("{}{path}", world.base_url);
    let response = if post {
        request.post(&url, options).await
    } else {
        request.get(&url, options).await
    }
    .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let answered = Answered {
        status: response.status(),
        content_type: header_in(response.headers(), "content-type"),
        body: response.text().await.expect("the answer's body"),
    };
    world.keep(answered);
}

#[given("a site")]
async fn a_site(world: &mut WebWorld) {
    assert!(
        !world.base_url.is_empty(),
        "The scenario has no application."
    );
}

#[given("a site told that no proxy forwards requests to it")]
async fn a_site_told_that_no_proxy_forwards_requests_to_it(world: &mut WebWorld) {
    // Told no proxy is to be believed, as a deployment with none is.
    world.base_url = site_told(&[("TRUSTED_PROXY", "")]).await.base_url;
}

#[when(expr = "the sign in page is asked for as {string}")]
async fn the_sign_in_page_is_asked_for_as(world: &mut WebWorld, host: String) {
    opened(world, &host, "/account/sign-in").await;
}

#[when(expr = "the home page is asked for as {string}")]
async fn the_home_page_is_asked_for_as(world: &mut WebWorld, host: String) {
    opened(world, &host, "/").await;
}

#[when(expr = "the API is asked for as {string}")]
async fn the_api_is_asked_for_as(world: &mut WebWorld, host: String) {
    let options = FetchOptions::builder()
        .headers(forwarded_for(&host))
        .build();
    requested(world, "/api/site/tournaments", options, false).await;
}

#[when(expr = "the health check is asked for as {string}")]
async fn the_health_check_is_asked_for_as(world: &mut WebWorld, host: String) {
    let options = FetchOptions::builder()
        .headers(forwarded_for(&host))
        .build();
    requested(world, "/api/site/health", options, false).await;
}

#[when(expr = "the health check is asked for with a query as {string}")]
async fn the_health_check_is_asked_for_with_a_query_as(world: &mut WebWorld, host: String) {
    let options = FetchOptions::builder()
        .headers(forwarded_for(&host))
        .build();
    requested(world, "/api/site/health?probe=1", options, false).await;
}

#[when(expr = "a form is posted as {string}")]
async fn a_form_is_posted_as(world: &mut WebWorld, host: String) {
    let mut headers = forwarded_for(&host);
    headers.insert(FROM_THE_SITE.0.to_owned(), FROM_THE_SITE.1.to_owned());
    // A form, written as a browser writes one, since the request context is given its body as
    // text here and not as fields.
    headers.insert(
        "content-type".to_owned(),
        "application/x-www-form-urlencoded".to_owned(),
    );
    let form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("emailAddress", "someone@example.com")
        .append_pair("password", "nothing")
        .finish();
    let options = FetchOptions::builder()
        .headers(headers)
        .post_data(form)
        .build();
    requested(world, "/account/sign-in", options, true).await;
}

#[then(expr = "the site answers {string}")]
async fn the_site_answers(world: &mut WebWorld, status: String) {
    let answered = answered_of(world);
    let status: u16 = status
        .parse()
        .unwrap_or_else(|_| panic!("{status} is not a status."));
    assert_eq!(answered.status, status, "{}", answered.body);
}

#[then("the answer is a page")]
async fn the_answer_is_a_page(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert!(
        answered.content_type.starts_with("text/html"),
        "{}",
        answered.content_type
    );
    assert!(answered.body.contains("<h1>"), "{}", answered.body);
}

#[then(expr = "the answer carries the code {string}")]
async fn the_answer_carries_the_code(world: &mut WebWorld, code: String) {
    let body = &answered_of(world).body;
    let said: serde_json::Value = serde_json::from_str(body)
        .unwrap_or_else(|failure| panic!("{body} is not JSON ({failure})"));
    assert_eq!(
        said.get("error"),
        Some(&serde_json::Value::String(code)),
        "{said}"
    );
}
