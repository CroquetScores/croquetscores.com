// The steps of listing a test's players, over the world of the application's features about
// accounts and tournaments: listings sent through the mediator the application's tournaments are
// stood up in, of the test the scenario names, in the tournament it asks about, and what they
// answered, each team and each player named by what it is called. The test a request asks about
// is found as correcting a competition finds it, in support/updating_competitions.rs; a team by
// its name as every request about a team finds it, in support/team_requests.rs. Included by the
// steps of listing a test's players.
use croquetscores_application::operations::competitions::players_of_test::{
    PlayersOfTest, TeamInTest,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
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

    // The teams answered, once listing was not refused: a step reading them from a refused
    // listing would say there are none when the truth is that nobody was told.
    fn test_teams_answered(&self) -> &[TeamInTest] {
        self.tournaments
            .test_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the test's players was refused: {:?}", self.failure))
    }

    fn test_team_answered(&self, name: &str) -> &TeamInTest {
        self.test_teams_answered()
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    fn test_team_has_player(&self, team: &str, name: &str) -> bool {
        self.test_team_answered(team)
            .players
            .iter()
            .any(|player| player.name == name)
    }
}

// Listing ----------------------------------------------------------------------------------------

#[when(
    expr = "the reader signed in to the account for {string} lists the players of the test {string}"
)]
async fn lists(world: &mut Accounts, address: String, test: String) {
    let account = world.account_id_for(&address);
    world.list_the_test_players(account.value(), &test).await;
}

#[when(expr = "the reader signed in to that account lists the players of the test {string}")]
async fn that_account_lists(world: &mut Accounts, test: String) {
    let account = world.account_held();
    world.list_the_test_players(&account, &test).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} lists the players of the test {string}"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String, test: String) {
    world.list_the_test_players(&written, &test).await;
}

// The teams answered -----------------------------------------------------------------------------

#[then(expr = "the {word} team of the test answered is {string}")]
fn team_answered_in_place(world: &mut Accounts, ordinal: String, name: String) {
    let team = world
        .test_teams_answered()
        .get(round_index(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} team was answered."));
    assert_eq!(team.name, name);
}

#[then(expr = "the test's team {string} is answered with its id")]
async fn team_answered_with_its_id(world: &mut Accounts, name: String) {
    let id = world.team_id_called(&name).await;
    assert_eq!(world.test_team_answered(&name).id, id);
}

#[then(expr = "the test's team {string} is answered known for short as {string}")]
fn team_answered_known_for_short_as(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.test_team_answered(&name).short_name, short_name);
}

#[then(expr = "the test's team {string} is not answered")]
fn team_not_answered(world: &mut Accounts, name: String) {
    assert!(
        world
            .test_teams_answered()
            .iter()
            .all(|team| team.name != name),
        "{name} was answered."
    );
}

// Their players ----------------------------------------------------------------------------------

#[then(expr = "the test's team {string} is answered with the player {string}")]
fn team_answered_with_the_player(world: &mut Accounts, team: String, name: String) {
    assert!(
        world.test_team_has_player(&team, &name),
        "{team} was not answered with {name}."
    );
}

#[then(expr = "the test's team {string} is not answered with the player {string}")]
fn team_not_answered_with_the_player(world: &mut Accounts, team: String, name: String) {
    assert!(
        !world.test_team_has_player(&team, &name),
        "{team} was answered with {name}."
    );
}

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

#[then(expr = "the {word} player of the test's team {string} answered is {string}")]
fn player_answered_in_place(world: &mut Accounts, ordinal: String, team: String, name: String) {
    let player = world
        .test_team_answered(&team)
        .players
        .get(round_index(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} player of {team} was answered."));
    assert_eq!(player.name, name);
}
