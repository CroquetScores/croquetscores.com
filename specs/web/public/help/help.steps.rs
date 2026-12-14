//! The help, read as the reader's browser sends for it, in the language the reader has chosen or
//! the browser asks for. The TypeScript steps were `specs/web/public/help/help.steps.ts`.
use std::str::FromStr;

use cucumber::{given, then, when};
use regex::Regex;
use reqwest::Response;
use reqwest::header::HeaderMap;

use crate::support::headers::telling;
use crate::support::help_folders::{PageToWrite, PictureToWrite, a_help_holding};
use crate::support::http::client;
use crate::support::world::{Looked, WebWorld};

// The languages a scenario names, in the words a reader would use, and the tag the site knows each
// by.
const LANGUAGES: [(&str, &str); 5] = [
    ("English", "en"),
    ("Welsh", "cy"),
    ("Swedish", "sv"),
    ("German", "de"),
    ("Egyptian Arabic", "ar-EG"),
];

/// A language a scenario names, held as the tag the site knows it by. Unquoted, so that a step
/// saying "the page is in Welsh" is not mistaken for one saying "the page is in "cy"".
#[derive(Debug, cucumber::Parameter)]
#[param(
    name = "helpLanguage",
    regex = "English|Welsh|Swedish|German|Egyptian Arabic"
)]
struct HelpLanguage(&'static str);

impl FromStr for HelpLanguage {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        LANGUAGES
            .iter()
            .find(|&&(each, _)| each == name)
            .map(|&(_, tag)| Self(tag))
            .ok_or_else(|| format!("{name} is no language the help is read in."))
    }
}

/// What the site last answered, as the reader's browser sent for it.
struct Answer {
    body: String,
    headers: HeaderMap,
}

// What the reader's browser sends, which is a cookie where the reader has chosen a language and
// the languages it asks for where it says so.
async fn open(world: &WebWorld, address: &str) -> Response {
    let mut request = client().get(format!("{}{address}", world.base_url));
    for (name, value) in &world.extra_headers {
        request = request.header(name, value);
    }
    request
        .header("x-forwarded-host", "croquetscores.com")
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{address} was not answered: {failure}"))
}

async fn read(world: &mut WebWorld, address: &str) {
    let response = open(world, address).await;
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let body = response.text().await.unwrap_or_default();
    // Kept where the steps that ask of a page's status look.
    world.looked = Some(Looked {
        body: body.clone(),
        status,
    });
    world.keep(Answer { body, headers });
}

#[given(expr = "the reader has chosen {helpLanguage}")]
async fn the_reader_has_chosen(world: &mut WebWorld, language: HelpLanguage) {
    telling(world, "cookie", &format!("language={}", language.0)).await;
}

// The browser's own request header, and so what the site goes by where the reader has chosen
// nothing.
#[given(expr = "a browser that asks for {helpLanguage}")]
async fn a_browser_that_asks_for(world: &mut WebWorld, language: HelpLanguage) {
    telling(world, "accept-language", language.0).await;
}

// A help that has the page in English and in no other language, with a picture of its own, which
// is what a language with none of it looks like to the site.
fn picture(language: &str) -> Vec<u8> {
    format!("{language} picture").into_bytes()
}

fn page_with_a_picture(tag: &str, name: &str) -> PageToWrite {
    PageToWrite {
        tag: tag.to_owned(),
        name: name.to_owned(),
        title: "Players".to_owned(),
        html: format!(
            "<h1>Players</h1>\n<p><img src=\"/help/images/{name}.png\" alt=\"Players\"></p>"
        ),
        released: None,
    }
}

fn picture_in(tag: &str, name: &str, language: &str) -> PictureToWrite {
    PictureToWrite {
        tag: tag.to_owned(),
        name: format!("{name}.png"),
        bytes: picture(language),
    }
}

#[given(expr = "the help has the page {string} only in English")]
async fn the_help_has_the_page_only_in_english(world: &mut WebWorld, name: String) {
    a_help_holding(
        world,
        &[page_with_a_picture("en", &name)],
        &[picture_in("en", &name, "English")],
    )
    .await;
}

#[given(
    expr = "the help has the page {string} in English and in Welsh, each with a picture of its own"
)]
async fn the_help_has_the_page_in_english_and_in_welsh_each_with_a_picture_of_its_own(
    world: &mut WebWorld,
    name: String,
) {
    a_help_holding(
        world,
        &[
            page_with_a_picture("en", &name),
            page_with_a_picture("cy", &name),
        ],
        &[
            picture_in("en", &name, "English"),
            picture_in("cy", &name, "Welsh"),
        ],
    )
    .await;
}

#[given(
    expr = "the help has the page {string} in English and in Welsh, with a picture made only in English"
)]
async fn the_help_has_the_page_in_english_and_in_welsh_with_a_picture_made_only_in_english(
    world: &mut WebWorld,
    name: String,
) {
    a_help_holding(
        world,
        &[
            page_with_a_picture("en", &name),
            page_with_a_picture("cy", &name),
        ],
        &[picture_in("en", &name, "English")],
    )
    .await;
}

#[when("the help is opened")]
async fn the_help_is_opened(world: &mut WebWorld) {
    read(world, "/help").await;
}

#[when("the help is opened with a slash after its address")]
async fn the_help_is_opened_with_a_slash(world: &mut WebWorld) {
    read(world, "/help/").await;
}

