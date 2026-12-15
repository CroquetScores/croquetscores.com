//! The steps of adding a player to a tournament's team, over the world of the application's
//! features about accounts and tournaments: addings sent through the mediator the application's
//! tournaments are stood up in, of the player the scenario describes, to the team it looks at, and
//! the player added and the team's players, read back from where the tournament is kept. The player
//! is described by adding players' steps, in `adding_players.rs`, as a tournament's player is, and
//! the team looked at is `team_player_requests.rs`'s. Included by the steps of each feature that
//! adds a player to a team.
use croquetscores_application::operations::tournaments::add_team_player::{
    AddTeamPlayer, TeamPlayerRequest,
};
use croquetscores_domain::tournaments::team_player::TeamPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// The player the scenario describes: Sam Someone, with no world ranking name, unless it said
    /// otherwise.
    fn team_player_to_add(&self) -> TeamPlayerRequest {
        TeamPlayerRequest {
            name: self
                .tournaments
                .player_name_said
                .clone()
                .unwrap_or_else(|| "Sam Someone".to_owned()),
            world_ranking_name: self.tournaments.player_said.world_ranking_name.clone(),
            world_ranking_player_id: self.tournaments.player_said.world_ranking_player_id.clone(),
        }
    }

    /// Adds `player` as the account written as `account`, to the team asked about.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament and has written none, looks at no team and has
    /// written none, the application's tournaments are not stood up, reading the tournament's
    /// events fails, or the mediator panics in sending the adding, as `Mediator::send` says.
    async fn add_the_team_player(&mut self, account: &str, player: TeamPlayerRequest) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let command = AddTeamPlayer::new(account, &tournament, &team, player, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.team_player_added = self.answered_or_refused(outcome);
    }

    /// The team's player the last adding answered with, as the tournament looked at has them.
    ///
    /// # Panics
    ///
    /// Where no player was added, the scenario looks at no tournament, the application's
    /// tournaments are not stood up, nothing is kept of the tournament, or no team of it has the
    /// player added.
    async fn the_team_player_added(&self) -> TeamPlayer {
        let id = self
            .tournaments
            .team_player_added
            .clone()
            .unwrap_or_else(|| panic!("No player was added: {:?}", self.failure));
        self.the_tournament()
            .await
            .teams()
            .into_iter()
            .find_map(|team| team.player_written(id.value()).cloned())
            .expect("No team has the player added.")
    }
}

// What was done before --------------------------------------------------------------------------

/// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
/// it could be. The player has no world ranking name of their own, so is known in the rankings by
/// their name: what the scenario said of the next player's is that player's alone.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the player is
/// refused, the scenario looks at no tournament and has written none, looks at no team and has
/// written none, the application's tournaments are not stood up, reading the tournament's events
/// fails, or the mediator panics in sending the adding, as `Mediator::send` says.
#[given(expr = "{string} has added the player {string} to the team")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let player = TeamPlayerRequest {
        name,
        ..TeamPlayerRequest::default()
    };
    world.add_the_team_player(account.value(), player).await;
    assert_eq!(world.failure, None, "Adding the player was refused.");
}

/// The player the scenario described, sent as the account asks and not refused.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, adding the player is
/// refused, the scenario looks at no tournament and has written none, looks at no team and has
/// written none, the application's tournaments are not stood up, reading the tournament's events
/// fails, or the mediator panics in sending the adding, as `Mediator::send` says.
#[given(expr = "{string} has added the player described to the team")]
async fn has_added_the_player_described(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let player = world.team_player_to_add();
    world.add_the_team_player(account.value(), player).await;
    assert_eq!(world.failure, None, "Adding the player was refused.");
}

// Adding ----------------------------------------------------------------------------------------

/// Adds the player the scenario describes to the team, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, looks at no team and has written none, the application's
/// tournaments are not stood up, reading the tournament's events fails, or the mediator panics in
/// sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} adds the player to the team")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let player = world.team_player_to_add();
    world.add_the_team_player(account.value(), player).await;
}

/// Adds the player the scenario describes to the team, as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament and has written
/// none, looks at no team and has written none, the application's tournaments are not stood up,
/// reading the tournament's events fails, or the mediator panics in sending the adding, as
/// `Mediator::send` says.
#[when(expr = "the reader signed in to that account adds the player to the team")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    let player = world.team_player_to_add();
    world.add_the_team_player(&account, player).await;
}

