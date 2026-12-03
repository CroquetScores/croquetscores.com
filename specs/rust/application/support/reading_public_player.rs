// The steps of reading a player's page, over the world of the application's features about
// accounts and tournaments: askings sent through the mediator the application's tournaments are
// stood up in, by the tournament's address and the player's slug, with nobody signed in, and what
// they answered, each game by its place in the list and each competition by its name. What every
// page says of its tournament is in reading_tournament_pages.rs. Included by the steps of reading a
// tournament's player.
use croquetscores_application::operations::tournaments::public_player_of_tournament::{
    GameOfPlayer, GameResult, PlayerToRead, PublicPlayerOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_player(&mut self, website: &str, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicPlayerOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn player_page(&self) -> &PlayerToRead {
        self.page_answered_as::<PlayerToRead>()
    }

    fn game_answered(&self, ordinal: &str) -> &GameOfPlayer {
        self.player_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the player {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_player("croquetscores.com", &address, &slug)
        .await;
}

#[when(expr = "the player {string} of the tournament on {string} at {string} is asked for")]
async fn asked_for_on(world: &mut Accounts, slug: String, website: String, address: String) {
    world.read_the_player(&website, &address, &slug).await;
}

// The player --------------------------------------------------------------------------------------

#[then(expr = "the player answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.player_page().name, name);
}

// Whether a tournament's own player or a team's, since the page says a team's player's team.
#[then(expr = "the player answered plays in a tournament played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.player_page().played_by_teams);
}

#[then(expr = "the player answered plays in a tournament not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.player_page().played_by_teams);
}

// Their games -------------------------------------------------------------------------------------

#[then(expr = "{int} games are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.player_page().games.len(), count);
}

#[then(expr = "the {word} game answered was won")]
fn won(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.game_answered(&ordinal).result, GameResult::Won);
}

#[then(expr = "the {word} game answered was lost")]
fn lost(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.game_answered(&ordinal).result, GameResult::Lost);
}

#[then(expr = "the {word} game answered was drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.game_answered(&ordinal).result, GameResult::Drawn);
}

#[then(expr = "the {word} game answered was against {string}")]
fn against(world: &mut Accounts, ordinal: String, opponent: String) {
    assert_eq!(world.game_answered(&ordinal).opponent.name, opponent);
}

#[then(expr = "the {word} game answered has the player's score {string}")]
fn the_players_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_answered(&ordinal).score, score);
}

#[then(expr = "the {word} game answered has the opponent's score {string}")]
fn the_opponents_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_answered(&ordinal).opponent_score, score);
}

#[then(expr = "the {word} game answered was against a player found at {string}")]
fn against_one_found_at(world: &mut Accounts, ordinal: String, address: String) {
    assert_eq!(world.game_answered(&ordinal).opponent.address, address);
}

#[then(expr = "the {word} game answered was against a player of no team")]
fn against_one_of_no_team(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.game_answered(&ordinal).opponent.team, None);
}

#[then(expr = "the {word} game answered was against a player of the team {string}")]
fn against_one_of_the_team(world: &mut Accounts, ordinal: String, team: String) {
    assert_eq!(
        world.game_answered(&ordinal).opponent.team.as_deref(),
        Some(team.as_str())
    );
}

#[then(expr = "the {word} game answered was played in {string}")]
fn played_in(world: &mut Accounts, ordinal: String, competition: String) {
    assert_eq!(world.game_answered(&ordinal).competition.name, competition);
}

#[then(expr = "the {word} game answered was withdrawn")]
fn withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_answered(&ordinal).withdrawn);
}

#[then(expr = "the {word} game answered was not withdrawn")]
fn not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_answered(&ordinal).withdrawn);
}

// The competitions they play in -------------------------------------------------------------------

#[then(expr = "{int} competition(s) of the player is/are answered")]
fn so_many_competitions(world: &mut Accounts, count: usize) {
    assert_eq!(world.player_page().entered.len(), count);
}

#[then(expr = "the {word} competition of the player answered is {string}")]
fn competition_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world
            .player_page()
            .entered
            .get(place(&ordinal))
            .map(|competition| competition.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the competition of the player {string} is answered as found at {string}")]
fn competition_found_at(world: &mut Accounts, name: String, address: String) {
    let found = world
        .player_page()
        .entered
        .iter()
        .find(|competition| competition.name == name)
        .unwrap_or_else(|| panic!("{name} is not answered."));
    assert_eq!(found.address, address);
}
