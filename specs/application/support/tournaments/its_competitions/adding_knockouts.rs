//! The steps of adding a knockout to a tournament, over the world of the application's features
//! about accounts and tournaments: addings sent through the mediator the application's tournaments
//! are stood up in, of the knockout the scenario names, to the tournament it looks at, with a draw
//! of 4 places and each round the best of 1 unless it said otherwise, and the losers knockouts it
//! said. What came of them is read by the steps every feature about adding a competition shares, in
//! `support/competitions/adding_competitions.rs`. Included by the steps of adding a knockout.
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::{
    AddKnockout, KnockoutRequest, LosersKnockoutRequest,
};
use cucumber::{given, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
    // Taken, not read, so that what a scenario says of the next knockout is not said of every one
    // after it. Where it says no round's best-of, the draw has the rounds its places need, each
    // the best of 1; where it says any, it has as many rounds as the last it said, each the best
    // of 1 but for those it said, so that a draw with the wrong number of rounds can be said.
    /// The knockout the scenario said is to be added next, called `name`.
    fn knockout_to_add(&mut self, name: &str) -> KnockoutRequest {
        let said = std::mem::take(&mut self.tournaments.competition_said);
        let places = said.places.unwrap_or(4.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the rounds a draw's places need are at least 1 and few, so they fit"
        )]
        let count = said
            .round_best_of
            .keys()
            .max()
            .map_or_else(|| places.log2().ceil().max(1.0) as usize, |last| last + 1);
        let rounds = (0..count)
            .map(|index| said.round_best_of.get(&index).copied().unwrap_or(1.0))
            .collect();
        KnockoutRequest {
            name: name.to_owned(),
            places,
            rounds,
            rules: said.rules,
            losers: said
                .losers
                .into_iter()
                .map(|(name, round)| LosersKnockoutRequest { name, round })
                .collect(),
        }
    }

    /// Adds the knockout `name` as the account written as `account`, to the tournament asked about.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament and has written none, the application's
    /// tournaments are not stood up, reading the tournament's events fails, or the mediator panics
    /// in sending the adding, as `Mediator::send` says.
    async fn add_the_knockout(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let knockout = self.knockout_to_add(name);
        let command = AddKnockout::new(account, &tournament, knockout, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.competition_added = self.answered_or_refused(outcome);
        // The knockout added is the one the scenario goes on to be about, as a block added is.
        if let Some(added) = self.tournaments.competition_added.clone() {
            self.tournaments.competition_looking = Some(added);
        }
    }
}

// What the next knockout is to be ----------------------------------------------------------------

/// Notes that the next knockout is to have a draw of `places`.
#[given(expr = "the knockout is to have a draw of {int} places")]
fn draw_places(world: &mut Accounts, places: i32) {
    world.tournaments.competition_said.places = Some(f64::from(places));
}

/// Says the next knockout's `ordinal` round is to be the best of `games`.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its {word} round is to be the best of {int}")]
fn round_best_of(world: &mut Accounts, ordinal: String, games: i32) {
    world
        .tournaments
        .competition_said
        .round_best_of
        .insert(round_index(&ordinal), f64::from(games));
}

/// Says the next knockout is to have its `ordinal` round's losers played on in the losers knockout
/// `name`.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout is to have its {word} round's losers played on in {string}")]
fn losers_played_on(world: &mut Accounts, ordinal: String, name: String) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a round's index is at most 4, which a float holds exactly"
    )]
    world
        .tournaments
        .competition_said
        .losers
        .push((name, round_index(&ordinal) as f64));
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Adds the knockout `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the knockout
/// is refused, the scenario looks at no tournament and has written none, the application's
/// tournaments are not stood up, reading the tournament's events fails, or the mediator panics in
/// sending the adding, as `Mediator::send` says.
#[given(expr = "{string} has added the knockout {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_knockout(account.value(), &name).await;
    assert_eq!(world.failure, None, "Adding the knockout was refused.");
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the knockout `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(expr = "the reader signed in to the account for {string} adds the knockout {string}")]
async fn adds(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_knockout(account.value(), &name).await;
}

/// Adds the knockout `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament and has written
/// none, the application's tournaments are not stood up, reading the tournament's events fails, or
/// the mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to that account adds the knockout {string}")]
async fn that_account_adds(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.add_the_knockout(&account, &name).await;
}

/// Adds the knockout `name` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account written as {string} adds the knockout {string}")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String, name: String) {
    world.add_the_knockout(&written, &name).await;
}
