//! The steps of `search_engines.feature`: what the robots file and a page's headers say to search
//! engines, read from a plain request (`support/on_pages/public_pages.rs`), as a search engine
//! reads them.
use cucumber::{then, when};

use crate::support::on_pages::public_pages::{ask_for, page_asked};
use crate::support::world::WebWorld;

// Where nothing says which website, it is the one the setting is about.
const THE_WEBSITE: &str = "croquetscores.com";

// A page that needs nothing of its reader: the home page.
const A_PAGE: &str = "/";

#[when("the robots file is asked for")]
async fn the_robots_file_is_asked_for(world: &mut WebWorld) {
    ask_for(world, "/robots.txt", THE_WEBSITE, None).await;
}

#[when("a page is asked for")]
async fn a_page_is_asked_for(world: &mut WebWorld) {
    ask_for(world, A_PAGE, THE_WEBSITE, None).await;
}

#[when(expr = "a page of the website at {string} is asked for")]
async fn a_page_of_the_website_at_is_asked_for(world: &mut WebWorld, address: String) {
    ask_for(world, A_PAGE, &address, None).await;
}

// The site is reached at its own address, which is no website's, and the proxy in front of it says
// which website the reader asked for.
#[when(expr = "a page is asked for by way of the proxy for {string}")]
async fn a_page_is_asked_for_by_way_of_the_proxy_for(world: &mut WebWorld, forwarded: String) {
    ask_for(world, A_PAGE, &forwarded, None).await;
}

// Lines rather than a substring, so that "/" is not found inside "/admin".
fn disallowed(world: &WebWorld) -> Vec<&str> {
    page_asked(world)
        .body
        .split('\n')
        .filter_map(|line| line.strip_prefix("Disallow: "))
        .collect()
}

#[then(expr = "it disallows {string}")]
async fn it_disallows(world: &mut WebWorld, path: String) {
    assert!(
        disallowed(world).contains(&path.as_str()),
        "{path} is not disallowed."
    );
}

#[then(expr = "it does not disallow {string}")]
async fn it_does_not_disallow(world: &mut WebWorld, path: String) {
    assert!(
        !disallowed(world).contains(&path.as_str()),
        "{path} is disallowed."
    );
}

fn robots_tag(world: &WebWorld) -> Option<&str> {
    page_asked(world)
        .headers
        .get("x-robots-tag")
        .and_then(|value| value.to_str().ok())
}

#[then("it asks not to be indexed")]
async fn it_asks_not_to_be_indexed(world: &mut WebWorld) {
    let said = robots_tag(world).unwrap_or_default();
    assert!(said.contains("noindex"), "{said}");
}

#[then("it does not ask not to be indexed")]
async fn it_does_not_ask_not_to_be_indexed(world: &mut WebWorld) {
    assert_eq!(robots_tag(world), None);
}

#[then(expr = "the answer varies by {string}")]
async fn the_answer_varies_by(world: &mut WebWorld, by: String) {
    let varies: Vec<String> = page_asked(world)
        .headers
        .get("vary")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .split(',')
        .map(|each| each.trim().to_lowercase())
        .collect();
    assert!(
        varies.contains(&by.to_lowercase()),
        "It does not vary by {by}."
    );
}
