//! The steps of `years_fitted.feature`: a page asked for with a plain request, and the rules it
//! links asked for as a browser asks for them, by the address the page gives them.
use cucumber::{given, then, when};
use regex::Regex;

use crate::support::asking::plain_requests::{Plainly, answered_of, ask_plainly};
use crate::support::world::WebWorld;

/// The address of the rules that fit the years that the page last asked for links, and the
/// number of years in it, where it links any.
fn rules_linked(world: &WebWorld) -> Option<(String, String)> {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200, "{}", answered.body);
    Regex::new(r#"<link rel="stylesheet" href="(/years-fitted/(\d+)\.[0-9a-f]{8}\.css)""#)
        .expect("the pattern")
        .captures(&answered.body)
        .map(|found| (found[1].to_owned(), found[2].to_owned()))
}

#[given(expr = "a reader has asked for the page at {string}")]
async fn a_reader_has_asked_for_the_page_at(world: &mut WebWorld, address: String) {
    ask_plainly(world, &address, Plainly::default()).await;
}

#[when("the rules it links are asked for")]
async fn the_rules_it_links_are_asked_for(world: &mut WebWorld) {
    let (address, _) = rules_linked(world).expect("The page links no rules that fit years.");
    ask_plainly(world, &address, Plainly::default()).await;
}

#[then(expr = "it links the rules that fit {int} year(s)")]
async fn it_links_the_rules_that_fit(world: &mut WebWorld, years: u32) {
    let (_, linked) = rules_linked(world).expect("The page links no rules that fit years.");
    assert_eq!(linked, years.to_string());
}

#[then("it links no rules that fit years")]
async fn it_links_no_rules_that_fit_years(world: &mut WebWorld) {
    assert_eq!(rules_linked(world), None);
}

#[then("the file has a rule for the window's width")]
async fn the_file_has_a_rule_for_the_windows_width(world: &mut WebWorld) {
    let body = &answered_of(world).body;
    assert!(body.contains("@container years"), "{body}");
}
