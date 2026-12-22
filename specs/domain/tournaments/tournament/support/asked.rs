//! The steps of the tournament's features about the tournament itself: what it is asked.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::when;

use super::{Tournaments, code_of, made_of};

/// Creates the tournament as the scenario says, keeping why where that is refused.
///
/// # Panics
///
/// Where no account or no moment has been named; where the scenario says a country there is not, or
/// one with no regions and nothing of the region, or a start or finish that is not a moment a date
/// can hold, as `made_of` says; or the domain panics on it, which `Tournament::create` says never
/// happens in practice.
#[when("a tournament is created")]
fn a_tournament_is_created(world: &mut Tournaments) {
    let made = made_of(&world.creating);
    let (id, by, at) = (
        world.id_or_new(),
        Asker::Account(world.creator()),
        world.at(),
    );
    let made = made.and_then(|made| {
        let taken = world.taken();
        Tournament::create(id, made.website, &made.details(), &taken, &by, at).map_err(code_of)
    });
    world.keep(made);
}

/// Brings the tournament over at the slug `slug` as the scenario says, keeping why where that is
/// refused.
///
/// # Panics
///
/// Where no account or no moment has been named; where the scenario says a country there is not, or
/// one with no regions and nothing of the region, or a start or finish that is not a moment a date
/// can hold, as `made_of` says; or the domain panics on it, which `Tournament::bring_over` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a tournament is brought over at the slug {string}")]
fn a_tournament_is_brought_over_at_the_slug(world: &mut Tournaments, slug: String) {
    let made = made_of(&world.said_of_bringing_over());
    let (id, by, at) = (
        world.id_or_new(),
        Asker::Account(world.creator()),
        world.at(),
    );
    let made = made.and_then(|made| {
        let slug = Slug::from_str(&slug).map_err(code_of)?;
        Tournament::bring_over(id, made.website, &made.details(), &slug, &by, at).map_err(code_of)
    });
    world.keep(made);
}

/// Asks the tournament to be updated as the update says.
///
/// # Panics
///
/// Where the update says a start or finish that is not a moment a date can hold, or the scenario
/// has no tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics
/// on it, which `Tournament::update` says never happens in practice.
#[when("the tournament is updated")]
fn the_tournament_is_updated(world: &mut Tournaments) {
    let changed = world.updating.clone();
    let taken = world.taken.clone();
    let made = world.update_of(world.tournament(), &changed);
    world.ask(|tournament, by, at| {
        let made = made?;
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

/// Asks the tournament to be archived.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::archive` says never happens in practice.
#[when("somebody archives the tournament")]
fn somebody_archives_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, by, at| tournament.archive(by, at).map_err(code_of));
}

/// Asks the tournament to be restored.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::restore` says never happens in practice.
#[when("the tournament is restored")]
fn the_tournament_is_restored(world: &mut Tournaments) {
    world.ask(|tournament, by, at| tournament.restore(by, at).map_err(code_of));
}

/// Asks the tournament to make the account `written` a manager.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::add_manager`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is made a manager")]
fn the_account_is_made_a_manager(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.add_manager(&account, by, at).map_err(code_of));
}

/// Asks the tournament to take the account `written` off its managers.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::remove_manager` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is taken off the managers")]
fn the_account_is_taken_off_the_managers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.remove_manager(&account, by, at).map_err(code_of));
}

/// Asks the tournament to make the account `written` a scorer.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::add_scorer`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is made a scorer")]
fn the_account_is_made_a_scorer(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.add_scorer(&account, by, at).map_err(code_of));
}

/// Asks the tournament to take the account `written` off its scorers.
///
/// # Panics
///
/// Where `written` is not an account id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::remove_scorer` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the account {string} is taken off the scorers")]
fn the_account_is_taken_off_the_scorers(world: &mut Tournaments, written: String) {
    let account = AccountId::from_str(&written).expect("an account");
    world.ask(|tournament, by, at| tournament.remove_scorer(&account, by, at).map_err(code_of));
}

/// Asks the tournament whether its manager notes may be written by whoever asks.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says.
#[when("the tournament's manager notes are written")]
fn the_tournaments_manager_notes_are_written(world: &mut Tournaments) {
    world.ask(|tournament, by, _| tournament.allow_writing_manager_notes(by).map_err(code_of));
}

/// Asks the tournament whether commentary may be written on it.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says.
#[when("commentary is written on the tournament")]
fn commentary_is_written_on_the_tournament(world: &mut Tournaments) {
    world.ask(|tournament, _, _| tournament.allow_writing_commentary().map_err(code_of));
}
