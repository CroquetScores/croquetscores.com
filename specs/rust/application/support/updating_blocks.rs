// The steps of correcting a tournament's block, over the world of the application's features about
// accounts and tournaments: updates sent through the mediator the application's tournaments are
// stood up in, of the competition the scenario names, in the tournament it looks at, saying the
// block again as it is but for what the scenario says the update changes. What every update says,
// and the competition it asks about, are the steps every feature about correcting a competition
// shares, in support/updating_competitions.rs, and what came of them is read by those every feature
// about adding one shares, in support/adding_competitions.rs. Included by the steps of correcting a
// block.
use croquetscores_application::operations::tournaments::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::update_block::UpdateBlock;
use croquetscores_domain::tournaments::tournament::{CompetitionInTournament, CompetitionShape};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    // The block as it is kept, but for what the scenario says the update changes. One refused
    // before what it says is looked at, as a competition the scenario wrote or one that is not a
    // block is, is said with the least it could be.
    async fn block_update_of(&mut self, name: &str) -> (String, BlockRequest) {
        let (id, found, said) = self.competition_to_update(name).await;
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

    async fn update_the_block(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, block) = self.block_update_of(name).await;
        let command = UpdateBlock::new(
            account,
            &tournament,
            &competition,
            block,
            Some(self.moment()),
        )
        .expect("an update");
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
#[given(expr = "{string} has updated the block {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_block(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the block was refused.");
}

// Updating ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} updates the block {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_block(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account updates the block {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_block(&account, &name).await;
}

#[when(expr = "the reader signed in to the account written as {string} updates the block {string}")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String, name: String) {
    world.update_the_block(&written, &name).await;
}
