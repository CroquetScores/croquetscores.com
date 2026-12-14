//! The terms of use, read without a browser, as the help pages are. The TypeScript steps were
//! `specs/web/public/terms-of-use/termsOfUse.steps.ts`.
use cucumber::{then, when};
use regex::Regex;

use crate::support::looking::{look, looked_at};
use crate::support::world::WebWorld;

fn assert_matches(world: &WebWorld, pattern: &str) {
    let page = looked_at(world);
    assert!(
        Regex::new(pattern).expect("the pattern").is_match(page),
        "The page does not match {pattern}."
    );
}

#[when("the terms of use are opened")]
async fn the_terms_of_use_are_opened(world: &mut WebWorld) {
    look(world, "/terms-of-use").await;
}

#[when("the terms of use for those who write are opened")]
async fn the_terms_of_use_for_those_who_write_are_opened(world: &mut WebWorld) {
    look(world, "/admin/terms-of-use").await;
}

#[then("the page is the terms of use")]
async fn the_page_is_the_terms_of_use(world: &mut WebWorld) {
    assert_matches(
        world,
        r#"<article class="help"[^>]* data-page="terms-of-use""#,
    );
}

#[then("the page is the terms of use for those who write")]
async fn the_page_is_the_terms_of_use_for_those_who_write(world: &mut WebWorld) {
    assert_matches(
        world,
        r#"<article class="help"[^>]* data-page="admin/terms-of-use""#,
    );
}

#[then("the terms link to the terms of use for those who write")]
async fn the_terms_link_to_the_terms_of_use_for_those_who_write(world: &mut WebWorld) {
    assert_matches(
        world,
        r#"(?s)<article.*<a href="/admin/terms-of-use">.*</article>"#,
    );
}

#[then(expr = "the terms have the heading {string}")]
async fn the_terms_have_the_heading(world: &mut WebWorld, heading: String) {
    let headings: Vec<String> = Regex::new(r"<h[1-6][^>]*>([^<]*)</h[1-6]>")
        .expect("the pattern")
        .captures_iter(looked_at(world))
        .map(|found| found[1].to_owned())
        .collect();
    assert!(
        headings.contains(&heading),
        "The terms have the headings {headings:?}."
    );
}

#[then("the footer links to the terms of use")]
async fn the_footer_links_to_the_terms_of_use(world: &mut WebWorld) {
    assert_matches(world, r#"(?s)<footer.*<a href="/terms-of-use">.*</footer>"#);
}
