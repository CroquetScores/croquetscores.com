//! The steps of correcting a player in a tournament's team, over the world of the application's
//! features about accounts and tournaments: updates sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario names, in the team it looks at, saying
//! the player again as they are but for what the scenario says the update changes, and the player
//! updated, read back from where the tournament is kept. Included by the steps of correcting a
//! team's player, and of each feature that needs one corrected.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::its_teams::add_team_player::TeamPlayerRequest;
use croquetscores_application::operations::tournaments::its_teams::update_team_player::UpdateTeamPlayer;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerId};
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Said};

impl Accounts {
    /// The player called `name` as they are, with what the scenario says the update changes. Where
    /// the player asked about is written as the scenario says, the team has no such player, so they
    /// are said as the update says, and as the name the scenario gave otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no player asked about and looks at no team, the application's
    /// tournaments are not stood up or cannot be read, no tournament the scenario created has the
    /// team looked at, or the team has no player called `name`.
    async fn team_player_update_of(&self, name: &str) -> TeamPlayerRequest {
        let found = if self.tournaments.team_player_written_as.is_some() {
            None
        } else {
            Some(self.team_player_called(name).await)
        };
        let said = &self.tournaments.team_player_update;
        TeamPlayerRequest {
            name: said.name.clone().unwrap_or_else(|| {
                found
                    .as_ref()
                    .map_or_else(|| name.to_owned(), |player| player.name().to_string())
            }),
            world_ranking_name: said.world_ranking_name.clone().or_if_unsaid(|| {
                found
                    .as_ref()
                    .and_then(|player| player.world_ranking_name().map(ToString::to_string))
            }),
            // Said only where the scenario says it, as a dialog sends it only where it was
            // chosen.
            world_ranking_player_id: said.world_ranking_player_id.clone(),
        }
    }

    /// Sends an update of the team's player `name` from the account written as `account`, noting
    /// the player updated where it was not refused.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament or no team and wrote none, the team has no player called
    /// `name`, as `team_player_update_of` says, or the mediator panics on the update.
    async fn update_the_team_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        let details = self.team_player_update_of(name).await;
        let command =
            UpdateTeamPlayer::new(account, &tournament, &team, &player, details, self.moment());
        let outcome = self.mediator().send(command).await;
        // Only an update that was not refused has a player updated to read back.
        self.tournaments.team_player_updated = self
            .answered_or_refused(outcome)
            .and_then(|()| TeamPlayerId::from_str(&player).ok());
    }

    /// The team's player the last update updated, read back from where the tournament is kept.
    ///
    /// # Panics
    ///
    /// Where no update was sent or the last was refused, the scenario looks at no team or no
    /// tournament it created has it, or the team does not have the player updated.
    async fn the_team_player_updated(&self) -> TeamPlayer {
        let id = self
            .tournaments
            .team_player_updated
            .clone()
            .unwrap_or_else(|| panic!("No player was updated: {:?}", self.failure));
        self.the_team()
            .await
            .player_written(id.value())
            .cloned()
            .expect("The team does not have the player updated.")
    }
}

// What the next update is to change --------------------------------------------------------------

#[given(expr = "the update calls the team player {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.team_player_update.name = Some(name);
}

#[given(expr = "the update gives the team player the world ranking name {string}")]
fn update_gives_world_ranking_name(world: &mut Accounts, name: String) {
    world.tournaments.team_player_update.world_ranking_name = Said::Value(name);
}

#[given(expr = "the update gives the team player no world ranking name")]
fn update_gives_no_world_ranking_name(world: &mut Accounts) {
    world.tournaments.team_player_update.world_ranking_name = Said::Nothing;
}

// Updating ---------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Updates the team's player `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_team_player` says.
#[given(expr = "{string} has updated the team's player {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team_player(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Updating the team's player was refused."
    );
}

/// Updates the team's player `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_team_player` says.
#[when(
    expr = "the reader signed in to the account for {string} updates the team's player {string}"
)]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team_player(account.value(), &name).await;
}

/// Updates the team's player `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as
/// `update_the_team_player` says.
#[when(expr = "the reader signed in to that account updates the team's player {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_team_player(&account, &name).await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks what the team's player updated is called.
///
/// # Panics
///
/// Where they are called something else, or no player was updated, as `the_team_player_updated`
/// says.
#[then(expr = "the team player updated is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_team_player_updated().await.name().as_str(), name);
}

/// Checks the world ranking name of the team's player updated.
///
/// # Panics
///
/// Where they have another world ranking name or none, or no player was updated, as
/// `the_team_player_updated` says.
#[then(expr = "the team player updated has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_team_player_updated()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

/// Checks the team's player updated is tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where they are tied to another world ranking player or to nobody, or as `the_team_player_updated` says.
#[then(expr = "the team player updated is tied to the world ranking player whose id is {string}")]
async fn is_tied_to(world: &mut Accounts, id: String) {
    assert_eq!(
        world
            .the_team_player_updated()
            .await
            .world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks the slug of the team's player updated.
///
/// # Panics
///
/// Where they have another slug, or no player was updated, as `the_team_player_updated` says.
#[then(expr = "the team player updated has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(
        world.the_team_player_updated().await.slug().to_string(),
        slug
    );
}

/// Where a page shows the rule last named: beside the player's fields, which an update calls their
/// details.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about fields other than the player's
/// details.
#[then(expr = "that rule is about the player's details")]
fn about_the_details(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["details"]
    );
}
