// The steps of moving a tournament's competition up or down, over the world of the application's
// features about accounts and tournaments: movings sent through the mediator the application's
// tournaments are stood up in, of the competition the scenario names, in the tournament it asks
// about, and the tournament's competitions in their order, read back from where the tournament is
// kept. The way to move, where the scenario writes it, is moving a team's step, in
// support/moving_teams.rs, and the competition a request asks about is found as correcting one
// finds it, in support/updating_competitions.rs. Included by the steps of moving a competition, and
// of listing competitions, which puts them in order first.
use croquetscores_application::operations::tournaments::move_competition::MoveCompetition;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn move_the_competition(&mut self, account: &str, name: &str, way: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(name).await;
        let command =
            MoveCompetition::new(account, &tournament, &competition, way, Some(self.moment()))
                .expect("a moving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    // The name of the competition in `place` among the tournament's, in the order the tournament
    // puts them, counted from 1 as a reader counts them.
    async fn competition_in_place(&self, place: usize) -> String {
        self.the_tournament()
            .await
            .competitions()
            .get(place - 1)
            .map(|competition| competition.reference.name().to_string())
            .unwrap_or_else(|| panic!("The tournament has no competition in place {place}."))
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(regex = r#"^"([^"]*)" has moved the competition "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
    assert_eq!(world.failure, None, "Moving the competition was refused.");
}

#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the competition "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
}

#[when(
    regex = r#"^the reader signed in to that account moves the competition "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_competition(&account, &name, &way).await;
}

#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" moves the competition "([^"]*)" (up|down)$"#
)]
async fn the_account_written_as_moves(
    world: &mut Accounts,
    written: String,
    name: String,
    way: String,
) {
    world.move_the_competition(&written, &name, &way).await;
}

#[when(
    expr = "the reader signed in to the account for {string} moves the competition {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
}

#[then(expr = "the tournament's first competition is {string}")]
async fn first_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_place(1).await, name);
}

#[then(expr = "the tournament's second competition is {string}")]
async fn second_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_place(2).await, name);
}
