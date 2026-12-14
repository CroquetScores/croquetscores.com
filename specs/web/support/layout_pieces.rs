//! What the shell puts round a page, as a reader sees it: the site's name in the header and the
//! banner a try website carries. The TypeScript harness's was
//! `specs/web/support/layoutPieces.ts`.
use cucumber::then;

use super::languages::unmarked;
use super::world::WebWorld;

const BANNER: &str = ".try-banner";

#[then(expr = "the header names the site {string}")]
async fn the_header_names_the_site(world: &mut WebWorld, name: String) {
    let shown = world
        .page()
        .locator("header.site-bar .site-name")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The site's name could not be read: {failure}"));
    assert_eq!(shown.trim(), name);
}

// Read against the English words, with the name of the site the scenario's browser addressed
// filled in, so that a banner saying something else, or holding a place the name was never put
// in, is not taken for this one.
#[then("the page carries the try website's banner")]
async fn the_page_carries_the_try_websites_banner(world: &mut WebWorld) {
    let host = world
        .extra_headers
        .get("x-forwarded-host")
        .map_or("", String::as_str);
    let site_name = if host.contains("gateballscores") {
        "Gateball Scores"
    } else {
        "Croquet Scores"
    };
    let shown = unmarked(
        &world
            .page()
            .locator(BANNER)
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The banner could not be read: {failure}")),
    );
    assert_eq!(
        shown.trim(),
        format!(
            "This is a safe place to learn {site_name}. Anything entered here may be removed at \
             any time."
        )
    );
}

#[then("the page carries no try website's banner")]
async fn the_page_carries_no_try_websites_banner(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(BANNER)
            .count()
            .await
            .expect("the banners counted"),
        0
    );
}
