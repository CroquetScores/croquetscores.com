//! The help of every language the site is written in, as the running site sends it, a page at a
//! time, in the language a reader asks for it in. Plain requests, since what is read is the markup
//! of the page and a browser would draw it. Here because the page about the home screen and the
//! first page of the help are both held to being written in every language, in the same words.
//! The TypeScript harness's is `specs/web/support/helpOfEveryLanguage.ts`.
use std::sync::LazyLock;

use cucumber::{given, then, when};
use regex::Regex;

use super::http::client;
use super::world::WebWorld;

/// The page at `address`, asked for in `language`.
///
/// # Panics
///
/// Where the site does not answer, or answers that the page is not there.
pub async fn ask(world: &WebWorld, address: &str, language: &str) -> String {
    let response = client()
        .get(format!("{}{address}", world.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .header("cookie", format!("language={language}"))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{address} was not answered: {failure}"));
    assert_eq!(
        response.status().as_u16(),
        200,
        "{address} in {language} is not there."
    );
    response.text().await.unwrap_or_default()
}

static WRITTEN_IN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<article class="help" lang="([^"]+)""#).expect("the pattern"));
static LANGUAGE_FORM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<form class="language"[\s\S]*?</form>"#).expect("the pattern"));
static SELECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<select[^>]*>([\s\S]*?)</select>").expect("the pattern"));
static OPTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<option[^>]*value="([^"]+)""#).expect("the pattern"));
static TITLED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<article class="help"[\s\S]*?<h1[^>]*>[^<]+</h1>"#).expect("the pattern")
});

// What the page says it is written in, which is not the language asked for where the language has
// not written it and the English page is shown instead.
fn written_in(page: &str) -> Option<&str> {
    WRITTEN_IN
        .captures(page)
        .and_then(|found| found.get(1))
        .map(|found| found.as_str())
}

// The languages the site offers, as the list in its footer names them, less the test locale,
// which is not a language anybody writes the help in.
async fn languages_of(world: &WebWorld) -> Vec<String> {
    let page = ask(world, "/help", "en").await;
    let form = LANGUAGE_FORM
        .find(&page)
        .map(|found| found.as_str())
        .unwrap_or_default();
    let list = SELECT
        .captures(form)
        .and_then(|found| found.get(1))
        .map(|found| found.as_str())
        .expect("The page offers no languages.");
    OPTION
        .captures_iter(list)
        .map(|found| found[1].to_owned())
        .filter(|tag| tag != "en-XA")
        .collect()
}

/// The languages of the help, by their tags.
#[derive(Default)]
struct EveryLanguage(Vec<String>);

/// A language's page as it was read.
#[derive(Clone, Debug)]
pub struct Read {
    pub tag: String,
    pub page: String,
}

/// Each language's page as it was read.
#[derive(Default)]
struct EveryRead(Vec<Read>);

#[given("the help of every language")]
async fn the_help_of_every_language(world: &mut WebWorld) {
    let tags = languages_of(world).await;
    assert!(tags.len() > 1, "The site offers only one language.");
    world.keep(EveryLanguage(tags));
}

/// Reads the page called `name` in every language, each as written in its own.
///
/// # Panics
///
/// Where a language has no page called `name` of its own, or there is no language to read.
pub async fn read_each(world: &mut WebWorld, name: &str) {
    let tags = world
        .kept::<EveryLanguage>()
        .map(|EveryLanguage(tags)| tags.clone())
        .unwrap_or_default();
    let mut read = Vec::new();
    for tag in tags {
        let address = if name.is_empty() {
            "/help".to_owned()
        } else {
            format!("/help/{name}")
        };
        let page = ask(world, &address, &tag).await;
        // Held to being the page in its own language, not the English one shown for want of it,
        // which would pass every scenario about it.
        assert_eq!(
            written_in(&page),
            Some(tag.as_str()),
            "{tag} has no page {name}."
        );
        read.push(Read { tag, page });
    }
    assert!(!read.is_empty(), "No language was read.");
    world.keep(EveryRead(read));
}

#[when(expr = "the page {string} of each is read")]
async fn the_page_of_each_is_read(world: &mut WebWorld, name: String) {
    read_each(world, &name).await;
}

fn every_read(world: &WebWorld) -> &[Read] {
    world
        .kept::<EveryRead>()
        .map(|EveryRead(read)| read.as_slice())
        .unwrap_or_default()
}

#[then("each has a title")]
async fn each_has_a_title(world: &mut WebWorld) {
    for Read { tag, page } in every_read(world) {
        assert!(TITLED.is_match(page), "{tag}");
    }
}

#[then(expr = "each has the bookmark {string}")]
async fn each_has_the_bookmark(world: &mut WebWorld, bookmark: String) {
    for Read { tag, page } in every_read(world) {
        assert!(
            page.contains(&format!(r#"id="{bookmark}""#)),
            "{tag} has no {bookmark}."
        );
    }
}

#[then(expr = "each links to {string}")]
async fn each_links_to(world: &mut WebWorld, address: String) {
    for Read { tag, page } in every_read(world) {
        assert!(
            page.contains(&format!(r#"href="{address}""#)),
            "{tag} does not link to it."
        );
    }
}

/// What was read of each language's page, as the article the site sends.
///
/// # Panics
///
/// Where no page was read.
pub fn each_read(world: &WebWorld) -> &[Read] {
    let read = every_read(world);
    assert!(!read.is_empty(), "No page was read.");
    read
}
