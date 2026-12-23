//! The steps of `sitemap.feature`: what a sitemap and the robots file name, read from a plain
//! request (`support/on_pages/public_pages.rs`), as a search engine reads them.
use cucumber::then;

use crate::support::on_pages::public_pages::page_asked;
use crate::support::world::WebWorld;

// The addresses a sitemap names, as a search engine reads them.
fn located(world: &WebWorld) -> Vec<String> {
    regex::Regex::new(r"<loc>([^<]*)</loc>")
        .expect("the pattern")
        .captures_iter(&page_asked(world).body)
        .map(|found| found[1].replace("&amp;", "&"))
        .collect()
}

#[then("it is an XML sitemap")]
async fn it_is_an_xml_sitemap(world: &mut WebWorld) {
    let asked = page_asked(world);
    let kind = asked
        .headers
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(kind.contains("xml"), "{kind}");
    assert!(asked.body.contains("<urlset"), "{}", asked.body);
}

#[then(regex = r#"^it lists "([^"]*)"$"#)]
async fn it_lists(world: &mut WebWorld, address: String) {
    assert!(
        located(world).contains(&address),
        "{address} is not listed."
    );
}

#[then(expr = "it does not list {string}")]
async fn it_does_not_list(world: &mut WebWorld, address: String) {
    assert!(!located(world).contains(&address), "{address} is listed.");
}

#[then(regex = r#"^it lists "([^"]*)" once$"#)]
async fn it_lists_once(world: &mut WebWorld, address: String) {
    let times = located(world)
        .iter()
        .filter(|each| **each == address)
        .count();
    assert_eq!(times, 1, "{address} is listed {times} times.");
}

#[then(expr = "it names the sitemap {string}")]
async fn it_names_the_sitemap(world: &mut WebWorld, address: String) {
    let body = &page_asked(world).body;
    assert!(
        located(world).contains(&address) || body.contains(&format!("Sitemap: {address}")),
        "{address} is not named."
    );
}

#[then("it names no sitemap")]
async fn it_names_no_sitemap(world: &mut WebWorld) {
    assert!(!page_asked(world).body.contains("Sitemap:"));
}

#[then("it is checked again before it is used")]
async fn it_is_checked_again_before_it_is_used(world: &mut WebWorld) {
    let said = page_asked(world)
        .headers
        .get("cache-control")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    assert!(said.contains("no-cache"), "{said}");
}
