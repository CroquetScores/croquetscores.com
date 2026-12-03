// The steps of correcting a tournament's block, over the world of the application's features about
// accounts and tournaments: updates sent through the mediator the application's tournaments are
// stood up in, of the competition the scenario names, in the tournament it looks at, saying the
// block again as it is but for what the scenario says the update changes. What came of them is read
// by the steps every feature about adding a competition shares, in support/adding_competitions.rs.
// Included by the steps of correcting a block.
use croquetscores_application::operations::tournaments::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::update_block::UpdateBlock;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, CompetitionShape};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    fn block_update_rules(&mut self) -> &mut CompetitionRulesSaid {
        self.tournaments
            .block_update
            .rules
            .get_or_insert_with(CompetitionRulesSaid::default)
    }

    // The competition as it is kept, but for what the scenario says the update changes. What the
    // scenario said is taken, so that it is said of this update alone.
    async fn block_update_of(&mut self, name: &str) -> (String, BlockRequest) {
        let said = std::mem::take(&mut self.tournaments.block_update);
        let written = self.tournaments.competition_written_as.take();
        let looked_at = self.tournament_looked_at();
        let kept = self
            .tournaments_keeping()
            .tournament(&looked_at)
            .await
            .is_some();
        // A request that names a competition the scenario wrote, or one in a tournament there is
        // not, is refused before what it says of the block is looked at, so the block is said
        // with the least it could be.
        let found = match written {
            Some(_) => None,
            None if !kept => None,
            None => Some(self.competition_called(name).await),
        };
        let Some(found) = found else {
            return (
                written.unwrap_or_else(|| CompetitionId::mint().to_string()),
                BlockRequest {
                    name: said.name.unwrap_or_else(|| name.to_owned()),
                    best_of: said.best_of.unwrap_or(1.0),
                    rounds: said.rounds.unwrap_or(1.0),
                    rules: said.rules,
                    tie_break: said.tie_break,
                },
            );
        };
        // A competition that is not a block is refused as one before what it says is looked at,
        // so it is said with the least it could be.
        let (best_of, rounds) = match found.shape {
            CompetitionShape::Block {
                best_of, rounds, ..
            } => (best_of.count() as f64, rounds.count() as f64),
            _ => (1.0, 1.0),
        };
        (
            found.reference.id().to_string(),
            BlockRequest {
                name: said
                    .name
                    .unwrap_or_else(|| found.reference.name().to_string()),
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

// What the next update is to change --------------------------------------------------------------

#[given(expr = "the update calls the competition {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.block_update.name = Some(name);
}

#[given(expr = "the update makes the competition the best of {int}")]
fn update_best_of(world: &mut Accounts, games: i32) {
    world.tournaments.block_update.best_of = Some(f64::from(games));
}

#[given(expr = "the update makes the block played in {int} rounds")]
fn update_rounds(world: &mut Accounts, rounds: i32) {
    world.tournaments.block_update.rounds = Some(f64::from(rounds));
}

#[given(expr = "the update makes the block go by the tie break {string}")]
fn update_tie_break(world: &mut Accounts, code: String) {
    world.tournaments.block_update.tie_break = Some(code);
}

#[given(expr = "the update says the competition is played under handicap")]
fn update_under_handicap(world: &mut Accounts) {
    world.block_update_rules().handicap = Some(true);
}

#[given(expr = "the update says the competition is Advantage")]
fn update_advantage(world: &mut Accounts) {
    world.block_update_rules().advantage = Some(true);
}

// A competition's id of the right kind, which the tournament has never had.
#[given(expr = "the competition asked about is one the tournament does not have")]
fn competition_not_had(world: &mut Accounts) {
    world.tournaments.competition_written_as = Some(CompetitionId::mint().to_string());
}

// Named by the id of the competition looked at, since an archived competition is renamed to free
// its name.
#[given(expr = "the competition asked about is the one looked at")]
fn competition_looked_at(world: &mut Accounts) {
    world.tournaments.competition_written_as = world
        .tournaments
        .competition_looking
        .as_ref()
        .map(ToString::to_string);
}

#[given(expr = "the competition asked about is written as {string}")]
fn competition_written_as(world: &mut Accounts, written: String) {
    world.tournaments.competition_written_as = Some(written);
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
