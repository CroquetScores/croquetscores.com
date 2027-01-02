//! The steps of reading a tournament's games, over the world of the application's features about
//! accounts and tournaments: askings sent through the mediator the application's tournaments are
//! stood up in, by the tournament's address, with nobody signed in, and what they answered, each
//! game found by its place in the list, and each of its players by whether they won it or lost it.
//! What every page says of its tournament is in `reading_tournament_pages.rs`. Included by the
//! steps of reading a tournament's games.
use croquetscores_application::operations::tournaments::its_competitions::games_of_tournament::{
    GameOfTournament, GamesOfTournament, TournamentGamesToRead,
};
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::PlayerInGame;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the games page of the tournament at `address` on `website`, keeping what it
    /// answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_games(&mut self, website: &str, address: &str) {
        let outcome = self
            .page_asked_for(GamesOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The games page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a games page.
    fn games_page(&self) -> &TournamentGamesToRead {
        self.page_answered_as::<TournamentGamesToRead>()
    }

    /// The game answered at the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where no game is answered at the place `ordinal`, `ordinal` is no place from first to fifth,
    /// or no games page was answered.
    fn game_in_place(&self, ordinal: &str) -> &GameOfTournament {
        self.games_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }

    /// The winner of the game in that place, or its loser, as the step says which.
    ///
    /// # Panics
    ///
    /// Where `side` is neither won nor lost, no game is answered at the place `ordinal`, `ordinal`
    /// is no place from first to fifth, or no games page was answered.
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

/// Asks for the games page of the tournament at `address`, and counts what it asks of the database.
///
/// # Panics
///
/// Where the page is refused, no part of the application has been stood up, or the asking panics on
/// its way through the mediator, as `Mediator::query` says.
#[given(
    expr = "the questions asked of the database for the games of the tournament at {string} are counted"
)]
async fn questions_counted(world: &mut Accounts, address: String) {
    world.read_the_games("croquetscores.com", &address).await;
    world.questions_are_counted();
}

/// Asks for the games page of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the games of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_games("croquetscores.com", &address).await;
}

/// Asks for the games page of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the games of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_games(&website, &address).await;
}

// The tournament ----------------------------------------------------------------------------------

/// Checks the tournament answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no games page was answered.
#[then(expr = "the tournament of the games answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.games_page().played_by_teams);
}

/// Checks the tournament answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no games page was answered.
#[then(expr = "the tournament of the games answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.games_page().played_by_teams);
}

/// Checks the sport of the tournament answered.
///
/// # Panics
///
/// Where it is of another sport, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is of the sport {string}")]
fn of_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.games_page().sport, sport);
}

/// Checks the country the tournament answered is played in.
///
/// # Panics
///
/// Where it is played in another, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is played in the country {string}")]
fn played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.games_page().country, country);
}

/// Checks the day the tournament answered starts on.
///
/// # Panics
///
/// Where it starts on another day, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered starts on {string}")]
fn starts_on(world: &mut Accounts, day: String) {
    assert_eq!(world.games_page().starts, day);
}

/// Checks the day the tournament answered finishes on.
///
/// # Panics
///
/// Where it finishes on another day, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered finishes on {string}")]
fn finishes_on(world: &mut Accounts, day: String) {
    assert_eq!(world.games_page().finishes, day);
}

// Its games ---------------------------------------------------------------------------------------

/// Checks how many games are answered.
///
/// # Panics
///
/// Where another number are, or no games page was answered.
#[then(expr = "{int} games are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.games_page().games.len(), count);
}

/// Checks who won and who lost the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where either was another player, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered is of {string} beating {string}")]
fn game_of(world: &mut Accounts, ordinal: String, winner: String, loser: String) {
    let game = world.game_in_place(&ordinal);
    assert_eq!(
        (game.winner.name.as_str(), game.loser.name.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

/// Checks the winner's score of the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where it was won with another score, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was won with {string}")]
fn won_with(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_in_place(&ordinal).winner_score, score);
}

/// Checks the loser's score of the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where it was lost with another score, no game is answered at the place `ordinal`, `ordinal` is
/// no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was lost with {string}")]
fn lost_with(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_in_place(&ordinal).loser_score, score);
}

/// Checks the competition the game answered at the place `ordinal` was played in.
///
/// # Panics
///
/// Where it was played in another, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was played in {string}")]
fn played_in(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(world.game_in_place(&ordinal).competition.name, name);
}

/// Checks when the game answered at the place `ordinal` was added.
///
/// # Panics
///
/// Where it was added at another moment, `at` cannot be read as a moment, no game is answered at
/// the place `ordinal`, `ordinal` is no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_in_place(&ordinal).added_at, moment(&at));
}

