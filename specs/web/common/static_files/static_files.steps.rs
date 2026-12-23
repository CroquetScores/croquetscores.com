//! The steps of `static_files.feature`: the files a page is made of, asked for as a browser asks
//! for them, by the names the page gives them.
use cucumber::{then, when};
use regex::Regex;

use crate::support::asking::plain_requests::{Plainly, answered_of, ask_plainly};
use crate::support::world::WebWorld;

async fn asked(world: &mut WebWorld, path: &str) {
    ask_plainly(world, path, Plainly::default()).await;
}

/// What the home page, or the admin's, names a file by, found as a browser finds it, in the
/// markup.
///
/// # Panics
///
/// Where the page names no file that `pattern` finds.
async fn name_in(world: &mut WebWorld, page: &str, pattern: &str) -> String {
    asked(world, page).await;
    let answered = answered_of(world);
    Regex::new(pattern)
        .expect("the pattern")
        .captures(&answered.body)
        .map_or_else(
            || {
                panic!(
                    "{page} names no such file: {} {} {:?}",
                    answered.status,
                    answered.body.chars().take(300).collect::<String>(),
                    answered.header("location")
                )
            },
            |found| found[1].to_owned(),
        )
}

async fn stylesheet_of_the_site(world: &mut WebWorld) -> String {
    name_in(world, "/", r#"href="(/assets/[^"]+\.css)""#).await
}

fn cache_control(world: &WebWorld) -> Option<&str> {
    answered_of(world).header("cache-control")
}

#[when("the admin's script is asked for")]
async fn the_admins_script_is_asked_for(world: &mut WebWorld) {
    let name = name_in(world, "/admin/", r#"src="(/admin/assets/[^"]+\.js)""#).await;
    asked(world, &name).await;
}

#[when("the admin's stylesheet is asked for")]
async fn the_admins_stylesheet_is_asked_for(world: &mut WebWorld) {
    let name = name_in(world, "/admin/", r#"href="(/admin/assets/[^"]+\.css)""#).await;
    asked(world, &name).await;
}

#[when("the site's stylesheet is asked for by a name with another hash")]
async fn the_sites_stylesheet_is_asked_for_by_a_name_with_another_hash(world: &mut WebWorld) {
    let name = stylesheet_of_the_site(world).await;
    let other = Regex::new(r"\.[0-9a-f]{8}\.css$")
        .expect("the pattern")
        .replace(&name, ".00000000.css")
        .into_owned();
    asked(world, &other).await;
}

#[when("the site's stylesheet is asked for by a name with no hash")]
async fn the_sites_stylesheet_is_asked_for_by_a_name_with_no_hash(world: &mut WebWorld) {
    let name = stylesheet_of_the_site(world).await;
    let unhashed = Regex::new(r"\.[0-9a-f]{8}\.css$")
        .expect("the pattern")
        .replace(&name, ".css")
        .into_owned();
    asked(world, &unhashed).await;
}

#[when(expr = "{string} is asked for")]
async fn is_asked_for(world: &mut WebWorld, path: String) {
    asked(world, &path).await;
}

#[then("the file is served as a stylesheet")]
async fn the_file_is_served_as_a_stylesheet(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200);
    let kind = answered.header("content-type").unwrap_or_default();
    assert!(kind.starts_with("text/css"), "{kind}");
}

#[then("the file is served as a script")]
async fn the_file_is_served_as_a_script(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200);
    let kind = answered.header("content-type").unwrap_or_default();
    assert!(kind.contains("javascript"), "{kind}");
}

#[then("the file is not empty")]
async fn the_file_is_not_empty(world: &mut WebWorld) {
    assert_ne!(answered_of(world).body, "");
}

#[then("the file is kept for a year and never changes")]
async fn the_file_is_kept_for_a_year_and_never_changes(world: &mut WebWorld) {
    assert_eq!(
        cache_control(world),
        Some("public, max-age=31536000, immutable")
    );
}

#[then("the file is kept for a minute")]
async fn the_file_is_kept_for_a_minute(world: &mut WebWorld) {
    assert_eq!(cache_control(world), Some("public, max-age=60"));
}

#[then("the answer is that there is nothing there")]
async fn the_answer_is_that_there_is_nothing_there(world: &mut WebWorld) {
    assert_eq!(answered_of(world).status, 404);
}

#[then("the file is checked again each time it is used")]
async fn the_file_is_checked_again_each_time_it_is_used(world: &mut WebWorld) {
    assert_eq!(cache_control(world), Some("public, max-age=0"));
}

#[then("the answer is the admin's page")]
async fn the_answer_is_the_admins_page(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert_eq!(answered.status, 200);
    assert!(
        answered.body.contains(r#"<div id="root">"#),
        "{}",
        answered.body
    );
}

#[then("the reader is sent to sign in")]
async fn the_reader_is_sent_to_sign_in(world: &mut WebWorld) {
    let answered = answered_of(world);
    assert!((300..400).contains(&answered.status), "{}", answered.status);
    let location = answered.header("location").unwrap_or_default();
    assert!(location.starts_with("/account/sign-in"), "{location}");
}
