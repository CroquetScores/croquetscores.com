//! A page of the help that a language has none of, which the site shows in English. The
//! TypeScript steps were `specs/web/public/help-in-english/helpInEnglish.steps.ts`.
use cucumber::{given, then};
use regex::Regex;

use crate::support::help_folders::{PageToWrite, a_help_holding};
use crate::support::looking::looked_at;
use crate::support::site::site_told;
use crate::support::world::WebWorld;

// A help that has the page in English and in no other language, which is what a language with
// none of it looks like to the site.
async fn help_with_only_english(world: &mut WebWorld, name: &str) {
    a_help_holding(
        world,
        &[PageToWrite {
            tag: "en".to_owned(),
            name: name.to_owned(),
            title: "In English".to_owned(),
            html: "<h1>In English</h1><p>Only the English page is written.</p>".to_owned(),
            released: None,
        }],
        &[],
    )
    .await;
}

#[given("the help has no Welsh privacy statement")]
async fn the_help_has_no_welsh_privacy_statement(world: &mut WebWorld) {
    help_with_only_english(world, "privacy").await;
}

#[given("the help has no Welsh terms of use")]
async fn the_help_has_no_welsh_terms_of_use(world: &mut WebWorld) {
    help_with_only_english(world, "terms-of-use").await;
}

#[given("the help has no Welsh terms of use for those who write")]
async fn the_help_has_no_welsh_terms_of_use_for_those_who_write(world: &mut WebWorld) {
    help_with_only_english(world, "admin/terms-of-use").await;
}

#[given("the help has no Welsh data deletion policy")]
async fn the_help_has_no_welsh_data_deletion_policy(world: &mut WebWorld) {
    help_with_only_english(world, "data-deletion-policy").await;
}

// Told as a deployment is told it, by the settings the site is started with.
#[given(expr = "the site is told its administrator is {string}")]
async fn the_site_is_told_its_administrator_is(world: &mut WebWorld, email_address: String) {
    world.base_url = site_told(&[("ADMINISTRATOR_EMAIL_ADDRESS", &email_address)])
        .await
        .base_url;
}

fn in_english(world: &WebWorld) {
    let page = looked_at(world);
    assert!(
        Regex::new(r#"<article class="help" lang="en""#)
            .expect("the pattern")
            .is_match(page),
        "The page is not in English: {page}"
    );
}

#[then("the statement is in English")]
async fn the_statement_is_in_english(world: &mut WebWorld) {
    in_english(world);
}

#[then("the terms are in English")]
async fn the_terms_are_in_english(world: &mut WebWorld) {
    in_english(world);
}

#[then("the policy is in English")]
async fn the_policy_is_in_english(world: &mut WebWorld) {
    in_english(world);
}
