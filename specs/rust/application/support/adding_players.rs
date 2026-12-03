// The steps of adding a player to a tournament, over the world of the application's features about
// accounts and tournaments: addings sent through the mediator the application's tournaments are
// stood up in, of the player the scenario describes, to the tournament it looks at, and the player
// added, read back from where the tournament is kept. Included by the steps of adding a player.
use croquetscores_application::operations::tournaments::add_player::{AddPlayer, PlayerRequest};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    // The player the scenario describes: Sam Someone, representing nothing and flying no flag,
    // unless it said otherwise.
    fn player_to_add(&self) -> PlayerRequest {
        PlayerRequest {
            name: self
                .tournaments
                .player_name_said
                .clone()
                .unwrap_or_else(|| "Sam Someone".to_owned()),
            ..self.tournaments.player_said.clone()
        }
    }

    async fn add_the_player(&mut self, account: &str, player: PlayerRequest) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        // Counted where there is a tournament to count, so that what the request leaves recorded
        // can be told from what was there before.
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let command =
            AddPlayer::new(account, &tournament, player, Some(self.moment())).expect("an adding");
        let outcome = self.mediator().send(command).await;
        self.tournaments.player_added = self.answered_or_refused(outcome);
    }

    async fn the_player_added(&self) -> TournamentPlayer {
        let id = self
            .tournaments
            .player_added
            .clone()
            .unwrap_or_else(|| panic!("No player was added: {:?}", self.failure));
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| player.id() == &id)
            .cloned()
            .expect("The tournament does not have the player added.")
    }
}

// What the next player is to be -----------------------------------------------------------------

#[given(expr = "the player's name is to be {string}")]
fn name_is_to_be(world: &mut Accounts, name: String) {
    world.tournaments.player_name_said = Some(name);
}

#[given(expr = "the player is to represent {string}")]
fn to_represent(world: &mut Accounts, representing: String) {
    world.tournaments.player_said.representing = Some(representing);
}

#[given(expr = "the player is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut Accounts, handicap: String) {
    world.tournaments.player_said.handicap = Some(handicap);
}

#[given(expr = "the player is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut Accounts, flag: String) {
    world.tournaments.player_said.flag = Some(flag);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut Accounts, name: String) {
    world.tournaments.player_said.world_ranking_name = Some(name);
}

// What was done before ---------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. The player is what the scenario said the next one was to be, but for their name.
#[given(expr = "{string} has added the player {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let player = PlayerRequest {
        name,
        ..world.tournaments.player_said.clone()
    };
    world.add_the_player(account.value(), player).await;
    assert_eq!(world.failure, None, "Adding the player was refused.");
}

// Adding ----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} adds the player")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let player = world.player_to_add();
    world.add_the_player(account.value(), player).await;
}

#[when(expr = "the reader signed in to that account adds the player")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    let player = world.player_to_add();
    world.add_the_player(&account, player).await;
}

#[when(expr = "the reader signed in to the account written as {string} adds the player")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    let player = world.player_to_add();
    world.add_the_player(&written, player).await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "{string} is one of the tournament's players")]
async fn is_one_of_its_players(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    assert!(
        tournament
            .players()
            .iter()
            .any(|player| player.name().as_str() == name),
        "{name} is not one of its players."
    );
}

#[then(expr = "it is answered with the id of the tournament's player {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let found = tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map(|player| player.id().clone())
        .unwrap_or_else(|| panic!("The tournament has no player called {name}."));
    assert_eq!(world.tournaments.player_added, Some(found));
}

#[then(expr = "the player added is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_added().await.name().as_str(), name);
}

#[then(expr = "the player added represents {string}")]
async fn represents(world: &mut Accounts, representing: String) {
    assert_eq!(
        world.the_player_added().await.representing(),
        Some(representing.as_str())
    );
}

#[then(expr = "the player added has the handicap {string}")]
async fn has_the_handicap(world: &mut Accounts, handicap: String) {
    assert_eq!(
        world.the_player_added().await.handicap(),
        Some(handicap.as_str())
    );
}

#[then(expr = "the player added flies the flag {string}")]
async fn flies_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(
        world
            .the_player_added()
            .await
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

#[then(expr = "the player added has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_player_added()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

#[then(expr = "the tournament has no players")]
async fn has_no_players(world: &mut Accounts) {
    assert!(world.the_tournament().await.players().is_empty());
}
