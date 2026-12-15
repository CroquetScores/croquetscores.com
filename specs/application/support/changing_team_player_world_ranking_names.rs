//! The steps of changing a team player's world ranking name, over the world of the application's
//! features about accounts and tournaments: changings sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario names, in the team it looks at, to the
//! world ranking name it said, or "Samuel Someone" where it said none; and the team's players'
//! world ranking names, read back from where the tournament is kept. What the name is to be is said
//! with the steps of changing a tournament player's, in `support/changing_world_ranking_names.rs`.
//! Included by the steps of changing a team player's world ranking name.
use croquetscores_application::operations::tournaments::change_team_player_world_ranking_name::ChangeTeamPlayerWorldRankingName;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Changes, as `account`, the world ranking name of the team's player `name` to the one the
    /// scenario said, or "Samuel Someone" where it said none.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, wrote no team and looks at
    /// none, or wrote no player and the team has none called `name`; where the tournament or the
    /// team cannot be read; or where sending the changing panics, as `Mediator::send` says.
    async fn change_the_team_player_world_ranking_name(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        let world_ranking_name = self
            .tournaments
            .world_ranking_name_said
            .clone()
            .unwrap_or_else(|| "Samuel Someone".to_owned());
        let command = ChangeTeamPlayerWorldRankingName::new(
            account,
            &tournament,
            &team,
            &player,
            &world_ranking_name,
            self.moment(),
        )
        .tied_to(self.tournaments.world_ranking_player_said.clone());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Changes, as the account at `address`, the world ranking name of the team's player `name`.
///
/// # Panics
///
/// Where the changing is refused, `address` is not an email address or no account was registered at
/// it, or changing panics, as `Accounts::change_the_team_player_world_ranking_name` says.
#[given(expr = "{string} has changed the world ranking name of the team's player {string}")]
async fn has_changed(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world
        .change_the_team_player_world_ranking_name(account.value(), &name)
        .await;
    assert_eq!(world.failure, None, "Changing it was refused.");
}

// Changing ---------------------------------------------------------------------------------------

/// Changes, as the account at `address`, the world ranking name of the team's player `name`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or changing panics,
/// as `Accounts::change_the_team_player_world_ranking_name` says.
#[when(
    expr = "the reader signed in to the account for {string} changes the world ranking name of the team's player {string}"
)]
async fn changes(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world
        .change_the_team_player_world_ranking_name(account.value(), &name)
        .await;
}

/// Changes, as the account taken hold of, the world ranking name of the team's player `name`.
///
/// # Panics
///
/// Where no account has been taken hold of, or changing panics, as
/// `Accounts::change_the_team_player_world_ranking_name` says.
#[when(
    expr = "the reader signed in to that account changes the world ranking name of the team's player {string}"
)]
async fn that_account_changes(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world
        .change_the_team_player_world_ranking_name(&account, &name)
        .await;
}

/// Changes, as the account written as `written`, the world ranking name of the team's player
/// `name`.
///
/// # Panics
///
/// Where changing panics, as `Accounts::change_the_team_player_world_ranking_name` says.
#[when(
    expr = "the reader signed in to the account written as {string} changes the world ranking name of the team's player {string}"
)]
async fn the_account_written_as_changes(world: &mut Accounts, written: String, name: String) {
    world
        .change_the_team_player_world_ranking_name(&written, &name)
        .await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks the team's player `name` is tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where they are tied to another or to nobody, or the team has no player called `name` or cannot
/// be found, as `Accounts::team_player_called` says.
#[then(
    expr = "the team's player {string} is tied to the world ranking player whose id is {string}"
)]
async fn is_tied_to(world: &mut Accounts, name: String, id: String) {
    assert_eq!(
        world
            .team_player_called(&name)
            .await
            .world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks the team's player `name` has the world ranking name `world_ranking_name`.
///
/// # Panics
///
/// Where they have another or none, or the team has no player called `name` or cannot be found,
/// as `Accounts::team_player_called` says.
#[then(expr = "the team's player {string} has the world ranking name {string}")]
async fn has_the_world_ranking_name(
    world: &mut Accounts,
    name: String,
    world_ranking_name: String,
) {
    assert_eq!(
        world
            .team_player_called(&name)
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(world_ranking_name)
    );
}

/// Where a page shows the rule last named: beside the world ranking name, the one thing changed.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the world ranking name")]
fn about_the_world_ranking_name(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["worldRankingName"]
    );
}
