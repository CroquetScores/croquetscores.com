//! The steps of what the public pages of a tournament are told of it, in
//! `support/read_models/of_pages.rs`: what a tournament is to be, and the tournament as every page
//! shows it.

use crate::held_tournaments::{HeldTournaments, Lookup, quoted};
use cucumber::{given, then, when};

/// Says the tournament `name` is to be subtitled `subtitle`.
///
/// # Panics
///
/// Where nothing says what a tournament called `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is subtitled {string}")]
fn is_subtitled(world: &mut HeldTournaments, name: String, subtitle: String) {
    world.the_to_be_of(&name).subtitle = Some(subtitle);
}

/// Says the tournament `name` is to be played by teams.
///
/// # Panics
///
/// Where nothing says what a tournament called `name` is to be.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "{string} is to be played by teams")]
fn to_be_played_by_teams(world: &mut HeldTournaments, name: String) {
    "Teams".clone_into(&mut world.the_to_be_of(&name).format);
}

/// Updates the tournament `name` to draw a test level on matches.
///
/// # Panics
///
/// As `HeldTournaments::updated` does: where nothing says what `name` is to be, or the update
/// cannot be appended.
#[given(expr = "the level tests of {string} are drawn")]
async fn level_tests_drawn(world: &mut HeldTournaments, name: String) {
    let at = HeldTournaments::moment().to_iso_string();
    world
        .updated(&name, &at, |to_be| to_be.level_tests_drawn = true)
        .await;
}

// As the read models are before they are made again after an upgrade, which no event of the
// scenario's can make.
/// Empties the format kept of the tournament `name`, writing to the table directly.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the scenario's database cannot be made or
/// reached, or does not take the change.
#[given(expr = "the format of {string} is not kept")]
async fn format_not_kept(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    sqlx::query("update tournaments set format = null where tournament_id = $1")
        .bind(id)
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

/// Reads back the page of the tournament `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created, the scenario's database cannot be made or
/// reached, or the reading fails.
#[when(expr = "the page of {string} is read back")]
async fn the_page_read_back(world: &mut HeldTournaments, name: String) {
    let id = world.the_id_of(&name);
    world.page_read_back(&id).await;
}

/// Reads back the page of a tournament there is not.
///
/// # Panics
///
/// Where the scenario's database cannot be made or reached, or the reading fails.
#[when(expr = "the page of a tournament there is not is read back")]
async fn no_page_read_back(world: &mut HeldTournaments) {
    world
        .page_read_back("tournament/00000000-0000-4000-8000-000000000000")
        .await;
}

/// Checks no page was read.
///
/// # Panics
///
/// Where no page was asked for, or a page was read.
#[then(expr = "no page is read")]
fn no_page_is_read(world: &mut HeldTournaments) {
    assert_eq!(world.of_pages.page, Lookup::NothingFound);
}

/// Checks the page read back is called `name`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it is called anything else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page is called {string}")]
fn page_called(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_page().name, name);
}

/// Checks the page read back has the subtitle `subtitle`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it has another subtitle, or none.
#[then(expr = "the tournament's page has the subtitle {string}")]
fn page_has_the_subtitle(world: &mut HeldTournaments, subtitle: String) {
    assert_eq!(world.the_page().subtitle, Some(subtitle));
}

/// Checks the page read back has no subtitle.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it has one.
#[then(expr = "the tournament's page has no subtitle")]
fn page_has_no_subtitle(world: &mut HeldTournaments) {
    assert_eq!(world.the_page().subtitle, None);
}

/// Checks the page read back is played in the country `country`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page is played in the country {string}")]
fn page_played_in_the_country(world: &mut HeldTournaments, country: String) {
    assert_eq!(world.the_page().country, country);
}

/// Checks the page read back starts on `day`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it starts on another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page starts on {string}")]
fn page_starts_on(world: &mut HeldTournaments, day: String) {
    assert_eq!(world.the_page().starts, day);
}

/// Checks the page read back finishes on `day`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it finishes on another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page finishes on {string}")]
fn page_finishes_on(world: &mut HeldTournaments, day: String) {
    assert_eq!(world.the_page().finishes, day);
}

/// Checks the competitions of the page read back are those `said` names, in that order.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where its competitions are any others, or in
/// another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competitions of the page are (.+)$")]
fn the_competitions_of_the_page_are(world: &mut HeldTournaments, said: String) {
    let read: Vec<&str> = world
        .the_page()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert_eq!(read, quoted(&said));
}

/// Checks the first competition of the page read back is the test of `first` and `second`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, where the page has no competition or its first is
/// not a test, or where the test is between any other teams.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first competition of the page is the test of {string} and {string}")]
fn first_competition_is_the_test_of(world: &mut HeldTournaments, first: String, second: String) {
    let teams = world
        .the_page()
        .competitions
        .first()
        .expect("The page has no competition.")
        .teams
        .as_ref()
        .expect("The first competition of the page is not a test.");
    assert_eq!(
        (teams.first.as_str(), teams.second.as_str()),
        (first.as_str(), second.as_str())
    );
}

/// Checks the page read back is played in the format `format`.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it is played in another format, or none.
#[then(expr = "the tournament's page is played in the format {string}")]
fn page_played_in_the_format(world: &mut HeldTournaments, format: String) {
    assert_eq!(world.the_page().format, Some(format));
}

/// Checks the page read back has no format.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it has one.
#[then(expr = "the tournament's page has no format")]
fn page_has_no_format(world: &mut HeldTournaments) {
    assert_eq!(world.the_page().format, None);
}

/// Checks the page read back draws a test level on matches.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it does not.
#[then(expr = "the tournament's page draws a test level on matches")]
fn page_draws_a_level_test(world: &mut HeldTournaments) {
    assert!(world.the_page().level_tests_drawn);
}

/// Checks the page read back does not draw a test level on matches.
///
/// # Panics
///
/// Where no page was asked for, or none was read, or where it does.
#[then(expr = "the tournament's page does not draw a test level on matches")]
fn page_does_not_draw_a_level_test(world: &mut HeldTournaments) {
    assert!(!world.the_page().level_tests_drawn);
}
