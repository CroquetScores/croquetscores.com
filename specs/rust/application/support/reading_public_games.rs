// The steps of reading a tournament's games, over the world of the application's features about
// accounts and tournaments: askings sent through the mediator the application's tournaments are
// stood up in, by the tournament's address, with nobody signed in, and what they answered, each
// game found by its place in the list, and each of its players by whether they won it or lost it.
// What every page says of its tournament is in reading_tournament_pages.rs. Included by the steps
// of reading a tournament's games.
use croquetscores_application::operations::tournaments::games_of_tournament::{
    GameOfTournament, GamesOfTournament, TournamentGamesToRead,
};
use croquetscores_application::operations::tournaments::public_swiss_of_tournament::PlayerInGame;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_games(&mut self, website: &str, address: &str) {
        let outcome = self
            .mediator()
            .query(GamesOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn games_page(&self) -> &TournamentGamesToRead {
        self.page_answered_as::<TournamentGamesToRead>()
    }

    fn game_in_place(&self, ordinal: &str) -> &GameOfTournament {
        self.games_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }

    // The winner of the game in that place, or its loser, as the step says which.
    fn player_of_game(&self, ordinal: &str, side: &str) -> &PlayerInGame {
        let game = self.game_in_place(ordinal);
        match side {
            "won" => &game.winner,
            "lost" => &game.loser,
            _ => panic!("A game is won or lost, not {side}."),
        }
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the games of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_games("croquetscores.com", &address).await;
}

#[when(expr = "the games of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_games(&website, &address).await;
}

// The tournament ----------------------------------------------------------------------------------

#[then(expr = "the tournament answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.games_page().played_by_teams);
}

#[then(expr = "the tournament answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.games_page().played_by_teams);
}

#[then(expr = "the tournament answered is of the sport {string}")]
fn of_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.games_page().sport, sport);
}

#[then(expr = "the tournament answered is played in the country {string}")]
fn played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.games_page().country, country);
}

#[then(expr = "the tournament answered starts on {string}")]
fn starts_on(world: &mut Accounts, day: String) {
    assert_eq!(world.games_page().starts, day);
}

#[then(expr = "the tournament answered finishes on {string}")]
fn finishes_on(world: &mut Accounts, day: String) {
    assert_eq!(world.games_page().finishes, day);
}

// Its games ---------------------------------------------------------------------------------------

#[then(expr = "{int} games are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.games_page().games.len(), count);
}

#[then(expr = "the {word} game answered is of {string} beating {string}")]
fn game_of(world: &mut Accounts, ordinal: String, winner: String, loser: String) {
    let game = world.game_in_place(&ordinal);
    assert_eq!(
        (game.winner.name.as_str(), game.loser.name.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

#[then(expr = "the {word} game answered was won with {string}")]
fn won_with(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_in_place(&ordinal).winner_score, score);
}

#[then(expr = "the {word} game answered was lost with {string}")]
fn lost_with(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_in_place(&ordinal).loser_score, score);
}

#[then(expr = "the {word} game answered was played in {string}")]
fn played_in(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(world.game_in_place(&ordinal).competition.name, name);
}

#[then(expr = "the {word} game answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_in_place(&ordinal).added_at, moment(&at));
}

#[then(expr = "the {word} game answered is drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_in_place(&ordinal).drawn);
}

#[then(expr = "the {word} game answered is not drawn")]
fn not_drawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_in_place(&ordinal).drawn);
}

#[then(expr = "the {word} game answered was withdrawn")]
fn withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_in_place(&ordinal).withdrawn);
}

#[then(expr = "the {word} game answered was not withdrawn")]
fn not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_in_place(&ordinal).withdrawn);
}

// Its players -------------------------------------------------------------------------------------

#[then(expr = "the {word} game answered was {word} by a player representing {string}")]
fn by_one_representing(world: &mut Accounts, ordinal: String, side: String, representing: String) {
    assert_eq!(
        world
            .player_of_game(&ordinal, &side)
            .representing
            .as_deref(),
        Some(representing.as_str())
    );
}

#[then(expr = "the {word} game answered was {word} by a player representing nothing")]
fn by_one_representing_nothing(world: &mut Accounts, ordinal: String, side: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).representing, None);
}

#[then(expr = "the {word} game answered was {word} by a player with the handicap {string}")]
fn by_one_with_the_handicap(world: &mut Accounts, ordinal: String, side: String, handicap: String) {
    assert_eq!(
        world.player_of_game(&ordinal, &side).handicap.as_deref(),
        Some(handicap.as_str())
    );
}

#[then(expr = "the {word} game answered was {word} by a player with no handicap")]
fn by_one_with_no_handicap(world: &mut Accounts, ordinal: String, side: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).handicap, None);
}

#[then(expr = "the {word} game answered was {word} by a player flying the flag {string}")]
fn by_one_flying(world: &mut Accounts, ordinal: String, side: String, flag: String) {
    assert_eq!(
        world.player_of_game(&ordinal, &side).flag.as_deref(),
        Some(flag.as_str())
    );
}

#[then(expr = "the {word} game answered was {word} by a player found at {string}")]
fn by_one_found_at(world: &mut Accounts, ordinal: String, side: String, address: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).address, address);
}
