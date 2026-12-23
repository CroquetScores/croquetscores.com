//! The steps of adding a Swiss to a tournament, over the world of the application's features about
//! accounts and tournaments: addings sent through the mediator the application's tournaments are
//! stood up in, of the Swiss the scenario names, to the tournament it looks at, the best of 1
//! unless it said otherwise. What came of them is read by the steps every feature about adding a
//! competition shares, in `support/competitions/adding_competitions.rs`. Included by the steps of
//! adding a Swiss.
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::{
    AddSwiss, SwissRequest,
};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    // Taken, not read, so that what a scenario says of the next Swiss is not said of every one
    // after it.
    /// The Swiss the scenario said is to be added next, called `name`.
    fn swiss_to_add(&mut self, name: &str) -> SwissRequest {
        let said = std::mem::take(&mut self.tournaments.competition_said);
        SwissRequest {
            name: name.to_owned(),
            best_of: said.best_of.unwrap_or(1.0),
            rules: said.rules,
        }
    }

    /// Adds the Swiss `name` as the account written as `account`, to the tournament asked about.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament and has written none, the application's
    /// tournaments are not stood up, reading the tournament's events fails, or the mediator panics
    /// in sending the adding, as `Mediator::send` says.
    async fn add_the_swiss(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let swiss = self.swiss_to_add(name);
        let command = AddSwiss::new(account, &tournament, swiss, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.competition_added = self.answered_or_refused(outcome);
        // The Swiss added is the one the scenario goes on to be about, as a block added is.
        if let Some(added) = self.tournaments.competition_added.clone() {
            self.tournaments.competition_looking = Some(added);
        }
    }
}

// What the next Swiss is to be -------------------------------------------------------------------

#[given(expr = "the Swiss is to be the best of {int}")]
fn best_of(world: &mut Accounts, games: i32) {
    world.tournaments.competition_said.best_of = Some(f64::from(games));
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Adds the Swiss `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the Swiss is
/// refused, the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[given(expr = "{string} has added the Swiss {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_swiss(account.value(), &name).await;
    assert_eq!(world.failure, None, "Adding the Swiss was refused.");
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the Swiss `name` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, reading
/// the tournament's events fails, or the mediator panics in sending the adding, as `Mediator::send`
/// says.
#[when(expr = "the reader signed in to the account for {string} adds the Swiss {string}")]
async fn adds(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.add_the_swiss(account.value(), &name).await;
}

/// Adds the Swiss `name` as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament and has written
/// none, the application's tournaments are not stood up, reading the tournament's events fails, or
/// the mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to that account adds the Swiss {string}")]
async fn that_account_adds(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.add_the_swiss(&account, &name).await;
}

/// Adds the Swiss `name` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament and has written none, the application's tournaments
/// are not stood up, reading the tournament's events fails, or the mediator panics in sending the
/// adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account written as {string} adds the Swiss {string}")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String, name: String) {
    world.add_the_swiss(&written, &name).await;
}
