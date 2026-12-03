// The steps of reading a tournament's players' page, over the world of the application's features
// about accounts and tournaments: askings sent through the mediator the application's tournaments
// are stood up in, by the tournament's address, with nobody signed in, and what they answered, each
// player and team named by what it is called. What every page says of its tournament is in
// reading_tournament_pages.rs. Included by the steps of reading a tournament's players.
use croquetscores_application::operations::tournaments::public_players_of_tournament::{
    PlayerOfPlayers, PublicPlayersOfTournament, TeamOfPlayers, TeamPlayerOfPlayers,
    TournamentPlayersToRead,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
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

    fn players_page(&self) -> &TournamentPlayersToRead {
        self.page_answered_as::<TournamentPlayersToRead>()
    }

    fn player_answered(&self, name: &str) -> &PlayerOfPlayers {
        self.players_page()
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    fn team_of_players(&self, name: &str) -> &TeamOfPlayers {
        self.players_page()
            .teams
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    fn team_player_answered(&self, name: &str, team: &str) -> &TeamPlayerOfPlayers {
        self.team_of_players(team)
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} of {team} is not answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the public players of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_players("croquetscores.com", &address).await;
}

#[when(expr = "the public players of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_players(&website, &address).await;
}

// The tournament's own players --------------------------------------------------------------------

#[then(expr = "{int} players are answered")]
fn so_many_players(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_page().players.len(), count);
}

#[then(expr = "the {word} player answered is {string}")]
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

#[then(expr = "the player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.player_answered(&name).representing.as_deref(),
        Some(representing.as_str())
    );
}

#[then(expr = "the player {string} is answered known by the world rankings as {string}")]
fn known_by_the_rankings(world: &mut Accounts, name: String, world_ranking_name: String) {
    assert_eq!(
        world.player_answered(&name).world_ranking_name,
        world_ranking_name
    );
}

#[then(expr = "the player {string} is answered with the handicap {string}")]
fn with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(
        world.player_answered(&name).handicap.as_deref(),
        Some(handicap.as_str())
    );
}

#[then(expr = "the player {string} is answered flying the flag {string}")]
fn flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(
        world.player_answered(&name).flag.as_deref(),
        Some(flag.as_str())
    );
}

#[then(expr = "the player {string} is answered as found at {string}")]
fn player_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_answered(&name).address, address);
}

// A tournament played by teams, team by team ------------------------------------------------------

#[then(expr = "the tournament answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.players_page().played_by_teams);
}

#[then(expr = "the tournament answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.players_page().played_by_teams);
}

#[then(expr = "{int} teams of the players are answered")]
fn so_many_teams(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_page().teams.len(), count);
}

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

#[then(expr = "{int} player(s) of the team {string} is/are among the players answered")]
fn so_many_of_the_team(world: &mut Accounts, count: usize, team: String) {
    assert_eq!(world.team_of_players(&team).players.len(), count);
}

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
        world.team_player_answered(&name, &team).world_ranking_name,
        world_ranking_name
    );
}

#[then(expr = "the player {string} of the team {string} is answered as found at {string}")]
fn team_player_found_at(world: &mut Accounts, name: String, team: String, address: String) {
    assert_eq!(world.team_player_answered(&name, &team).address, address);
}
