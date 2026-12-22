//! The steps of the tournament's features about the tournament itself: what it recorded, and what it
//! is.

use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::value_objects::region::Region;
use croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle;
use cucumber::then;

use super::Tournaments;

/// Checks that the tournament has recorded `count` events.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has recorded another number.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().recorded().len(), count);
}

/// Checks that the first thing the tournament recorded is as `is` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
pub(super) fn first_recorded_is(world: &Tournaments, is: impl FnOnce(&Event) -> bool) {
    let recorded = world.tournament().recorded();
    assert!(recorded.first().is_some_and(is), "{recorded:?}");
}

/// Checks that the first thing the tournament recorded is its creation.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its creation")]
fn the_first_thing_it_recorded_is_its_creation(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentCreated(_)));
}

/// Checks that the first thing the tournament recorded is its update.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its update")]
fn the_first_thing_it_recorded_is_its_update(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentUpdated(_)));
}

/// Checks that the first thing the tournament recorded is its archiving.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its archiving")]
fn the_first_thing_it_recorded_is_its_archiving(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentArchived(_)));
}

/// Checks that the first thing the tournament recorded is its restoring.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is its restoring")]
fn the_first_thing_it_recorded_is_its_restoring(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::TournamentRestored(_)));
}

/// Checks that the first thing the tournament recorded is an account being made a manager.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a manager being made")]
fn the_first_thing_it_recorded_is_a_manager_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerAdded(_)));
}

/// Checks that the first thing the tournament recorded is an account being taken off its managers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a manager being taken off")]
fn the_first_thing_it_recorded_is_a_manager_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ManagerRemoved(_)));
}

/// Checks that the first thing the tournament recorded is an account being made a scorer.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a scorer being made")]
fn the_first_thing_it_recorded_is_a_scorer_being_made(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerAdded(_)));
}

/// Checks that the first thing the tournament recorded is an account being taken off its scorers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a scorer being taken off")]
fn the_first_thing_it_recorded_is_a_scorer_being_taken_off(world: &mut Tournaments) {
    first_recorded_is(world, |event| matches!(event, Event::ScorerRemoved(_)));
}

/// Checks that everything the tournament recorded was caused by the account `account`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something caused by another
/// account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Tournaments, account: String) {
    let recorded = world.tournament().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    assert!(
        recorded
            .iter()
            .all(|event| event.created_by() == Some(account.as_str())),
        "{recorded:?}"
    );
}

/// Checks that nothing the tournament recorded holds `words`, either as JSON, which is how an event
/// is kept, or as a log shows it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something it recorded contains
/// `words`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded does not contain {string}")]
fn what_it_recorded_does_not_contain(world: &mut Tournaments, words: String) {
    let recorded = world.tournament().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        for written in [event.data().to_string(), format!("{event:?}")] {
            assert!(!written.contains(&words), "it recorded {written}");
        }
    }
}

/// Checks that the tournament is known by the id `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is known by another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is known by {string}")]
fn it_is_known_by(world: &mut Tournaments, id: String) {
    assert_eq!(world.tournament().id().value(), id);
}

/// Checks that the tournament is on the website `host`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is on another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is on the website {string}")]
fn the_tournament_is_on_the_website(world: &mut Tournaments, host: String) {
    assert_eq!(world.tournament().website().host(), host);
}

/// Checks that the tournament is called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is called otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is called {string}")]
fn the_tournament_is_called(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().name().as_str(), name);
}

/// Checks that the tournament starts at `moment`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it starts at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament starts at {string}")]
fn the_tournament_starts_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().starts().to_iso_string(), moment);
}

/// Checks that the tournament finishes at `moment`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it finishes at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament finishes at {string}")]
fn the_tournament_finishes_at(world: &mut Tournaments, moment: String) {
    assert_eq!(world.tournament().finishes().to_iso_string(), moment);
}

/// Checks that the tournament is played in the format `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the format {string}")]
fn the_tournament_is_played_in_the_format(world: &mut Tournaments, name: String) {
    assert_eq!(world.tournament().format().name(), name);
}

/// Checks that the tournament is played in the sport `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the sport {string}")]
fn the_tournament_is_played_in_the_sport(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().sport().code(), code);
}

/// Checks that the tournament is played in the country `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the country {string}")]
fn the_tournament_is_played_in_the_country(world: &mut Tournaments, code: String) {
    assert_eq!(world.tournament().country().code(), code);
}

/// Checks that the tournament is played in the region `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in another, or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is played in the region {string}")]
fn the_tournament_is_played_in_the_region(world: &mut Tournaments, code: String) {
    assert_eq!(
        world.tournament().region().map(Region::code),
        Some(code.as_str())
    );
}

/// Checks that the tournament is played in no region.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is played in one.
#[then("the tournament is played in no region")]
fn the_tournament_is_played_in_no_region(world: &mut Tournaments) {
    assert!(world.tournament().region().is_none());
}

