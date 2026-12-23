//! The steps of `language_and_theme.feature`, carried out against
//! `src/crates/web/src/languages/page_words.rs` and `theme.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::header::{ACCEPT_LANGUAGE, COOKIE};
use axum::response::Response;
use axum::routing::get;
use croquetscores_web::languages::page_words::{
    LANGUAGE_COOKIE, Language, speak_to_requests, speaking_of,
};
use croquetscores_web::languages::{
    afrikaans::AFRIKAANS, czech::CZECH, egyptian::EGYPTIAN, english::ENGLISH, german::GERMAN,
    greek::GREEK, latvian::LATVIAN, norwegian::NORWEGIAN, portuguese::PORTUGUESE, spanish::SPANISH,
    swedish::SWEDISH, welsh::WELSH,
};
use croquetscores_web::page::theme::{THEME_COOKIE, read_themes, theme_of};
use cucumber::{World, given, then, when};
use tower::ServiceExt;

/// What the page found it was drawn in: the tag of its language, and the name of its theme.
#[derive(Debug, Clone)]
struct Seen {
    language: String,
    theme: String,
}

/// The languages a scenario offers, what its reader carries and asks for, and what it was shown.
#[derive(Debug, Default, World)]
struct ReadAs {
    offered: Vec<Language>,
    cookies: Vec<String>,
    /// What the browser asks for, a language and the weight it is written with to each, in the
    /// order the scenario asks for them.
    asked: Vec<String>,
    page: Arc<Mutex<Option<Seen>>>,
    answer: Option<Response>,
}

/// The site's catalogue with the tag `tag`, so that a scenario offers what the site could.
///
/// # Panics
///
/// Where the site has no catalogue for `tag`.
fn catalogue(tag: &str) -> Language {
    [
        &*ENGLISH,
        &*AFRIKAANS,
        &*CZECH,
        &*EGYPTIAN,
        &*GERMAN,
        &*GREEK,
        &*LATVIAN,
        &*NORWEGIAN,
        &*PORTUGUESE,
        &*SPANISH,
        &*SWEDISH,
        &*WELSH,
    ]
    .into_iter()
    .find(|language| language.tag == tag)
    .unwrap_or_else(|| panic!("The site has no catalogue for {tag}."))
    .clone()
}

/// What the request for a page was answered with.
///
/// # Panics
///
/// Where nothing has been asked for.
fn answer(world: &ReadAs) -> &Response {
    world.answer.as_ref().expect("Nothing has been asked for.")
}

/// What the page found it was drawn in.
///
/// # Panics
///
/// Where no page was shown.
fn seen(world: &ReadAs) -> Seen {
    world
        .page
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .expect("No page was shown.")
}

/// Offers the site's catalogue for `tag`.
///
/// # Panics
///
/// Where the site has no catalogue for `tag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the site offers {string}")]
fn the_site_offers(world: &mut ReadAs, tag: String) {
    world.offered.push(catalogue(&tag));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader has chosen the language {string}")]
fn the_reader_has_chosen_the_language(world: &mut ReadAs, tag: String) {
    world.cookies.push(format!("{LANGUAGE_COOKIE}={tag}"));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader has chosen the theme {string}")]
fn the_reader_has_chosen_the_theme(world: &mut ReadAs, theme: String) {
    world.cookies.push(format!("{THEME_COOKIE}={theme}"));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader carries a cookie {string} saying {string}")]
fn the_reader_carries_a_cookie(world: &mut ReadAs, name: String, value: String) {
    world.cookies.push(format!("{name}={value}"));
}

#[given(expr = "the browser asks for {string}")]
fn the_browser_asks_for(world: &mut ReadAs, tag: String) {
    world.asked.push(tag);
}

#[given(expr = "the browser asks for any language")]
fn the_browser_asks_for_any_language(world: &mut ReadAs) {
    world.asked.push("*".to_owned());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the browser asks for {string} with a weight of {float}")]
fn the_browser_asks_for_with_a_weight(world: &mut ReadAs, tag: String, weight: f64) {
    world.asked.push(format!("{tag};q={weight}"));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the browser asks for {string} with the weight {string}")]
fn the_browser_asks_for_with_the_weight(world: &mut ReadAs, tag: String, weight: String) {
    world.asked.push(format!("{tag};q={weight}"));
}

/// A router with the two layers under test and a page that keeps what it found it was drawn in,
/// rather than the whole site: what a request is read as does not depend on what a page holds. It
/// is asked in process, so no socket is opened.
///
/// # Panics
///
/// Where the scenario offered no language, as `speak_to_requests` says, or a cookie the reader
/// carries, or what the browser asks for, cannot be sent in a header.
#[when(expr = "a reader asks for a page")]
async fn a_reader_asks_for_a_page(world: &mut ReadAs) {
    let page = Arc::clone(&world.page);
    let pages = Router::new().route(
        "/",
        get(move |request: Request| async move {
            let extensions = request.extensions();
            *page.lock().unwrap_or_else(PoisonError::into_inner) = Some(Seen {
                language: speaking_of(extensions).language.tag.to_owned(),
                theme: theme_of(extensions).name().to_owned(),
            });
        }),
    );
    let router = read_themes(speak_to_requests(pages, world.offered.clone()));
    let mut request = Request::get("/");
    // Sent as bytes, since a cookie of another's, or a language the browser asks for, may be
    // written in letters beyond plain ASCII, which a header given as text refuses.
    if !world.cookies.is_empty() {
        let cookies = HeaderValue::from_bytes(world.cookies.join("; ").as_bytes())
            .expect("The cookies could not be sent.");
        request = request.header(COOKIE, cookies);
    }
    if !world.asked.is_empty() {
        let asked = HeaderValue::from_bytes(world.asked.join(", ").as_bytes())
            .expect("What the browser asks for could not be sent.");
        request = request.header(ACCEPT_LANGUAGE, asked);
    }
    let request = request
        .body(Body::empty())
        .expect("The request could not be made.");
    let answer = router
        .oneshot(request)
        .await
        .expect("A router does not fail to answer.");
    world.answer = Some(answer);
}

/// Checks the language the page found it was drawn in.
///
/// # Panics
///
/// Where the page is not in `tag`, or no page was shown.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page is in {string}")]
fn the_page_is_in(world: &mut ReadAs, tag: String) {
    assert_eq!(seen(world).language, tag);
}

/// Checks the theme the page found it was drawn in.
///
/// # Panics
///
/// Where the page is not in the theme `theme`, or no page was shown.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the page is in the theme {string}")]
fn the_page_is_in_the_theme(world: &mut ReadAs, theme: String) {
    assert_eq!(seen(world).theme, theme);
}

/// Checks the language the answer says it is in.
///
/// # Panics
///
/// Where the answer says another, or says none, as `speaking_of` says, or nothing has been asked
/// for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer says it is in {string}")]
fn the_answer_says_it_is_in(world: &mut ReadAs, tag: String) {
    assert_eq!(speaking_of(answer(world).extensions()).language.tag, tag);
}

/// Checks the theme the answer says it is in.
///
/// # Panics
///
/// Where the answer says another, or nothing has been asked for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the answer says it is in the theme {string}")]
fn the_answer_says_it_is_in_the_theme(world: &mut ReadAs, theme: String) {
    assert_eq!(theme_of(answer(world).extensions()).name(), theme);
}

/// What the runner carries out of these steps: `language_and_theme.feature`, by a world that needs
/// no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<ReadAs>("specs/web-units/languages/language_and_theme.feature")
}
