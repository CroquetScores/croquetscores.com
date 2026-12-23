//! The steps of asking for the players of a competition for apps, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, by the ids of the tournament and the competition
//! looked at, with nobody signed in, and what they told, each player found by their place in the
//! list or by their name. Included by the steps of asking for the players of a competition for
//! apps.
use croquetscores_application::operations::tournaments::for_apps::players_for_apps::{
    PlayerForApps, PlayersForApps, PlayersToTell,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the players of the competition `competition` of the tournament `tournament`, as an
    /// app on croquetscores.com does, and keeps what was told.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_players_for_apps(&mut self, tournament: &str, competition: &str) {
        let outcome = self
            .mediator()
            .query(PlayersForApps {
                website: "croquetscores.com".to_owned(),
                tournament: tournament.to_owned(),
                competition: competition.to_owned(),
            })
            .await;
        self.tournaments.players_for_apps = self.answered_or_refused(outcome);
    }

    /// The competition looked at, as its id is written, whose players are asked for.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no competition.
    fn competition_whose_players_are_asked(&self) -> String {
        self.tournaments
            .competition_looking
            .as_ref()
            .expect("The scenario looks at no competition.")
            .value()
            .to_owned()
    }

    /// The players told.
    ///
    /// # Panics
    ///
    /// Where nothing was told, the players not having been asked for or the asking having been
    /// refused.
    fn players_told(&self) -> &PlayersToTell {
        self.tournaments
            .players_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was told: {:?}", self.failure))
    }

    /// The player or bye told in the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is no place in a list or nobody is told there, or where nothing was told.
    fn player_told_in(&self, ordinal: &str) -> &PlayerForApps {
        self.players_told()
            .players
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} player is told."))
    }

    /// The player told as `name`.
    ///
    /// # Panics
    ///
    /// Where nobody is told as `name`, or where nothing was told.
    fn player_told_as(&self, name: &str) -> &PlayerForApps {
        self.players_told()
            .players
            .iter()
            .find(|player| player.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("No player is told as {name}."))
    }

    /// The one bye told.
    ///
    /// # Panics
    ///
    /// Where no bye is told, or more than one, or where nothing was told.
    fn bye_told(&self) -> &PlayerForApps {
        let byes: Vec<&PlayerForApps> = self
            .players_told()
            .players
            .iter()
            .filter(|player| player.bye)
            .collect();
        match byes.as_slice() {
            [bye] => bye,
            _ => panic!("{} byes are told, not one.", byes.len()),
        }
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the players of the competition looked at.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the asking could not be sent, as
/// `Accounts::ask_for_players_for_apps` says.
#[when(expr = "an app asks for the players of the competition")]
async fn asks(world: &mut Accounts) {
    let tournament = world.tournament_looked_at();
    let competition = world.competition_whose_players_are_asked();
    world
        .ask_for_players_for_apps(tournament.value(), &competition)
        .await;
}

/// Asks for the players of a competition the tournament looked at does not have.
///
/// # Panics
///
/// Where the scenario looks at no tournament, or the asking could not be sent, as
/// `Accounts::ask_for_players_for_apps` says.
#[when(expr = "an app asks for the players of a competition the tournament does not have")]
async fn asks_for_none(world: &mut Accounts) {
    let tournament = world.tournament_looked_at();
    let competition = CompetitionId::mint().value().to_owned();
    world
        .ask_for_players_for_apps(tournament.value(), &competition)
        .await;
}

/// Asks for the players of a competition of a tournament there is not.
///
/// # Panics
///
/// Where the asking could not be sent, as `Accounts::ask_for_players_for_apps` says.
#[when(expr = "an app asks for the players of a competition of a tournament there is not")]
async fn asks_of_no_tournament(world: &mut Accounts) {
    let tournament = TournamentId::mint().value().to_owned();
    let competition = CompetitionId::mint().value().to_owned();
    world
        .ask_for_players_for_apps(&tournament, &competition)
        .await;
}

// What was told -----------------------------------------------------------------------------------

/// Checks that `count` players and byes are told.
///
/// # Panics
///
/// Where another number is told, or where nothing was told.
#[then(expr = "{int} players are told")]
fn players_are_told(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_told().players.len(), count);
}

/// Checks that the player told in the place `ordinal` is called `name`.
///
/// # Panics
///
/// Where somebody else or a bye is told there, or nobody, or where nothing was told.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player told is {string}")]
fn player_told_is(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.player_told_in(&ordinal).name.as_deref(),
        Some(name.as_str())
    );
}

/// Checks that a bye is told in the place `ordinal`.
///
/// # Panics
///
/// Where a player is told there, or nobody, or where nothing was told.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player told is a bye")]
fn bye_told_is(world: &mut Accounts, ordinal: String) {
    assert!(world.player_told_in(&ordinal).bye);
}

/// Checks that the player told as `name` is told with the place `expected`.
///
/// # Panics
///
/// Where they are told with another, or nobody is told as `name`, or where nothing was told.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player told as {string} has the place {int}")]
fn player_told_has_the_place(world: &mut Accounts, name: String, expected: u32) {
    assert_eq!(world.player_told_as(&name).place, expected);
}

/// Checks that the player told as `name` is told by the id the tournament keeps `player` by.
///
/// # Panics
///
/// Where they are told by another, or by none, the tournament looked at has no player called
/// `player`, nobody is told as `name`, or where nothing was told.
#[then(expr = "the player told as {string} is told by the id of {string}")]
async fn player_told_by_id(world: &mut Accounts, name: String, player: String) {
    let tournament = world.the_tournament().await;
    let id = tournament
        .players()
        .into_iter()
        .find(|each| each.name().as_str() == player)
        .unwrap_or_else(|| panic!("The tournament has no player {player}."))
        .id()
        .value()
        .to_owned();
    assert_eq!(
        world.player_told_as(&name).tournament_player_id.as_deref(),
        Some(id.as_str())
    );
}

/// Checks that the player told as `name` is told as having withdrawn.
///
/// # Panics
///
/// Where they are told as playing, nobody is told as `name`, or where nothing was told.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player told as {string} has withdrawn")]
fn player_told_has_withdrawn(world: &mut Accounts, name: String) {
    assert!(world.player_told_as(&name).withdrawn);
}

/// Checks that the bye told is told with the order `order`.
///
/// # Panics
///
/// Where it is told with another, or no bye or more than one is told, or where nothing was told.
#[then(expr = "the bye told has the order {int}")]
fn bye_told_has_the_order(world: &mut Accounts, order: i64) {
    assert_eq!(world.bye_told().order, order);
}

/// Checks that the bye told is told with no name.
///
/// # Panics
///
/// Where it is told with one, or no bye or more than one is told, or where nothing was told.
#[then(expr = "the bye told has no name")]
fn bye_told_has_no_name(world: &mut Accounts) {
    assert_eq!(world.bye_told().name, None);
}
