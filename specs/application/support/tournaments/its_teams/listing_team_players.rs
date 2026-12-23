//! The steps of listing the players of a tournament's team, over the world of the application's
//! features about accounts and tournaments: listings sent through the mediator the application's
//! tournaments are stood up in, of the team the scenario looks at, and what they answered, each
//! player named by what they are called. Included by the steps of listing a team's players.
use croquetscores_application::operations::tournaments::its_teams::players_of_team::{
    ListedTeamPlayer, PlayersOfTeam,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Lists the players of the team asked about as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario asks about no tournament, neither wrote the team asked about nor looks at
    /// one, no part of the application has been stood up, or the mediator panics on the listing.
    async fn list_the_team_players(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let outcome = self
            .mediator()
            .query(PlayersOfTeam {
                account: account.to_owned(),
                tournament,
                team,
            })
            .await;
        self.tournaments.team_players_listed = self.answered_or_refused(outcome);
    }

    /// The team's players answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn team_players_answered(&self) -> &[ListedTeamPlayer] {
        self.tournaments
            .team_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the team's players was refused: {:?}", self.failure))
    }

    /// The team player called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no player called `name` was
    /// answered.
    fn team_player_answered(&self, name: &str) -> &ListedTeamPlayer {
        self.team_players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }
}

// Listing ---------------------------------------------------------------------------------------

/// Lists the team's players as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario asks about no tournament, neither
/// wrote the team asked about nor looks at one, no part of the application has been stood up, or
/// the mediator panics on the listing.
#[when(expr = "the reader signed in to the account for {string} lists the team's players")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_team_players(account.value()).await;
}

/// Lists the team's players as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario asks about no tournament, neither wrote
/// the team asked about nor looks at one, no part of the application has been stood up, or the
/// mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the team's players")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_team_players(&account).await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks no team players are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any player is answered.
#[then(expr = "no team players are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.team_players_answered(), &[]);
}

/// Checks how many team players are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} team players are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_players_answered().len(), count);
}

/// Checks the team player `name` is answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.team_player_answered(&name);
}

/// Checks the team player `name` is not answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(
        world
            .team_players_answered()
            .iter()
            .all(|player| player.name != name),
        "{name} was answered."
    );
}

/// Checks the first team player answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another player, or none, is answered
/// first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first team player answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .team_players_answered()
            .first()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the last team player answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another player, or none, is answered
/// last.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last team player answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .team_players_answered()
            .last()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks `name` is answered with their id in the team looked at.
///
/// # Panics
///
/// Where the scenario looks at no team, no tournament it created has that team, the team has no
/// player called `name`, nothing has been listed yet, listing was refused, `name` is not answered,
/// or they are answered with another id.
#[then(expr = "the team player {string} is answered with their id")]
async fn answered_with_their_id(world: &mut Accounts, name: String) {
    let id = world.team_player_called(&name).await.id().to_string();
    assert_eq!(world.team_player_answered(&name).id, id);
}

/// Checks `name` is answered with the world ranking name `ranked_as`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered with another world ranking name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered with the world ranking name {string}")]
fn answered_with_the_world_ranking_name(world: &mut Accounts, name: String, ranked_as: String) {
    assert_eq!(
        world.team_player_answered(&name).world_ranking_name,
        Some(ranked_as)
    );
}

/// Checks `name` is answered as archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.team_player_answered(&name).archived);
}

/// Checks `name` is answered as not archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.team_player_answered(&name).archived);
}

/// Checks `name` is answered as having played.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as not having played.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered as having played")]
fn answered_having_played(world: &mut Accounts, name: String) {
    assert!(world.team_player_answered(&name).has_played);
}

/// Checks `name` is answered as not having played.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as having played.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team player {string} is answered as not having played")]
fn answered_not_having_played(world: &mut Accounts, name: String) {
    assert!(!world.team_player_answered(&name).has_played);
}