/// Adds the player the scenario describes to the team, as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament and has written none, looks at no team and has written
/// none, the application's tournaments are not stood up, reading the tournament's events fails, or
/// the mediator panics in sending the adding, as `Mediator::send` says.
#[when(
    expr = "the reader signed in to the account written as {string} adds the player to the team"
)]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    let player = world.team_player_to_add();
    world.add_the_team_player(&written, player).await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks `name` is one of the team's players.
///
/// # Panics
///
/// Where they are not, or the scenario looks at no team, the application's tournaments are not
/// stood up, or no tournament the scenario created has the team looked at, as `Accounts::the_team`
/// says.
#[then(expr = "{string} is one of the team's players")]
async fn is_one_of_its_players(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    assert!(
        team.players()
            .iter()
            .any(|player| player.name().as_str() == name),
        "{name} is not one of the team's players."
    );
}

/// Checks the last adding was answered with the id of the team's player `name`.
///
/// # Panics
///
/// Where it was refused or answered with another id, the team has no player called `name`, or the
/// scenario looks at no team, the application's tournaments are not stood up, or no tournament the
/// scenario created has the team looked at, as `Accounts::the_team` says.
#[then(expr = "it is answered with the id of the team's player {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    let found = team
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The team has no player called {name}."))
        .id()
        .clone();
    assert_eq!(world.tournaments.team_player_added, Some(found));
}

/// Checks the team player added has the world ranking name `name`.
///
/// # Panics
///
/// Where they have another or none, or no player was added, the scenario looks at no tournament,
/// nothing is kept of it, or no team of it has the player added, as
/// `Accounts::the_team_player_added` says.
#[then(expr = "the team player added has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_team_player_added()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

/// Checks the team's player `name` has the world ranking name `ranked`.
///
/// # Panics
///
/// Where they have another or none; or where the scenario looks at no tournament, nothing is kept
/// of it, or its teams have no player called `name`, or more than one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's player {string} has the world ranking name {string}")]
async fn the_teams_player_has_the_world_ranking_name(
    world: &mut Accounts,
    name: String,
    ranked: String,
) {
    let tournament = world.the_tournament().await;
    let teams = tournament.teams();
    let called: Vec<_> = teams
        .iter()
        .flat_map(|team| team.players())
        .filter(|player| player.name().as_str() == name)
        .collect();
    let [player] = called.as_slice() else {
        panic!("The teams have {} players called {name}.", called.len());
    };
    assert_eq!(
        player.world_ranking_name().map(ToString::to_string),
        Some(ranked)
    );
}

/// Checks the team player added is tied to the world ranking player whose id is `id`.
///
/// # Panics
///
/// Where they are tied to another world ranking player or to nobody, or as `the_team_player_added` says.
#[then(expr = "the team player added is tied to the world ranking player whose id is {string}")]
async fn is_tied_to(world: &mut Accounts, id: String) {
    assert_eq!(
        world
            .the_team_player_added()
            .await
            .world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks the team player added has the slug `slug`.
///
/// # Panics
///
/// Where they have another, or no player was added, the scenario looks at no tournament, nothing is
/// kept of it, or no team of it has the player added, as `Accounts::the_team_player_added` says.
#[then(expr = "the team player added has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_team_player_added().await.slug().to_string(), slug);
}

/// Checks the team's last player is `name`.
///
/// # Panics
///
/// Where another is last or it has none, or the scenario looks at no team, the application's
/// tournaments are not stood up, or no tournament the scenario created has the team looked at, as
/// `Accounts::the_team` says.
#[then(expr = "the team's last player is {string}")]
async fn last_player(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    assert_eq!(
        team.players()
            .last()
            .map(|player| player.name().as_str().to_owned()),
        Some(name)
    );
}

/// Checks the team looked at has no players.
///
/// # Panics
///
/// Where it has one, or the scenario looks at no team, the application's tournaments are not stood
/// up, or no tournament the scenario created has the team looked at, as `Accounts::the_team` says.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the team has no players")]
async fn has_no_players(world: &mut Accounts) {
    assert!(world.the_team().await.players().is_empty());
}

/// Where a page shows the rule last named: beside the player's fields.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the player")]
fn about_the_player(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["player"]);
}
