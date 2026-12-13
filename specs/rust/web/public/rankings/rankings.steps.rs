//! The file asked for, and the lines of it a scenario reads. Which kind of file it is says how its
//! lines are had (`rankings_text_file.steps.rs`, `rankings_workbook.steps.rs`); the words for a
//! line are the same for both. The TypeScript is `specs/web/public/rankings/rankings.steps.ts`.
use cucumber::{then, when};
use playwright_rs::AriaRole;
use playwright_rs::protocol::GetByRoleOptions;

use crate::public_rankings_the_file::{file_name_of, given_to, is_a_file, lines_read, request};
use crate::support::world::WebWorld;

// What is asked for --------------------------------------------------------------------------

#[when(expr = "the address {string} is requested")]
async fn the_address_is_requested(world: &mut WebWorld, path: String) {
    request(world, &path).await;
}

/// Where the tournament the scenario made last is now found, as a path with no slash before it.
///
/// # Panics
///
/// Where the scenario made no tournament.
pub fn last_tournament_address(world: &WebWorld) -> String {
    let last = world
        .last_tournament
        .as_ref()
        .expect("No tournament was made.");
    world
        .tournaments
        .get(last)
        .map_or_else(|| "undefined".to_owned(), |made| made.address.clone())
}

// The tournament the scenario made last, by where it is now found, since a name too long to say
// twice is not worth typing in the address.
#[when("the address of that tournament's rankings is requested")]
async fn the_address_of_that_tournaments_rankings_is_requested(world: &mut WebWorld) {
    let address = last_tournament_address(world);
    request(world, &format!("/{address}/rankings")).await;
}

// Whether a file is given --------------------------------------------------------------------

#[then("a file is given")]
async fn a_file_is_given(world: &mut WebWorld) {
    let given = given_to(world);
    assert!(is_a_file(given), "Status {}, not a file.", given.status);
}

#[then("no file is given")]
async fn no_file_is_given(world: &mut WebWorld) {
    assert!(!is_a_file(given_to(world)), "A file was given.");
}

#[then("the file given is a text file")]
async fn the_file_given_is_a_text_file(world: &mut WebWorld) {
    let kind = given_to(world).header("content-type");
    assert!(kind.starts_with("text/plain"), "It is given as {kind}.");
}

#[then("the file given is a spreadsheet")]
async fn the_file_given_is_a_spreadsheet(world: &mut WebWorld) {
    let kind = given_to(world).header("content-type");
    assert!(
        kind.ends_with("spreadsheetml.sheet"),
        "It is given as {kind}."
    );
}

#[then(expr = "the file given is called {string}")]
async fn the_file_given_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(file_name_of(given_to(world)), name);
}

#[then(expr = "the address given is {string}")]
async fn the_address_given_is(world: &mut WebWorld, path: String) {
    assert_eq!(given_to(world).path, path);
}

// What the page that says why holds ----------------------------------------------------------

#[then(expr = "the page names the tournament {string}")]
async fn the_page_names_the_tournament(world: &mut WebWorld, name: String) {
    let shown = world
        .page()
        .locator("main")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert!(shown.contains(&name), "The page says {shown:?}.");
}

// The tournament's own name in the bar above, which leads to its page.
#[when(expr = "the link {string} is pressed")]
async fn the_link_is_pressed(world: &mut WebWorld, name: String) {
    let page = world.page();
    page.get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(name.clone()).exact(true)),
    )
    .first()
    .click(None)
    .await
    .unwrap_or_else(|failure| panic!("The link {name} could not be pressed: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

// A tournament put back ----------------------------------------------------------------------

// Lines --------------------------------------------------------------------------------------

const ORDINALS: [&str; 18] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
];

fn place_of(which: &str) -> usize {
    ORDINALS
        .iter()
        .position(|&each| each == which)
        .unwrap_or_else(|| panic!("There is no {which} line."))
}

fn line_at<'a>(world: &'a WebWorld, which: &str) -> &'a str {
    &lines_read(world)
        .get(place_of(which))
        .unwrap_or_else(|| panic!("The file has no {which} line."))
        .text
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth) line is "(.*)"$"#
)]
async fn the_line_is(world: &mut WebWorld, which: String, text: String) {
    assert_eq!(line_at(world, &which).trim_end(), text);
}

#[then(
    regex = r"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth) line is blank$"
)]
async fn the_line_is_blank(world: &mut WebWorld, which: String) {
    assert_eq!(line_at(world, &which), "");
}

#[then(
    regex = r"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth) line is in bold$"
)]
async fn the_line_is_in_bold(world: &mut WebWorld, which: String) {
    let line = lines_read(world).get(place_of(&which));
    assert!(
        line.is_some_and(|line| line.bold),
        "The {which} line is not in bold."
    );
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth) line starts "(.*)"$"#
)]
async fn the_line_starts(world: &mut WebWorld, which: String, start: String) {
    let line = line_at(world, &which);
    assert!(line.starts_with(&start), "The {which} line is {line:?}.");
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth) line ends "(.*)"$"#
)]
async fn the_line_ends(world: &mut WebWorld, which: String, end: String) {
    let line = line_at(world, &which);
    assert!(line.ends_with(&end), "The {which} line is {line:?}.");
}
