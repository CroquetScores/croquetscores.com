//! The steps of the tournament's features about the tournament itself: the stream, who asks and when,
//! and the stream a scenario begins with.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{Event, Maybe, TournamentArchived};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::tournament_address::TournamentAddress;
use cucumber::given;

use super::{Said, Tournaments};

/// Names the account `written`, which creates the tournament and so manages it.
///
/// # Panics
///
/// Where `written` is not an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Tournaments, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

/// Names the moment everything is asked or happens at.
///
/// # Panics
///
/// Where `count` is not a moment a date can hold.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Tournaments, count: i64) {
    world.moment = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

/// Names the id the tournament is to have.
///
/// # Panics
///
/// Where `written` is not a tournament id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tournament id {string}")]
fn the_tournament_id(world: &mut Tournaments, written: String) {
    world.id = Some(TournamentId::from_str(&written).expect("a tournament id"));
}

/// Has the account `written` ask, rather than the account the scenario named.
///
/// # Panics
///
/// Where `written` is not an account id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is asked for by {string}")]
fn it_is_asked_for_by(world: &mut Tournaments, written: String) {
    world.asker = Some(Asker::Account(
        AccountId::from_str(&written).expect("an account"),
    ));
}

/// Has whoever asks ask as an administrator of the site.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named.
#[given("that account administers the site")]
fn that_account_administers_the_site(world: &mut Tournaments) {
    let account = world.by().account().clone();
    world.asker = Some(Asker::Administrator(account));
}

#[given(expr = "the address {string} is taken")]
fn the_address_is_taken(world: &mut Tournaments, address: String) {
    world.taken.insert(address);
}

/// Takes every address from `first` to `last`.
///
/// # Panics
///
/// Where either address is shorter than two characters or does not end in two digits, or the two
/// differ before those digits.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "every address from {string} to {string} is taken")]
fn every_address_from_is_taken(world: &mut Tournaments, first: String, last: String) {
    // The addresses are one and the same but for the two digits that end them.
    let (stem, from) = first.split_at(first.len() - 2);
    let (last_stem, to) = last.split_at(last.len() - 2);
    assert_eq!(stem, last_stem);
    let (from, to): (u32, u32) = (from.parse().expect("digits"), to.parse().expect("digits"));
    world
        .taken
        .extend((from..=to).map(|number| format!("{stem}{number:02}")));
}

#[given(expr = "a stream where a tournament was created as {string}")]
fn a_stream_where_a_tournament_was_created_as(world: &mut Tournaments, name: String) {
    world.created_as(Said {
        name: Some(name),
        ..Said::default()
    });
}

/// Created in the year and the sport an address says, and named so that its name makes its slug:
/// the Spring Open is found at "spring-open".
///
/// # Panics
///
/// Where `written` is not a tournament address; where the tournament cannot be created, as
/// `creation` says; or where, once created, it is not found at `written`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a stream where a tournament was created at {string}")]
fn a_stream_where_a_tournament_was_created_at(world: &mut Tournaments, written: String) {
    let address = TournamentAddress::from_str(&written).expect("an address");
    let year = i64::from(address.year());
    let moment = |day: &str| {
        ReadOnlyDate::from_str(&format!("{year}-{day}T00:00:00.000Z"))
            .expect("a moment")
            .to_millis()
    };
    world.created_as(Said {
        sport: Some(address.sport().code().to_owned()),
        starts: Some(moment("10-03")),
        finishes: Some(moment("10-05")),
        ..Said::default()
    });
    assert_eq!(
        world.rebuilt().expect("a tournament").address().to_string(),
        written,
        "a tournament created as the Spring Open is not found there"
    );
}

#[given(expr = "a stream where a tournament was created on the website {string}")]
fn a_stream_where_a_tournament_was_created_on(world: &mut Tournaments, website: String) {
    world.created_as(Said {
        website: Some(website),
        ..Said::default()
    });
}

