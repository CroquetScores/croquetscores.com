//! The steps of listing a test's players, over the world of the application's features about
//! accounts and tournaments: listings sent through the mediator the application's tournaments are
//! stood up in, of the test the scenario names, in the tournament it asks about, and what they
//! answered, each team and each player named by what it is called. The test a request asks about
//! is found as correcting a competition finds it, in
//! `support/competitions/updating_competitions.rs`; a team by its name as every request about a
//! team finds it, in `support/tournaments/its_teams/team_requests.rs`. Included by the steps of
//! listing a test's players.
use croquetscores_application::operations::competitions::players_of_test::{
    PlayersOfTest, TeamInTest,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
    /// Lists the players of the test `test` as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the tournament looked at is kept but has no
    /// competition called `test`, no part of the application has been stood up, or the mediator
    /// panics on the listing.
    async fn list_the_test_players(&mut self, account: &str, test: &str) {
        let tournament = self.tournament_asked_about().await;
        let (test, _, _) = self.competition_to_update(test).await;
        let outcome = self
            .mediator()
            .query(PlayersOfTest {
                account: account.to_owned(),
                tournament,
                test,
            })
            .await;
        self.tournaments.test_players_listed = self.answered_or_refused(outcome);
    }

    /// The teams answered, once listing was not refused: a step reading them from a refused
    /// listing would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn teams_of_the_test_answered(&self) -> &[TeamInTest] {
        self.tournaments
            .test_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the test's players was refused: {:?}", self.failure))
    }

    /// The test's team called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no team called `name` was
    /// answered.
    fn test_team_answered(&self, name: &str) -> &TeamInTest {
        self.teams_of_the_test_answered()
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    /// Whether the test's team `team` is answered with the player `name`.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no team called `team` was
    /// answered.
    fn test_team_has_player(&self, team: &str, name: &str) -> bool {
        self.test_team_answered(team)
            .players
            .iter()
            .any(|player| player.name == name)
    }
}

// Listing ----------------------------------------------------------------------------------------

/// Lists the players of the test `test` as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario looks at no tournament, the
/// tournament looked at is kept but has no competition called `test`, no part of the application
/// has been stood up, or the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the players of the test {string}"
)]
async fn lists(world: &mut Accounts, address: String, test: String) {
    let account = world.account_id_for(&address);
    world.list_the_test_players(account.value(), &test).await;
}

/// Lists the players of the test `test` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament, the tournament
/// looked at is kept but has no competition called `test`, no part of the application has been
/// stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the players of the test {string}")]
async fn that_account_lists(world: &mut Accounts, test: String) {
    let account = world.account_held();
    world.list_the_test_players(&account, &test).await;
}

/// Lists the players of the test `test` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, the tournament looked at is kept but has no
/// competition called `test`, no part of the application has been stood up, or the mediator panics
/// on the listing.
#[when(
    expr = "the reader signed in to the account written as {string} lists the players of the test {string}"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String, test: String) {
    world.list_the_test_players(&written, &test).await;
}

// The teams answered -----------------------------------------------------------------------------

/// Checks the team answered in the place `ordinal` says is `name`.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, or another team, or none, is answered in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the test answered is {string}")]
fn team_answered_in_place(world: &mut Accounts, ordinal: String, name: String) {
    let team = world
        .teams_of_the_test_answered()
        .get(round_index(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} team was answered."));
    assert_eq!(team.name, name);
}

/// Checks the test's team `name` is answered with its id.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `name`, nothing has been listed yet,
/// listing was refused, the team `name` is not answered, or it is answered with another id.
#[then(expr = "the test's team {string} is answered with its id")]
async fn team_answered_with_its_id(world: &mut Accounts, name: String) {
    let id = world.team_id_called(&name).await;
    assert_eq!(world.test_team_answered(&name).id, id);
}

/// Checks the test's team `name` is answered known for short as `short_name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, the team `name` is not answered, or it
/// is answered known for short as something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test's team {string} is answered known for short as {string}")]
fn team_answered_known_for_short_as(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.test_team_answered(&name).short_name, short_name);
}

/// Checks the test's team `name` is not answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test's team {string} is not answered")]
fn team_not_answered(world: &mut Accounts, name: String) {
    assert!(
        world
            .teams_of_the_test_answered()
            .iter()
            .all(|team| team.name != name),
        "{name} was answered."
    );
}

// Their players ----------------------------------------------------------------------------------

/// Checks the test's team `team` is answered with the player `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, the team `team` is not answered, or it
/// is answered without that player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test's team {string} is answered with the player {string}")]
fn team_answered_with_the_player(world: &mut Accounts, team: String, name: String) {
    assert!(
        world.test_team_has_player(&team, &name),
        "{team} was not answered with {name}."
    );
}

/// Checks the test's team `team` is not answered with the player `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, the team `team` is not answered, or it
/// is answered with that player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test's team {string} is not answered with the player {string}")]
fn team_not_answered_with_the_player(world: &mut Accounts, team: String, name: String) {
    assert!(
        !world.test_team_has_player(&team, &name),
        "{team} was answered with {name}."
    );
}

/// Checks the test's team `team` is answered with the id of its player `name`.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `team`, that team has no player
/// called `name`, nothing has been listed yet, listing was refused, the team `team` is not
/// answered, or it is answered without that player, or with them under another id.
#[then(expr = "the test's team {string} is answered with the id of its player {string}")]
async fn team_answered_with_the_players_id(world: &mut Accounts, team: String, name: String) {
    let kept = world
        .team_called(&team)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {team}."));
    let id = kept
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{team} has no player called {name}."))
        .id()
        .to_string();
    let answered = world
        .test_team_answered(&team)
        .players
        .iter()
        .find(|player| player.name == name)
        .unwrap_or_else(|| panic!("{team} was not answered with {name}."));
    assert_eq!(answered.id, id);
}

/// Checks the player of the test's team `team` answered in the place `ordinal` says is `name`.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, the team `team` is not answered, or it is answered with another player, or none, in
/// that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the test's team {string} answered is {string}")]
fn player_answered_in_place(world: &mut Accounts, ordinal: String, team: String, name: String) {
    let player = world
        .test_team_answered(&team)
        .players
        .get(round_index(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} player of {team} was answered."));
    assert_eq!(player.name, name);
}
