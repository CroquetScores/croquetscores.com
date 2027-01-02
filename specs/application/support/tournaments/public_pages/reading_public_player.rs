//! The steps of reading a player's page, over the world of the application's features about
//! accounts and tournaments: askings sent through the mediator the application's tournaments are
//! stood up in, by the tournament's address and the player's slug, with nobody signed in, and what
//! they answered, each game by its place in the list and each competition by its name. What every
//! page says of its tournament is in `reading_tournament_pages.rs`. Included by the steps of
//! reading a tournament's player.
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::{
    GameOfPlayer, GameResult, PlayerToRead, PublicPlayerOfTournament,
};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the player at `slug` of the tournament at `address` on `website`, keeping what it
    /// answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_player(&mut self, website: &str, address: &str, slug: &str) {
        let outcome = self
            .page_asked_for(PublicPlayerOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The player's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a player's.
    fn player_page(&self) -> &PlayerToRead {
        self.page_answered_as::<PlayerToRead>()
    }

    /// The game of the player answered at the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where no game is answered at the place `ordinal`, `ordinal` is no place from first to fifth,
    /// or no player's page was answered.
    fn game_at_place_answered(&self, ordinal: &str) -> &GameOfPlayer {
        self.player_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the player at `slug` of the tournament at `address`, and counts what it asks of the
/// database.
///
/// # Panics
///
/// Where the page is refused, no part of the application has been stood up, or the asking panics on
/// its way through the mediator, as `Mediator::query` says.
#[given(
    expr = "the questions asked of the database for the player {string} of the tournament at {string} are counted"
)]
async fn questions_counted(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_player("croquetscores.com", &address, &slug)
        .await;
    world.questions_are_counted();
}

/// Asks for the player at `slug` of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the player {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_player("croquetscores.com", &address, &slug)
        .await;
}

/// Asks for the player at `slug` of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the player {string} of the tournament on {string} at {string} is asked for")]
async fn asked_for_on(world: &mut Accounts, slug: String, website: String, address: String) {
    world.read_the_player(&website, &address, &slug).await;
}

// The player --------------------------------------------------------------------------------------

/// Checks what the player answered is called.
///
/// # Panics
///
/// Where they are called another name, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.player_page().name, name);
}

// Whether a tournament's own player or a team's, since the page says a team's player's team.
/// Checks the player answered plays in a tournament played by teams.
///
/// # Panics
///
/// Where the tournament is not, or no player's page was answered.
#[then(expr = "the player answered plays in a tournament played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.player_page().played_by_teams);
}

/// Checks the player answered plays in a tournament not played by teams.
///
/// # Panics
///
/// Where the tournament is, or no player's page was answered.
#[then(expr = "the player answered plays in a tournament not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.player_page().played_by_teams);
}

// Their games -------------------------------------------------------------------------------------

/// Checks how many games are answered.
///
/// # Panics
///
/// Where another number are, or no player's page was answered.
#[then(expr = "{int} games of the player are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.player_page().games.len(), count);
}

/// Checks the game answered at the place `ordinal` was won.
///
/// # Panics
///
/// Where it was lost or drawn, no game is answered at the place `ordinal`, `ordinal` is no place
/// from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was won")]
fn won(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).result,
        GameResult::Won
    );
}

/// Checks the game answered at the place `ordinal` was lost.
///
/// # Panics
///
/// Where it was won or drawn, no game is answered at the place `ordinal`, `ordinal` is no place
/// from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was lost")]
fn lost(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).result,
        GameResult::Lost
    );
}

/// Checks the game answered at the place `ordinal` was drawn.
///
/// # Panics
///
/// Where it was won or lost, no game is answered at the place `ordinal`, `ordinal` is no place from
/// first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).result,
        GameResult::Drawn
    );
}

/// Checks who the game answered at the place `ordinal` was against.
///
/// # Panics
///
/// Where it was against another player, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was against {string}")]
fn against(world: &mut Accounts, ordinal: String, opponent: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).opponent.name,
        opponent
    );
}

/// Checks the player's score in the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where another score is answered, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered has the player's score {string}")]
fn the_players_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_at_place_answered(&ordinal).score, score);
}

/// Checks the opponent's score in the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where another score is answered, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered has the opponent's score {string}")]
fn the_opponents_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_at_place_answered(&ordinal).opponent_score, score);
}

/// Checks where the opponent in the game answered at the place `ordinal` is found.
///
/// # Panics
///
/// Where they are found at another address, no game is answered at the place `ordinal`, `ordinal`
/// is no place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was against a player found at {string}")]
fn against_one_found_at(world: &mut Accounts, ordinal: String, address: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).opponent.address,
        address
    );
}

/// Checks the opponent in the game answered at the place `ordinal` is of no team.
///
/// # Panics
///
/// Where they are of one, no game is answered at the place `ordinal`, `ordinal` is no place from
/// first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was against a player of no team")]
fn against_one_of_no_team(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.game_at_place_answered(&ordinal).opponent.team, None);
}

/// Checks the team of the opponent in the game answered at the place `ordinal`.
///
/// # Panics
///
/// Where they are of another team, or none, no game is answered at the place `ordinal`, `ordinal`
/// is no place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game answered was against a player of the team {string}")]
fn against_one_of_the_team(world: &mut Accounts, ordinal: String, team: String) {
    assert_eq!(
        world
            .game_at_place_answered(&ordinal)
            .opponent
            .team
            .as_deref(),
        Some(team.as_str())
    );
}

/// Checks the competition the game answered at the place `ordinal` was played in.
///
/// # Panics
///
/// Where it was played in another, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the player answered was played in {string}")]
fn played_in(world: &mut Accounts, ordinal: String, competition: String) {
    assert_eq!(
        world.game_at_place_answered(&ordinal).competition.name,
        competition
    );
}

/// Checks the game answered at the place `ordinal` was withdrawn.
///
/// # Panics
///
/// Where it was not, no game is answered at the place `ordinal`, `ordinal` is no place from first
/// to fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the player answered was withdrawn")]
fn withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_at_place_answered(&ordinal).withdrawn);
}

/// Checks the game answered at the place `ordinal` was not withdrawn.
///
/// # Panics
///
/// Where it was, no game is answered at the place `ordinal`, `ordinal` is no place from first to
/// fifth, or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the player answered was not withdrawn")]
fn not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_at_place_answered(&ordinal).withdrawn);
}

// The competitions they play in -------------------------------------------------------------------

/// Checks how many competitions of the player are answered.
///
/// # Panics
///
/// Where another number are, or no player's page was answered.
#[then(expr = "{int} competition(s) of the player is/are answered")]
fn so_many_competitions(world: &mut Accounts, count: usize) {
    assert_eq!(world.player_page().entered.len(), count);
}

/// Checks the competition of the player answered at the place `ordinal`.
///
/// # Panics
///
/// Where another competition is answered there, or none; `ordinal` is no place from first to fifth;
/// or no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks where the competition of the player `name` is answered as found.
///
/// # Panics
///
/// Where it is answered as found at another address, no competition called `name` is answered, or
/// no player's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
