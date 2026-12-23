//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`:
//! finding the players to anonymise, and anonymising those found.

use crate::accounts::Accounts;
use croquetscores_application::operations::tournaments::anonymising::anonymise_players::ChosenPlayer;
use croquetscores_application::operations::tournaments::anonymising::players_to_anonymise::{
    PlayerToAnonymise, PlayersToAnonymise, PlayersToAnonymiseFound,
};
use cucumber::{given, then, when};

use super::chosen::team_player_is_anonymised;

impl Accounts {
    /// Searches for the players to anonymise by `text`, as the account registered for `address`.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, or no part of the application has been stood
    /// up.
    async fn search_to_anonymise(&mut self, address: &str, text: String) {
        let account = self.account_id_for(address);
        self.tournaments.searched_for.clone_from(&text);
        let outcome = self
            .mediator()
            .query(PlayersToAnonymise {
                account: account.value().to_owned(),
                text,
            })
            .await;
        self.tournaments.to_anonymise = self.answered_or_refused(outcome);
    }

    /// What the last search for players to anonymise answered.
    ///
    /// # Panics
    ///
    /// Where none was answered.
    pub(super) fn found_to_anonymise(&self) -> &PlayersToAnonymiseFound {
        self.tournaments
            .to_anonymise
            .as_ref()
            .expect("the players to anonymise were found")
    }

    /// The player found to anonymise called `name`, as their tournament has it.
    ///
    /// # Panics
    ///
    /// Where none was found, or none is called `name`.
    pub(super) fn found_called(&self, name: &str) -> &PlayerToAnonymise {
        let found = &self.found_to_anonymise().players;
        found
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not found: {found:?}"))
    }

    /// The first player found to anonymise.
    ///
    /// # Panics
    ///
    /// Where none was found.
    fn first_found(&self) -> &PlayerToAnonymise {
        self.found_to_anonymise()
            .players
            .first()
            .expect("a player was found")
    }
}

#[when(
    expr = "the reader signed in to the account for {string} searches for players to anonymise called {string}"
)]
async fn searches_to_anonymise(world: &mut Accounts, address: String, text: String) {
    world.search_to_anonymise(&address, text).await;
}

/// Searches for the players to anonymise, and expects it answered.
///
/// # Panics
///
/// Where it was refused, or as `search_to_anonymise` says.
#[given(
    expr = "the reader signed in to the account for {string} has searched for players to anonymise called {string}"
)]
async fn has_searched_to_anonymise(world: &mut Accounts, address: String, text: String) {
    world.search_to_anonymise(&address, text).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is found to anonymise")]
pub(super) fn found_to_anonymise(world: &mut Accounts, name: String) {
    world.found_called(&name);
}

/// Checks no player called `name` was found to anonymise.
///
/// # Panics
///
/// Where one was, or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no player {string} is found to anonymise")]
fn not_found_to_anonymise(world: &mut Accounts, name: String) {
    let found = &world.found_to_anonymise().players;
    assert!(
        found.iter().all(|player| player.name != name),
        "{name} was found."
    );
}

/// Checks how many players were found to anonymise.
///
/// # Panics
///
/// Where another number were, or nothing was answered.
#[then(regex = r"^(\d+) players? (?:is|are) found to anonymise$")]
fn so_many_found_to_anonymise(world: &mut Accounts, count: usize) {
    assert_eq!(world.found_to_anonymise().players.len(), count);
}

/// Checks the player found to anonymise called `name` is of the tournament `tournament`.
///
/// # Panics
///
/// Where they are of another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of the tournament {string}")]
fn found_of_tournament(world: &mut Accounts, name: String, tournament: String) {
    assert_eq!(world.found_called(&name).tournament, tournament);
}

/// Checks the tournament of the player found to anonymise called `name` starts on `day`.
///
/// # Panics
///
/// Where it starts on another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of a tournament that starts on {string}")]
fn found_starting(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.found_called(&name).starts, day);
}

/// Checks the tournament of the player found to anonymise called `name` is on `website`.
///
/// # Panics
///
/// Where it is on another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of a tournament on {string}")]
fn found_on_website(world: &mut Accounts, name: String, website: String) {
    assert_eq!(world.found_called(&name).website, website);
}

/// Checks the player found to anonymise called `name` played for the team `team`.
///
/// # Panics
///
/// Where they played for another, or for none, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of the team {string}")]
fn found_of_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(
        world.found_called(&name).team.as_deref(),
        Some(team.as_str())
    );
}

/// Checks whether the player found to anonymise called `name` is said to be archived.
///
/// # Panics
///
/// Where it is said otherwise, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" found to anonymise is (not )?said to be archived$"#)]
fn found_archived(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.found_called(&name).archived, not.is_empty());
}

/// Checks the first player found to anonymise is called `name`.
///
/// # Panics
///
/// Where they are called otherwise, or nobody was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player found to anonymise is {string}")]
fn first_found_is(world: &mut Accounts, name: String) {
    assert_eq!(world.first_found().name, name);
}

/// Checks the first player found to anonymise is of the tournament `tournament`.
///
/// # Panics
///
/// Where they are of another, or nobody was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player found to anonymise is of the tournament {string}")]
fn first_found_of(world: &mut Accounts, tournament: String) {
    assert_eq!(world.first_found().tournament, tournament);
}

/// Checks whether the search for players to anonymise said there are more.
///
/// # Panics
///
/// Where it said otherwise, or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the search for players to anonymise (said|did not say) there are more$")]
fn more_to_anonymise(world: &mut Accounts, said: String) {
    assert_eq!(world.found_to_anonymise().more, said == "said");
}

impl Accounts {
    /// Chooses every player the last search found to anonymise, as it found them, and anonymises
    /// them as the account registered for `address`.
    ///
    /// # Panics
    ///
    /// Where nothing was found, or as `anonymise_the_chosen` says.
    async fn anonymise_the_found(&mut self, address: &str) {
        let found: Vec<(String, ChosenPlayer)> = self
            .found_to_anonymise()
            .players
            .iter()
            .map(|player| {
                (
                    player.name.clone(),
                    ChosenPlayer {
                        tournament: player.tournament_id.clone(),
                        team: player.team_id.clone(),
                        player: player.player_id.clone(),
                        side: player.side.map(|side| side.as_str().to_owned()),
                    },
                )
            })
            .collect();
        self.tournaments.players_chosen.extend(found);
        self.anonymise_the_chosen(address).await;
    }
}

#[when(expr = "the reader signed in to the account for {string} anonymises the players found")]
async fn anonymises_found(world: &mut Accounts, address: String) {
    world.anonymise_the_found(&address).await;
}

/// Anonymises the players found, and expects it done.
///
/// # Panics
///
/// Where it was refused, or as `anonymise_the_found` says.
#[given(expr = "the reader signed in to the account for {string} has anonymised the players found")]
async fn has_anonymised_found(world: &mut Accounts, address: String) {
    world.anonymise_the_found(&address).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

/// Checks the player of the team `team` chosen as `name` is anonymised.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_in` say.
#[then(expr = "the player {string} of the team {string} of {string} is anonymised")]
async fn of_team_is_anonymised(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    team_player_is_anonymised(world, name, team, tournament).await;
}