#[given(
    expr = "a stream where a tournament was created starting at {int} milliseconds after the start of 1970"
)]
fn a_stream_where_a_tournament_was_created_starting(world: &mut Tournaments, count: i64) {
    world.created_as(Said {
        starts: Some(count),
        ..Said::default()
    });
}

#[given(
    expr = "a stream where a tournament was created finishing at {int} milliseconds after the start of 1970"
)]
fn a_stream_where_a_tournament_was_created_finishing(world: &mut Tournaments, count: i64) {
    world.created_as(Said {
        finishes: Some(count),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the format {string}")]
fn a_stream_where_a_tournament_was_created_in_the_format(world: &mut Tournaments, format: String) {
    world.created_as(Said {
        format: Some(format),
        ..Said::default()
    });
}

#[given(
    regex = r#"^a stream where a tournament was created in the format "([^"]*)" and the sport "([^"]*)"$"#
)]
fn a_stream_where_a_tournament_was_created_in_the_format_and_the_sport(
    world: &mut Tournaments,
    format: String,
    sport: String,
) {
    world.created_as(Said {
        format: Some(format),
        sport: Some(sport),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the country {string}")]
fn a_stream_where_a_tournament_was_created_in_the_country(
    world: &mut Tournaments,
    country: String,
) {
    world.created_as(Said {
        country: Some(country),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was created in the sport {string}")]
fn a_stream_where_a_tournament_was_created_in_the_sport(world: &mut Tournaments, sport: String) {
    world.created_as(Said {
        sport: Some(sport),
        ..Said::default()
    });
}

/// Said of the tournament the stream begins with, after the step that begins it.
///
/// # Panics
///
/// Where no stream has been begun.
fn created_also(world: &mut Tournaments, also: impl FnOnce(&mut Said)) {
    also(world.created.as_mut().expect("no stream has been begun"));
}

/// Says the stream's tournament was created in the region `region`.
///
/// # Panics
///
/// Where no stream has been begun.
#[given(expr = "it was created in the region {string}")]
fn it_was_created_in_the_region(world: &mut Tournaments, region: String) {
    created_also(world, |said| said.region = Maybe::Value(region));
}

/// Says the stream's tournament was created in no region.
///
/// # Panics
///
/// Where no stream has been begun.
#[given("it was created in no region")]
fn it_was_created_in_no_region(world: &mut Tournaments) {
    created_also(world, |said| said.region = Maybe::Null);
}

/// Says the stream's tournament was created drawing a level test.
///
/// # Panics
///
/// Where no stream has been begun.
#[given("it was created drawing a level test")]
fn it_was_created_drawing_a_level_test(world: &mut Tournaments) {
    created_also(world, |said| said.level_tests_drawn = Some(true));
}

#[given("a stream where a tournament was created with no subtitle")]
fn a_stream_where_a_tournament_was_created_with_no_subtitle(world: &mut Tournaments) {
    world.created_as(Said {
        subtitle: Maybe::Null,
        ..Said::default()
    });
}

#[given("a stream where a tournament was created as a national event")]
fn a_stream_where_a_tournament_was_created_as_a_national_event(world: &mut Tournaments) {
    world.created_as(Said {
        national: Some(true),
        ..Said::default()
    });
}

#[given(expr = "a stream where a tournament was brought over at the slug {string}")]
fn a_stream_where_a_tournament_was_brought_over(world: &mut Tournaments, slug: String) {
    world.brought_over_at = Some(slug);
    let said = world.said_of_bringing_over();
    world.created_as(said);
}

/// A stream that does not begin by creating the tournament, so is not a tournament's.
///
/// # Panics
///
/// Where no account or no moment has been named.
#[given("a stream that begins with a tournament being archived")]
fn a_stream_that_begins_with_a_tournament_being_archived(world: &mut Tournaments) {
    world.kept = Some(vec![Event::TournamentArchived(TournamentArchived {
        created_by: world.creator().to_string(),
        occurred_at: world.at().to_iso_string(),
    })]);
}

#[given("a stream with nothing kept in it")]
fn a_stream_with_nothing_kept_in_it(world: &mut Tournaments) {
    world.kept = Some(Vec::new());
}
