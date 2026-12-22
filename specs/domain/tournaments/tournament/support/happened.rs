//! The steps of the tournament's features about the tournament itself: what happened to it after
//! everything its stream holds already.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use cucumber::{given, when};

use super::{Said, Tournaments, code_of};

/// Says the stream's tournament was archived.
///
/// # Panics
///
/// Where archiving it is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::archive` says never happens in practice.
#[given("it was archived")]
fn it_was_archived(world: &mut Tournaments) {
    world.happened(|tournament, by, at| tournament.archive(by, at).map_err(code_of));
}

/// Says the stream's tournament was restored.
///
/// # Panics
///
/// Where restoring it is refused, or as `happened` does; or the domain panics on it, which
/// `Tournament::restore` says never happens in practice.
#[given("it was restored")]
fn it_was_restored(world: &mut Tournaments) {
    world.happened(|tournament, by, at| tournament.restore(by, at).map_err(code_of));
}

/// Says the account `written` was made a manager of the stream's tournament.
///
/// # Panics
///
/// Where `written` is not an account id, or making it a manager is refused, or as `happened` does;
/// or the domain panics on it, which `Tournament::add_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was made a manager of it")]
fn the_account_was_made_a_manager_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| tournament.add_manager(&account, by, at).map_err(code_of));
}

/// Says the account `written` was taken off the stream's tournament's managers.
///
/// # Panics
///
/// Where `written` is not an account id, or taking it off is refused, or as `happened` does; or the
/// domain panics on it, which `Tournament::remove_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was taken off its managers")]
fn the_account_was_taken_off_its_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| {
        tournament.remove_manager(&account, by, at).map_err(code_of)
    });
}

/// Says the account `written` was made a scorer of the stream's tournament.
///
/// # Panics
///
/// Where `written` is not an account id, or making it a scorer is refused, or as `happened` does;
/// or the domain panics on it, which `Tournament::add_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was made a scorer of it")]
fn the_account_was_made_a_scorer_of_it(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.happened(|tournament, by, at| tournament.add_scorer(&account, by, at).map_err(code_of));
}

/// Says the account `written` was taken off the stream's tournament's scorers.
///
/// # Panics
///
/// Where `written` is not an account id, or taking it off is refused, or as `happened` does; or the
/// domain panics on it, which `Tournament::remove_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string} was taken off its scorers")]
fn the_account_was_taken_off_its_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world
        .happened(|tournament, by, at| tournament.remove_scorer(&account, by, at).map_err(code_of));
}

/// Updated, with only what the step says changed, as it would be updated by asking.
///
/// # Panics
///
/// Where the stream does not make a tournament, as `stream` says or by being refused; where what
/// the update says cannot be made, as `update_of` says; where the update is refused, or as
/// `happened` says otherwise; or the domain panics on it, which `Tournament::update` says never
/// happens in practice.
pub(super) fn updated_with(world: &mut Tournaments, changed: &Said) {
    let taken = world.taken.clone();
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let made = world.update_of(&tournament, changed).expect("details");
    world.happened(|tournament, by, at| {
        tournament
            .update(
                &made.details(),
                &|address| taken.contains(&address.to_string()),
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Says the stream's tournament was updated to be called `name`.
///
/// # Panics
///
/// Where the update is refused, or as `updated_with` does.
#[given(expr = "it was updated with the name {string}")]
fn it_was_updated_with_the_name(world: &mut Tournaments, name: String) {
    updated_with(
        world,
        &Said {
            name: Some(name),
            ..Said::default()
        },
    );
}

/// Says the stream's tournament was updated to be played in the sport `sport`.
///
/// # Panics
///
/// Where the sport is refused, or as `updated_with` does.
#[given(expr = "it was updated with the sport {string}")]
fn it_was_updated_with_the_sport(world: &mut Tournaments, sport: String) {
    updated_with(
        world,
        &Said {
            sport: Some(sport),
            ..Said::default()
        },
    );
}

/// What was kept, written over after the fact, so that a stream is one the site would have
/// refused to keep. Said of the last thing kept, which is what the scenario has just made.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or nothing has been kept in it, or the last thing
/// kept has no `thing` that the step can write over.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the last thing kept has the {word} {string}")]
fn the_last_thing_kept_has(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    match (last, thing.as_str()) {
        (Event::TournamentCreated(event), "website") => event.website = kept,
        (Event::TournamentCreated(event), "creator") => event.created_by = kept,
        (Event::TournamentCreated(event), "name") => event.name = kept,
        (Event::TournamentUpdated(event), "name") => event.name = kept,
        (Event::TournamentCreated(event), "starts") => event.starts = kept,
        (Event::TournamentUpdated(event), "starts") => event.starts = kept,
        (Event::TournamentCreated(event), "finishes") => event.finishes = kept,
        (Event::TournamentUpdated(event), "finishes") => event.finishes = kept,
        (Event::TournamentCreated(event), "format") => event.format = kept,
        (Event::TournamentUpdated(event), "format") => event.format = kept,
        (Event::TournamentCreated(event), "sport") => event.sport = kept,
        (Event::TournamentUpdated(event), "sport") => event.sport = kept,
        (Event::TournamentCreated(event), "country") => event.country = kept,
        (Event::TournamentUpdated(event), "country") => event.country = kept,
        (Event::TournamentCreated(event), "region") => event.region = Some(kept),
        (Event::TournamentUpdated(event), "region") => event.region = Some(kept),
        (Event::TournamentCreated(event), "address") => event.address = kept,
        (Event::TournamentUpdated(event), "address") => event.address = kept,
        (Event::TournamentCreated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TournamentArchived(event), "moment") => event.occurred_at = kept,
        (Event::TournamentRestored(event), "moment") => event.occurred_at = kept,
        (Event::ManagerAdded(event), "moment") => event.occurred_at = kept,
        (Event::ManagerRemoved(event), "moment") => event.occurred_at = kept,
        (Event::ScorerAdded(event), "moment") => event.occurred_at = kept,
        (Event::ScorerRemoved(event), "moment") => event.occurred_at = kept,
        (Event::ManagerAdded(event), "account") => event.account = kept,
        (Event::ScorerAdded(event), "account") => event.account = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// A tournament kept before whether it draws a level test was kept at all.
///
/// # Panics
///
/// Where there is no stream, as `stream` says, or it does not begin with a tournament being
/// created.
#[given("the creation was kept without whether a level test is drawn")]
fn the_creation_was_kept_without_whether_a_level_test_is_drawn(world: &mut Tournaments) {
    let mut stream = world.stream();
    match stream.first_mut() {
        Some(Event::TournamentCreated(event)) => event.level_tests_drawn = None,
        other => panic!("not a tournament being created: {other:?}"),
    }
    world.kept = Some(stream);
}

/// Rebuilds the tournament from the stream, keeping why where that is refused.
///
/// # Panics
///
/// As `rebuilt` does.
#[given("the tournament is rebuilt from the stream")]
#[when("the tournament is rebuilt from the stream")]
fn the_tournament_is_rebuilt_from_the_stream(world: &mut Tournaments) {
    let made = world.rebuilt();
    world.keep(made);
}