#[when(expr = "the help page {string} is opened")]
async fn the_help_page_is_opened(world: &mut WebWorld, name: String) {
    read(world, &format!("/help/{name}")).await;
}

fn answer(world: &WebWorld) -> &Answer {
    world.kept::<Answer>().expect("No page was opened.")
}

fn article(world: &WebWorld) -> &str {
    Regex::new(r#"<article class="help"[^>]*>"#)
        .expect("the pattern")
        .find(&answer(world).body)
        .expect("The page is not a page of the help.")
        .as_str()
}

fn matches(pattern: &str, text: &str) {
    assert!(
        Regex::new(pattern).expect("the pattern").is_match(text),
        "{text} does not match {pattern}."
    );
}

#[then(expr = "the page is in {helpLanguage}")]
async fn the_page_is_in(world: &mut WebWorld, language: HelpLanguage) {
    matches(&format!(r#"lang="{}""#, language.0), article(world));
}

#[then("the page is shown from right to left")]
async fn the_page_is_shown_from_right_to_left(world: &mut WebWorld) {
    matches(r#"<html[^>]* dir="rtl""#, &answer(world).body);
}

#[then("the page varies by the language the reader has chosen")]
async fn the_page_varies_by_the_language_the_reader_has_chosen(world: &mut WebWorld) {
    let vary = answer(world)
        .headers
        .get("vary")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(vary.contains("Cookie"), "The page does not vary by cookie.");
    assert!(
        vary.contains("Accept-Language"),
        "The page does not vary by what the browser asks for."
    );
}

/// The page of the help a body holds, from its article to the article's end, which is the same
/// whichever address it was read at, where the rest of the body names the address.
fn article_of(body: &str) -> &str {
    let start = body
        .find(r#"<article class="help""#)
        .expect("The page is not a page of the help.");
    let end = body[start..]
        .find("</article>")
        .map_or(body.len(), |end| start + end);
    &body[start..end]
}

#[then("the page is the first page of the help")]
async fn the_page_is_the_first_page_of_the_help(world: &mut WebWorld) {
    let first = open(world, "/help")
        .await
        .text()
        .await
        .expect("the first page of the help read");
    assert_eq!(
        article_of(&answer(world).body),
        article_of(&first),
        "The page is not the first page of the help."
    );
}

#[then("the page is the one about players in a standard tournament")]
async fn the_page_is_the_one_about_players_in_a_standard_tournament(world: &mut WebWorld) {
    matches(
        r#"data-page="tournament-managers/standard-tournament/players""#,
        article(world),
    );
}

#[then("the page is the one about the home screen")]
async fn the_page_is_the_one_about_the_home_screen(world: &mut WebWorld) {
    matches(r#"data-page="readers/home-screen""#, article(world));
}

#[then("the page is the one for world ranking officers")]
async fn the_page_is_the_one_for_world_ranking_officers(world: &mut WebWorld) {
    matches(r#"data-page="world-ranking-officers""#, article(world));
}

async fn every_that_leads_somewhere(world: &WebWorld, attribute: &str, prefix: &str) {
    let found: Vec<String> = Regex::new(&format!(r#"{attribute}="([^"]+)""#))
        .expect("the pattern")
        .captures_iter(&answer(world).body)
        .map(|found| found[1].replace("&amp;", "&"))
        .filter(|address| address.starts_with(prefix))
        .collect();
    assert!(
        !found.is_empty(),
        "The page has no {attribute} to {prefix}."
    );
    for address in found {
        let asked = address.split('#').next().unwrap_or_default();
        let response = open(world, asked).await;
        let status = response.status().as_u16();
        let _ = response.bytes().await;
        assert_eq!(status, 200, "{address} is not there.");
    }
}

#[then("every link into the help leads to a page")]
async fn every_link_into_the_help_leads_to_a_page(world: &mut WebWorld) {
    every_that_leads_somewhere(world, "href", "/help/").await;
}

#[then("every picture is found")]
async fn every_picture_is_found(world: &mut WebWorld) {
    every_that_leads_somewhere(world, "src", "/help/images/").await;
}

// The picture a page shows first, asked for as the page names it.
async fn first_picture(world: &WebWorld) -> Response {
    let address = Regex::new(r#"<img [^>]*src="([^"]+)""#)
        .expect("the pattern")
        .captures(&answer(world).body)
        .map(|found| found[1].replace("&amp;", "&"))
        .expect("The page shows no picture.");
    open(world, &address).await
}

// Told apart by what is in it, which the scenario wrote for each language.
#[then(expr = "the first picture on the page is the {helpLanguage} one")]
async fn the_first_picture_on_the_page_is_the_one(world: &mut WebWorld, language: HelpLanguage) {
    let shown = first_picture(world)
        .await
        .bytes()
        .await
        .expect("the picture read");
    let name = LANGUAGES
        .iter()
        .find(|&&(_, tag)| tag == language.0)
        .map(|&(name, _)| name)
        .expect("a language named");
    assert!(
        shown.as_ref() == picture(name).as_slice(),
        "The picture is not that language's."
    );
}

#[then("the first picture on the page asks to be checked again")]
async fn the_first_picture_on_the_page_asks_to_be_checked_again(world: &mut WebWorld) {
    let response = first_picture(world).await;
    let headers = response.headers().clone();
    let _ = response.bytes().await;
    let cache_control = headers
        .get("cache-control")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(cache_control.contains("no-cache"), "{cache_control}");
    assert!(headers.get("etag").is_some(), "The picture has no etag.");
}
