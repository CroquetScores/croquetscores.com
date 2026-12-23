//! The steps of correcting a tournament's block, over the world of the application's features about
//! accounts and tournaments: updates sent through the mediator the application's tournaments are
//! stood up in, of the competition the scenario names, in the tournament it looks at, saying the
//! block again as it is but for what the scenario says the update changes. What every update says,
//! and the competition it asks about, are the steps every feature about correcting a competition
//! shares, in `support/competitions/updating_competitions.rs`, and what came of them is read by
//! those every feature about adding one shares, in `support/competitions/adding_competitions.rs`.
//! Included by the steps of correcting a block.
use croquetscores_application::operations::tournaments::its_competitions::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::its_competitions::update_block::UpdateBlock;
use croquetscores_domain::tournaments::tournament::{CompetitionInTournament, CompetitionShape};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    /// The block as it is kept, but for what the scenario says the update changes. One refused
    /// before what it says is looked at, as a competition the scenario wrote or one that is not a
    /// block is, is said with the least it could be.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no competition's id and looks at no tournament, the application's
    /// tournaments are not stood up or cannot be read, or the tournament has no competition called
    /// `name`.
    async fn block_update_of(&mut self, name: &str) -> (String, BlockRequest) {
        let (id, found, said) = self.competition_to_update(name).await;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of games or rounds is small, which a float holds exactly"
        )]
        let (kept_name, best_of, rounds) = match found {
            Some(CompetitionInTournament {
                reference,
                shape:
                    CompetitionShape::Block {
                        best_of, rounds, ..
                    },
                ..
            }) => (
                reference.name().to_string(),
                best_of.count() as f64,
                rounds.count() as f64,
            ),
            Some(other) => (other.reference.name().to_string(), 1.0, 1.0),
            None => (name.to_owned(), 1.0, 1.0),
        };
        (
            id,
            BlockRequest {
                name: said.name.unwrap_or(kept_name),
                best_of: said.best_of.unwrap_or(best_of),
                rounds: said.rounds.unwrap_or(rounds),
                rules: said.rules,
                tie_break: said.tie_break,
            },
        )
    }

    /// Sends an update of the block `name` from the account written as `account`, noting what it
    /// was answered with.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament has no competition called
    /// `name`, or the mediator panics on the update.
    async fn update_the_block(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, block) = self.block_update_of(name).await;
        let command = UpdateBlock::new(account, &tournament, &competition, block, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// What the next update is to change, of a block alone --------------------------------------------

#[given(expr = "the update makes the block played in {int} rounds")]
fn update_rounds(world: &mut Accounts, rounds: i32) {
    world.tournaments.competition_update.rounds = Some(f64::from(rounds));
}

#[given(expr = "the update makes the block go by the tie break {string}")]
fn update_tie_break(world: &mut Accounts, code: String) {
    world.tournaments.competition_update.tie_break = Some(code);
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Updates the block `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_block` says.
#[given(expr = "{string} has updated the block {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_block(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the block was refused.");
}

// Updating ---------------------------------------------------------------------------------------

/// Updates the block `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_block` says.
#[when(expr = "the reader signed in to the account for {string} updates the block {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_block(account.value(), &name).await;
}

/// Updates the block `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as `update_the_block`
/// says.
#[when(expr = "the reader signed in to that account updates the block {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_block(&account, &name).await;
}

/// Updates the block `name` from the account written as `written`.
///
/// # Panics
///
/// Where the update cannot be sent, as `update_the_block` says.
#[when(expr = "the reader signed in to the account written as {string} updates the block {string}")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String, name: String) {
    world.update_the_block(&written, &name).await;
}
