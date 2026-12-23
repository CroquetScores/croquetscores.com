//! The steps of reading a tournament's players' page, over the world of the application's features
//! about accounts and tournaments: askings sent through the mediator the application's tournaments
//! are stood up in, by the tournament's address, with nobody signed in, and what they answered,
//! each player and team named by what it is called. What every page says of its tournament is in
//! `reading_tournament_pages.rs`. Included by the steps of reading a tournament's players.
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::{
    PlayerOfPlayers, PublicPlayersOfTournament, TeamOfPlayers, TeamPlayerOfPlayers,
    TournamentPlayersToRead,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the players' page of the tournament at `address` on `website`, keeping what it
    /// answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_players(&mut self, website: &str, address: &str) {
        let outcome = self
            .mediator()
            .query(PublicPlayersOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The players' page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a players' page.
    fn players_page(&self) -> &TournamentPlayersToRead {
        self.page_answered_as::<TournamentPlayersToRead>()
    }

    /// The tournament's own player answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` is answered, or no players' page was answered.
    fn own_player_answered(&self, name: &str) -> &PlayerOfPlayers {
        self.players_page()
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    /// The team answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no team called `name` is answered, or no players' page was answered.
    fn team_of_players(&self, name: &str) -> &TeamOfPlayers {
        self.players_page()
            .teams
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    /// The player called `name` of the team answered called `team`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` of the team `team` is answered, no team called `team` is, or
    /// no players' page was answered.
    fn player_of_team_answered(&self, name: &str, team: &str) -> &TeamPlayerOfPlayers {
        self.team_of_players(team)
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} of {team} is not answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the players' page of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public players of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_players("croquetscores.com", &address).await;
}

/// Asks for the players' page of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public players of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_players(&website, &address).await;
}

// The tournament's own players --------------------------------------------------------------------

/// Checks how many of the tournament's own players are answered.
///
/// # Panics
///
/// Where another number are, or no players' page was answered.
#[then(expr = "{int} public players are answered")]
fn so_many_players(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_page().players.len(), count);
}

/// Checks the player answered at the place `ordinal`.
///
/// # Panics
///
/// Where another player is answered there, or none; `ordinal` is no place from first to fifth; or
/// no players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} public player answered is {string}")]
fn player_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world
            .players_page()
            .players
            .get(place(&ordinal))
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks what the player `name` is answered representing.
///
/// # Panics
///
/// Where they represent something else, or nothing, no player called `name` is answered, or no
/// players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the public player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.own_player_answered(&name).representing.as_deref(),
        Some(representing.as_str())
    );
}

/// Checks the name the world rankings know the player `name` by.
///
/// # Panics
///
/// Where they are known by another, no player called `name` is answered, or no players' page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered known by the world rankings as {string}")]
fn known_by_the_rankings(world: &mut Accounts, name: String, world_ranking_name: String) {
    assert_eq!(
        world.own_player_answered(&name).world_ranking_name,
        world_ranking_name
    );
}

/// Checks the handicap the player `name` is answered with.
///
/// # Panics
///
/// Where they have another handicap, or none, no player called `name` is answered, or no players'
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the public player {string} is answered with the handicap {string}")]
fn with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(
        world.own_player_answered(&name).handicap.as_deref(),
        Some(handicap.as_str())
    );
}

/// Checks the flag the player `name` is answered flying.
///
/// # Panics
///
/// Where they fly another flag, or none, no player called `name` is answered, or no players' page
/// was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the public player {string} is answered flying the flag {string}")]
fn flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(
        world.own_player_answered(&name).flag.as_deref(),
        Some(flag.as_str())
    );
}

/// Checks where the player `name` is answered as found.
///
/// # Panics
///
/// Where they are found at another address, no player called `name` is answered, or no players'
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered as found at {string}")]
fn player_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.own_player_answered(&name).address, address);
}

// A tournament played by teams, team by team ------------------------------------------------------

/// Checks the tournament answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no players' page was answered.
#[then(expr = "the tournament of the players answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.players_page().played_by_teams);
}

/// Checks the tournament answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no players' page was answered.
#[then(expr = "the tournament of the players answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.players_page().played_by_teams);
}

/// Checks how many teams of the players are answered.
///
/// # Panics
///
/// Where another number are, or no players' page was answered.
#[then(expr = "{int} teams of the players are answered")]
fn so_many_teams(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_page().teams.len(), count);
}

/// Checks the team answered at the place `ordinal`.
///
/// # Panics
///
/// Where another team is answered there, or none; `ordinal` is no place from first to fifth; or no
/// players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the players answered is {string}")]
fn team_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world
            .players_page()
            .teams
            .get(place(&ordinal))
            .map(|team| team.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks how many players of the team `team` are answered.
///
/// # Panics
///
/// Where another number are, no team called `team` is answered, or no players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{int} player(s) of the team {string} is/are among the players answered")]
fn so_many_of_the_team(world: &mut Accounts, count: usize, team: String) {
    assert_eq!(world.team_of_players(&team).players.len(), count);
}

/// Checks the player of the team `team` answered at the place `ordinal`.
///
/// # Panics
///
/// Where another player is answered there, or none; `ordinal` is no place from first to fifth; or
/// no team called `team` is answered, or no players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the team {string} among the players answered is {string}")]
fn team_player_in_place(world: &mut Accounts, ordinal: String, team: String, name: String) {
    assert_eq!(
        world
            .team_of_players(&team)
            .players
            .get(place(&ordinal))
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the name the world rankings know the player `name` of the team `team` by.
///
/// # Panics
///
/// Where they are known by another, no player called `name` of the team `team` is answered, no team
/// called `team` is, or no players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the player {string} of the team {string} is answered known by the world rankings as {string}"
)]
fn team_player_known_by_the_rankings(
    world: &mut Accounts,
    name: String,
    team: String,
    world_ranking_name: String,
) {
    assert_eq!(
        world
            .player_of_team_answered(&name, &team)
            .world_ranking_name,
        world_ranking_name
    );
}

/// Checks where the player `name` of the team `team` is answered as found.
///
/// # Panics
///
/// Where they are found at another address, no player called `name` of the team `team` is answered,
/// no team called `team` is, or no players' page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} of the team {string} is answered as found at {string}")]
fn team_player_found_at(world: &mut Accounts, name: String, team: String, address: String) {
    assert_eq!(world.player_of_team_answered(&name, &team).address, address);
}