/// Checks that the tournament's subtitle is `subtitle`.
///
/// # Panics
///
/// Where the scenario has no tournament, or its subtitle is another, or it has none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's subtitle is {string}")]
fn the_tournaments_subtitle_is(world: &mut Tournaments, subtitle: String) {
    assert_eq!(
        world
            .tournament()
            .subtitle()
            .map(TournamentSubtitle::markdown),
        Some(subtitle.as_str())
    );
}

/// Checks that the tournament has no subtitle.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[then("the tournament has no subtitle")]
fn the_tournament_has_no_subtitle(world: &mut Tournaments) {
    assert!(world.tournament().subtitle().is_none());
}

/// Checks that the tournament draws a level test.
///
/// # Panics
///
/// Where the scenario has no tournament, or it decides one on net games and hoops.
#[then("the tournament draws a level test")]
fn the_tournament_draws_a_level_test(world: &mut Tournaments) {
    assert!(world.tournament().level_tests_drawn());
}

/// Checks that the tournament decides a level test on net games and hoops.
///
/// # Panics
///
/// Where the scenario has no tournament, or it draws one.
#[then("the tournament decides a level test on net games and hoops")]
fn the_tournament_decides_a_level_test_on_net_games_and_hoops(world: &mut Tournaments) {
    assert!(!world.tournament().level_tests_drawn());
}

/// Checks that the tournament is, or is not, a national event.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament is (not )?a national event$")]
fn the_tournament_is_a_national_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().national(), not.is_empty());
}

/// Checks that the tournament is, or is not, an international event.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not what the step says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the tournament is (not )?an international event$")]
fn the_tournament_is_an_international_event(world: &mut Tournaments, not: String) {
    assert_eq!(world.tournament().international(), not.is_empty());
}

/// Checks that the tournament is archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is not.
#[then("the tournament is archived")]
fn the_tournament_is_archived(world: &mut Tournaments) {
    assert!(world.tournament().archived());
}

/// Checks that the tournament is not archived.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is.
#[then("the tournament is not archived")]
fn the_tournament_is_not_archived(world: &mut Tournaments) {
    assert!(!world.tournament().archived());
}

/// Checks that the tournament is found at `address`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it is found at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament is found at {string}")]
fn the_tournament_is_found_at(world: &mut Tournaments, address: String) {
    assert_eq!(world.tournament().address().to_string(), address);
}

/// Checks that the tournament has been found at `address`, now or before.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has never been found there.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has been found at {string}")]
fn the_tournament_has_been_found_at(world: &mut Tournaments, address: String) {
    let addresses: Vec<String> = world
        .tournament()
        .addresses()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        addresses.contains(&address),
        "it has been found at {addresses:?}"
    );
}

/// Checks that the tournament has been found at `count` addresses.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has been found at another number.
#[then(regex = r"^the tournament has been found at (\d+) addresse?s?$")]
fn the_tournament_has_been_found_at_addresses(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().addresses().len(), count);
}

/// Checks that whoever asks may write to the tournament's managers.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named, the scenario has no tournament, or
/// whoever asks may not.
#[then(expr = "it may write to the tournament's managers")]
fn it_may_write_to_the_managers(world: &mut Tournaments) {
    let by = world.by();
    assert!(world.tournament().may_write_to_managers(&by));
}

/// Checks that whoever asks may not write to the tournament's managers.
///
/// # Panics
///
/// Where nobody is said to ask and no account has been named, the scenario has no tournament, or
/// whoever asks may.
#[then(expr = "it may not write to the tournament's managers")]
fn it_may_not_write_to_the_managers(world: &mut Tournaments) {
    let by = world.by();
    assert!(!world.tournament().may_write_to_managers(&by));
}

/// Checks that the account `written` manages the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account does not
/// manage it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} manages the tournament")]
fn the_account_manages_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .manages(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` does not manage the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account manages
/// it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} does not manage the tournament")]
fn the_account_does_not_manage_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .manages(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` scores the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account does not
/// score it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} scores the tournament")]
fn the_account_scores_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        world
            .tournament()
            .scores(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the account `written` does not score the tournament.
///
/// # Panics
///
/// Where the scenario has no tournament, or `written` is not an account id, or the account scores
/// it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} does not score the tournament")]
fn the_account_does_not_score_the_tournament(world: &mut Tournaments, written: String) {
    assert!(
        !world
            .tournament()
            .scores(&AccountId::from_str(&written).expect("an account"))
    );
}

/// Checks that the tournament has `count` managers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has another number.
#[then(regex = r"^the tournament has (\d+) managers?$")]
fn the_tournament_has_managers(world: &mut Tournaments, count: usize) {
    assert_eq!(world.tournament().managers().len(), count);
}

/// Checks that the tournament has no scorers.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then("the tournament has no scorers")]
fn the_tournament_has_no_scorers(world: &mut Tournaments) {
    assert!(world.tournament().scorers().is_empty());
}

// A refusal is of a name or a slug when one is made that could not be a tournament's, and of
// the tournament when it will not do what it is asked: the scenario says which in its words,
// and either way it is a code.
/// Checks that what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Tournaments, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

/// Checks that nothing asked was refused.
///
/// # Panics
///
/// Where something was.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Tournaments) {
    assert_eq!(world.refusal, None);
}
