// The steps of moving a tournament's player up or down, over the world of the application's
// features about accounts and tournaments: movings sent through the mediator the application's
// tournaments are stood up in, of the player the scenario names, in the tournament it asks about,
// and the tournament's players in their order, read back from where the tournament is kept. The way
// to move, where the scenario writes it, is moving a team's step, in support/moving_teams.rs, and
// the player a request asks about is found as entering one finds them, in
// support/entering_players.rs. Included by the steps of moving a tournament's player.
use croquetscores_application::operations::tournaments::move_player::MovePlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn move_the_player(&mut self, account: &str, name: &str, way: &str) {
        let tournament = self.tournament_asked_about().await;
        let player = self.player_asked_about(Some(name)).await;
        let command = MovePlayer::new(account, &tournament, &player, way, Some(self.moment()))
            .expect("a moving");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    // The name of the player in `place` among the tournament's, in the order the tournament puts
    // them, counted from 1 as a reader counts them.
    async fn tournament_player_in_place(&self, place: usize) -> String {
        self.the_tournament()
            .await
            .players()
            .get(place - 1)
            .map(|player| player.name().to_string())
            .unwrap_or_else(|| panic!("The tournament has no player in place {place}."))
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(regex = r#"^"([^"]*)" has moved the player "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_player(account.value(), &name, &way).await;
    assert_eq!(world.failure, None, "Moving the player was refused.");
}

#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the player "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_player(account.value(), &name, &way).await;
}

#[when(regex = r#"^the reader signed in to that account moves the player "([^"]*)" (up|down)$"#)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_player(&account, &name, &way).await;
}

#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" moves the player "([^"]*)" (up|down)$"#
)]
async fn the_account_written_as_moves(
    world: &mut Accounts,
    written: String,
    name: String,
    way: String,
) {
    world.move_the_player(&written, &name, &way).await;
}

#[when(
    expr = "the reader signed in to the account for {string} moves the player {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world.move_the_player(account.value(), &name, &way).await;
}

#[then(expr = "the tournament's first player is {string}")]
async fn first_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(1).await, name);
}

#[then(expr = "the tournament's second player is {string}")]
async fn second_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(2).await, name);
}

#[then(expr = "the tournament's third player is {string}")]
async fn third_player(world: &mut Accounts, name: String) {
    assert_eq!(world.tournament_player_in_place(3).await, name);
}
