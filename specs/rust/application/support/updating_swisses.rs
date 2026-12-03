// The steps of correcting a tournament's Swiss, over the world of the application's features about
// accounts and tournaments: updates sent through the mediator the application's tournaments are
// stood up in, of the competition the scenario names, in the tournament it looks at, saying the
// Swiss again as it is but for what the scenario says the update changes. What every update says,
// and the competition it asks about, are the steps every feature about correcting a competition
// shares, in support/updating_competitions.rs, and what came of them is read by those every feature
// about adding one shares, in support/adding_competitions.rs. Included by the steps of correcting a
// Swiss.
use croquetscores_application::operations::tournaments::add_swiss::SwissRequest;
use croquetscores_application::operations::tournaments::update_swiss::UpdateSwiss;
use croquetscores_domain::tournaments::tournament::{CompetitionInTournament, CompetitionShape};
use cucumber::{given, when};

use crate::accounts::Accounts;

impl Accounts {
    // The Swiss as it is kept, but for what the scenario says the update changes. One refused
    // before what it says is looked at, as a competition the scenario wrote or one that is not a
    // Swiss is, is said with the least it could be.
    async fn swiss_update_of(&mut self, name: &str) -> (String, SwissRequest) {
        let (id, found, said) = self.competition_to_update(name).await;
        let (kept_name, best_of) = match found {
            Some(CompetitionInTournament {
                reference,
                shape: CompetitionShape::Swiss { best_of },
                ..
            }) => (reference.name().to_string(), best_of.count() as f64),
            Some(other) => (other.reference.name().to_string(), 1.0),
            None => (name.to_owned(), 1.0),
        };
        (
            id,
            SwissRequest {
                name: said.name.unwrap_or(kept_name),
                best_of: said.best_of.unwrap_or(best_of),
                rules: said.rules,
            },
        )
    }

    async fn update_the_swiss(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, swiss) = self.swiss_update_of(name).await;
        let command = UpdateSwiss::new(
            account,
            &tournament,
            &competition,
            swiss,
            Some(self.moment()),
        )
        .expect("an update");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
#[given(expr = "{string} has updated the Swiss {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_swiss(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the Swiss was refused.");
}

// Updating ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} updates the Swiss {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_swiss(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account updates the Swiss {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_swiss(&account, &name).await;
}

#[when(expr = "the reader signed in to the account written as {string} updates the Swiss {string}")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String, name: String) {
    world.update_the_swiss(&written, &name).await;
}