/// Checks the game answered at the place `ordinal` is drawn.
///
/// # Panics
///
/// Where it is not, no game is answered at the place `ordinal`, `ordinal` is no place from first to
/// fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered is drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_in_place(&ordinal).drawn);
}

/// Checks the game answered at the place `ordinal` is not drawn.
///
/// # Panics
///
/// Where it is, no game is answered at the place `ordinal`, `ordinal` is no place from first to
/// fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered is not drawn")]
fn not_drawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_in_place(&ordinal).drawn);
}

/// Checks the game answered at the place `ordinal` was withdrawn.
///
/// # Panics
///
/// Where it was not, no game is answered at the place `ordinal`, `ordinal` is no place from first
/// to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was withdrawn")]
fn withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_in_place(&ordinal).withdrawn);
}

/// Checks the game answered at the place `ordinal` was not withdrawn.
///
/// # Panics
///
/// Where it was, no game is answered at the place `ordinal`, `ordinal` is no place from first to
/// fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was not withdrawn")]
fn not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_in_place(&ordinal).withdrawn);
}

// Its players -------------------------------------------------------------------------------------

/// Checks what the player who won or lost the game at the place `ordinal` is answered as
/// representing.
///
/// # Panics
///
/// Where they represent something else, or nothing, `side` is neither won nor lost, no game is
/// answered at the place `ordinal`, `ordinal` is no place from first to fifth, or no games page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks the player who won or lost the game at the place `ordinal` is answered as representing
/// nothing.
///
/// # Panics
///
/// Where they represent something, `side` is neither won nor lost, no game is answered at the place
/// `ordinal`, `ordinal` is no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was {word} by a player representing nothing")]
fn by_one_representing_nothing(world: &mut Accounts, ordinal: String, side: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).representing, None);
}

/// Checks the handicap of the player who won or lost the game at the place `ordinal`.
///
/// # Panics
///
/// Where they have another handicap, or none, `side` is neither won nor lost, no game is answered
/// at the place `ordinal`, `ordinal` is no place from first to fifth, or no games page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was {word} by a player with the handicap {string}")]
fn by_one_with_the_handicap(world: &mut Accounts, ordinal: String, side: String, handicap: String) {
    assert_eq!(
        world.player_of_game(&ordinal, &side).handicap.as_deref(),
        Some(handicap.as_str())
    );
}

/// Checks the player who won or lost the game at the place `ordinal` is answered with no handicap.
///
/// # Panics
///
/// Where they have one, `side` is neither won nor lost, no game is answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was {word} by a player with no handicap")]
fn by_one_with_no_handicap(world: &mut Accounts, ordinal: String, side: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).handicap, None);
}

/// Checks the flag the player who won or lost the game at the place `ordinal` flies.
///
/// # Panics
///
/// Where they fly another flag, or none, `side` is neither won nor lost, no game is answered at the
/// place `ordinal`, `ordinal` is no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was {word} by a player flying the flag {string}")]
fn by_one_flying(world: &mut Accounts, ordinal: String, side: String, flag: String) {
    assert_eq!(
        world.player_of_game(&ordinal, &side).flag.as_deref(),
        Some(flag.as_str())
    );
}

/// Checks where the player who won or lost the game at the place `ordinal` is found.
///
/// # Panics
///
/// Where they are found at another address, `side` is neither won nor lost, no game is answered at
/// the place `ordinal`, `ordinal` is no place from first to fifth, or no games page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was {word} by a player found at {string}")]
fn by_one_found_at(world: &mut Accounts, ordinal: String, side: String, address: String) {
    assert_eq!(world.player_of_game(&ordinal, &side).address, address);
}
