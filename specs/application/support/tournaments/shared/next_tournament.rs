//! The steps the application's features about tournaments share, in `support/tournaments.rs`: what
//! the next tournament is to be.

use crate::accounts::Accounts;
use cucumber::given;

#[given(expr = "the tournament name {string}")]
fn the_tournament_name(world: &mut Accounts, name: String) {
    world.tournaments.creating.name = Some(name);
}

#[given(expr = "the tournament is to start at {string}")]
fn to_start_at(world: &mut Accounts, starts: String) {
    world.tournaments.creating.starts = Some(starts);
}

#[given(expr = "the tournament is to finish at {string}")]
fn to_finish_at(world: &mut Accounts, finishes: String) {
    world.tournaments.creating.finishes = Some(finishes);
}

#[given(expr = "the tournament is to be played as {string}")]
fn to_be_played_as(world: &mut Accounts, format: String) {
    world.tournaments.creating.format = Some(format);
}

#[given(expr = "the tournament is to draw level tests")]
fn to_draw_level_tests(world: &mut Accounts) {
    world.tournaments.creating.level_tests_drawn = Some(true);
}

#[given(expr = "the tournament is to be played in the country {string}")]
fn to_be_played_in_the_country(world: &mut Accounts, country: String) {
    world.tournaments.creating.country = Some(country);
}

#[given(expr = "the tournament is to be played in the region {string}")]
fn to_be_played_in_the_region(world: &mut Accounts, region: String) {
    world.tournaments.creating.region = Some(region);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.creating.sport = Some(sport);
}

// Never both, as the form never lets a reader tick both.
#[given(expr = "the tournament is to be national")]
fn to_be_national(world: &mut Accounts) {
    world.tournaments.creating.national = Some(true);
    world.tournaments.creating.international = Some(false);
}

#[given(expr = "the tournament is to be international")]
fn to_be_international(world: &mut Accounts) {
    world.tournaments.creating.national = Some(false);
    world.tournaments.creating.international = Some(true);
}

#[given(expr = "the request came to {string}")]
fn the_request_came_to(world: &mut Accounts, website: String) {
    world.tournaments.website = Some(website);
}

#[given(expr = "the address typed is {string}")]
fn the_address_typed(world: &mut Accounts, address: String) {
    world.tournaments.address_typed = Some(address);
}

/// Names the account registered at `address`, to take off a tournament's managers or scorers.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account named is the one for {string}")]
fn the_account_named(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.tournaments.account_named = Some(account.value().to_owned());
}

#[given(expr = "the account named is written as {string}")]
fn the_account_named_written_as(world: &mut Accounts, written: String) {
    world.tournaments.account_named = Some(written);
}

// A value as typed, where the scenario says something none of the other steps could make.
#[given(expr = "the request says the {word} is {string}")]
fn the_request_says(world: &mut Accounts, field: String, value: String) {
    world.tournaments.says.insert(field, value);
}

#[given(expr = "the request says the subtitle is {int} characters long")]
fn the_subtitle_is_long(world: &mut Accounts, length: usize) {
    world
        .tournaments
        .says
        .insert("subtitle".to_owned(), "n".repeat(length));
}
