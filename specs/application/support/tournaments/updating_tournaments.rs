//! The steps of updating a tournament, over the world of the application's features about accounts
//! and tournaments: what the scenario says the update changes, and updates sent through the
//! mediator the application's tournaments are stood up in, about the tournament the scenario looks
//! at. Included by the steps of updating a tournament.
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the update the scenario describes, about the tournament it looks at, as the reader
    /// signed in to the account written as `account`. A tournament there is not is sent what a
    /// tournament created would be, since there is nothing to say again.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the application's tournaments are not stood up or
    /// cannot be read, or the mediator panics on the update. Otherwise never in practice: only
    /// where `update_of` does, and it says why it does not.
    async fn update_the_tournament(&mut self, account: &str) {
        let request = match self
            .tournaments_keeping()
            .tournament(&self.tournament_looked_at())
            .await
        {
            Some(tournament) => {
                let changed = self.tournaments.updating.clone();
                self.update_of(&tournament, &changed, true)
            }
            None => self.tournament_to_create(true),
        };
        self.ask_about_the_tournament(account, |account, tournament, at| {
            UpdateTournament::new(account, tournament, request, at)
        })
        .await;
    }
}

// What the update changes ------------------------------------------------------------------------

#[given(expr = "the update calls it {string}")]
fn calls_it(world: &mut Accounts, name: String) {
    world.tournaments.updating.name = Some(name);
}

#[given(expr = "the update starts it at {string}")]
fn starts_it_at(world: &mut Accounts, starts: String) {
    world.tournaments.updating.starts = Some(starts);
}

#[given(expr = "the update finishes it at {string}")]
fn finishes_it_at(world: &mut Accounts, finishes: String) {
    world.tournaments.updating.finishes = Some(finishes);
}

#[given(expr = "the update plays it in the sport {string}")]
fn plays_it_in_the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.updating.sport = Some(sport);
}

// Never both, as the form never lets a reader tick both.
#[given(expr = "the update makes it a national event")]
fn makes_it_national(world: &mut Accounts) {
    world.tournaments.updating.national = Some(true);
    world.tournaments.updating.international = Some(false);
}

#[given(expr = "the update makes it an international event")]
fn makes_it_international(world: &mut Accounts) {
    world.tournaments.updating.national = Some(false);
    world.tournaments.updating.international = Some(true);
}

#[given(expr = "the update makes it neither national nor international")]
fn makes_it_neither(world: &mut Accounts) {
    world.tournaments.updating.national = Some(false);
    world.tournaments.updating.international = Some(false);
}

// Updating -----------------------------------------------------------------------------------------

/// Updates the tournament from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_tournament` says.
#[when(expr = "the reader signed in to the account for {string} updates the tournament")]
async fn updates(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.update_the_tournament(account.value()).await;
}

/// Updates the tournament from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as
/// `update_the_tournament` says.
#[when(expr = "the reader signed in to that account updates the tournament")]
async fn that_account_updates(world: &mut Accounts) {
    let account = world.account_held();
    world.update_the_tournament(&account).await;
}

/// Updates the tournament from the account written as `written`.
///
/// # Panics
///
/// Where the update cannot be sent, as `update_the_tournament` says.
#[when(expr = "the reader signed in to the account written as {string} updates the tournament")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String) {
    world.update_the_tournament(&written).await;
}
