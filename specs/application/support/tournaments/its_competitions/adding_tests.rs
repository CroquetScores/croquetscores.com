//! The steps of adding a test to a tournament played by teams, over the world of the application's
//! features about accounts and tournaments: addings sent through the mediator the application's
//! tournaments are stood up in, to the tournament the scenario looks at, of the test it describes:
//! between Australia and England, starting and finishing on 3 October 2026, expected to have 1
//! match, each the best of 1, in no group, and played and counted as the tournament decides, unless
//! it said otherwise; and what the test added is, read from the tournament. What every feature
//! about adding a competition reads besides is in `support/competitions/adding_competitions.rs`.
//! Included by the steps of adding a test.
use croquetscores_application::operations::tournaments::its_competitions::add_test::AddTest;
use croquetscores_application::operations::tournaments::its_competitions::test_operations::TestRequest;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::CompetitionShape;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Said};
use crate::adding_competitions::about;

impl Accounts {
    /// The team called `name`, as its id is written.
    ///
    /// # Panics
    ///
    /// Where no tournament the scenario created has a team called `name`, or the application's
    /// tournaments are not stood up or cannot be read.
    pub(crate) async fn team_id_called(&self, name: &str) -> String {
        self.team_called(name)
            .await
            .unwrap_or_else(|| panic!("No tournament has a team called {name}."))
            .id()
            .to_string()
    }

    // Taken, not read, so that what a scenario says of the next test is not said of every one
    // after it. Its expected matches and best-of are said as a test given to the tournament through
    // the domain is, in support/ports/tournaments/asking_games.rs.
    /// The test the scenario describes, as an adding asks for it.
    ///
    /// # Panics
    ///
    /// Where the scenario said no first or second team and no tournament it created has Australia
    /// or England, or the application's tournaments are not stood up or cannot be read.
    async fn test_to_add(&mut self) -> TestRequest {
        let said = std::mem::take(&mut self.tournaments.test_said);
        let first_team = match said.first_team {
            Said::Unsaid => Some(self.team_id_called("Australia").await),
            Said::Nothing => None,
            Said::Value(team) => Some(team),
        };
        let second_team = match said.second_team {
            Said::Unsaid => Some(self.team_id_called("England").await),
            Said::Nothing => None,
            Said::Value(team) => Some(team),
        };
        let rules = std::mem::take(&mut self.tournaments.competition_said.rules);
        TestRequest {
            first_team,
            second_team,
            starts: said.starts.unwrap_or_else(|| "2026-10-03".to_owned()),
            finishes: said.finishes.unwrap_or_else(|| "2026-10-03".to_owned()),
            expected_matches: self.tournaments.test_expected_matches.take().unwrap_or(1.0),
            best_of: self.tournaments.test_best_of.take().unwrap_or(1.0),
            group: said.group,
            rules,
        }
    }

    /// Sends the adding of the test the scenario describes, as the account written as `account`,
    /// and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote the tournament's id nor looks at a tournament, it said no
    /// team for the test and no tournament it created has Australia or England, the application's
    /// tournaments are not stood up or cannot be read, or no
    /// part of the application has been stood up or the adding panics in the mediator, as
    /// `Mediator::send` says.
    async fn add_the_test(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let test = self.test_to_add().await;
        let command = AddTest::new(account, &tournament, test, self.moment());
        let outcome = self.mediator().send(command).await;
        self.tournaments.competition_added = self.answered_or_refused(outcome);
    }

    /// What the test `name` of the tournament looked at is besides a competition.
    ///
    /// # Panics
    ///
    /// Where the tournament looked at has no competition called `name`, it is not a test, or the
    /// application's tournaments are not stood up or cannot be read.
    async fn test_called(&self, name: &str) -> CompetitionShape {
        let shape = self.competition_called(name).await.shape;
        assert!(
            matches!(shape, CompetitionShape::Test { .. }),
            "{name} is not a test."
        );
        shape
    }
}

// What the next test is to be ---------------------------------------------------------------------

/// Notes the team called `name` as the next test's first.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `name`, or the application's
/// tournaments are not stood up or cannot be read.
#[given(expr = "the test's first team is to be {string}")]
async fn first_team(world: &mut Accounts, name: String) {
    let team = world.team_id_called(&name).await;
    world.tournaments.test_said.first_team = Said::Value(team);
}

/// Notes the team called `name` as the next test's second.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `name`, or the application's
/// tournaments are not stood up or cannot be read.
#[given(expr = "the test's second team is to be {string}")]
async fn second_team(world: &mut Accounts, name: String) {
    let team = world.team_id_called(&name).await;
    world.tournaments.test_said.second_team = Said::Value(team);
}

/// Notes the team called `name` as the next test's second, its id written with spaces about it.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `name`, or the application's
/// tournaments are not stood up or cannot be read.
#[given(expr = "the test's second team is to be {string} with spaces about its id")]
async fn second_team_spaced(world: &mut Accounts, name: String) {
    let team = world.team_id_called(&name).await;
    world.tournaments.test_said.second_team = Said::Value(format!(" {team} "));
}

/// A team's id of the right kind, which no tournament has.
#[given(expr = "the test's second team is to be one the tournament does not have")]
fn second_team_not_had(world: &mut Accounts) {
    world.tournaments.test_said.second_team = Said::Value(TeamId::mint().to_string());
}

#[given(expr = "the test's second team is to be written as {string}")]
fn second_team_written_as(world: &mut Accounts, written: String) {
    world.tournaments.test_said.second_team = Said::Value(written);
}

#[given(expr = "the test is to have no first team")]
fn no_first_team(world: &mut Accounts) {
    world.tournaments.test_said.first_team = Said::Nothing;
}

#[given(expr = "the test is to have no second team")]
fn no_second_team(world: &mut Accounts) {
    world.tournaments.test_said.second_team = Said::Nothing;
}

#[given(expr = "the test is to start on {string}")]
fn to_start(world: &mut Accounts, day: String) {
    world.tournaments.test_said.starts = Some(day);
}

#[given(expr = "the test is to finish on {string}")]
fn to_finish(world: &mut Accounts, day: String) {
    world.tournaments.test_said.finishes = Some(day);
}

#[given(expr = "the test is to be in the group {string}")]
fn in_group(world: &mut Accounts, group: String) {
    world.tournaments.test_said.group = Some(group);
}

#[given(expr = "the test is to be in a group of {int} characters")]
fn in_group_of(world: &mut Accounts, length: usize) {
    world.tournaments.test_said.group = Some("g".repeat(length));
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Adds the test as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the adding could not
/// be sent, as `Accounts::add_the_test` says, or it was refused.
#[given(expr = "{string} has added the test")]
async fn has_added(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.add_the_test(account.value()).await;
    assert_eq!(world.failure, None, "Adding the test was refused.");
}

/// Adds `count` tests to the tournament called `tournament`, in the group `group` where it says one,
/// as its first manager.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it has no manager, an adding could not be
/// sent, as `Accounts::add_the_test` says, or one was refused.
async fn more_tests(world: &mut Accounts, count: usize, group: Option<&str>, tournament: &str) {
    world.tournaments.looking = Some(world.tournament_named(tournament));
    let tournament = world.the_tournament().await;
    let manager = tournament
        .managers()
        .first()
        .cloned()
        .expect("The tournament has no manager.");
    for _ in 0..count {
        world.tournaments.test_said.group = group.map(str::to_owned);
        world.add_the_test(manager.value()).await;
        assert_eq!(world.failure, None, "Adding a test was refused.");
    }
}

/// Adds `count` tests to the tournament called `tournament`, in no group.
///
/// # Panics
///
/// As `more_tests` does.
#[given(expr = "{int} more tests are added to {string}")]
async fn more_tests_added(world: &mut Accounts, count: usize, tournament: String) {
    more_tests(world, count, None, &tournament).await;
}

/// Adds `count` tests to the group `group` of the tournament called `tournament`.
///
/// # Panics
///
/// As `more_tests` does.
#[given(expr = "{int} more tests are added to the group {string} of {string}")]
async fn more_tests_added_to_the_group(
    world: &mut Accounts,
    count: usize,
    group: String,
    tournament: String,
) {
    more_tests(world, count, Some(&group), &tournament).await;
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the test as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the adding could
/// not be sent, as `Accounts::add_the_test` says.
#[when(expr = "the reader signed in to the account for {string} adds the test")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.add_the_test(account.value()).await;
}

/// Adds the test as the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the adding could not be sent, as
/// `Accounts::add_the_test` says.
#[when(expr = "the reader signed in to that account adds the test")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    world.add_the_test(&account).await;
}

/// Adds the test as the account written as `written`.
///
/// # Panics
///
/// Where the adding could not be sent, as `Accounts::add_the_test` says.
#[when(expr = "the reader signed in to the account written as {string} adds the test")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    world.add_the_test(&written).await;
}

// What the test is -------------------------------------------------------------------------------

/// Checks the competition `name` is a test.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, or the
/// application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's competition {string} is a test")]
async fn is_a_test(world: &mut Accounts, name: String) {
    world.test_called(&name).await;
}

/// Checks the test `name` starts on `day`.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, it starts on
/// another day, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the test {string} starts on {string}")]
async fn starts_on(world: &mut Accounts, name: String, day: String) {
    let CompetitionShape::Test { starts, .. } = world.test_called(&name).await else {
        unreachable!("a test");
    };
    assert_eq!(starts.to_iso_string(), format!("{day}T00:00:00.000Z"));
}

/// Checks the test `name` finishes on `day`.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, it finishes
/// on another day, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the test {string} finishes on {string}")]
async fn finishes_on(world: &mut Accounts, name: String, day: String) {
    let CompetitionShape::Test { finishes, .. } = world.test_called(&name).await else {
        unreachable!("a test");
    };
    assert_eq!(finishes.to_iso_string(), format!("{day}T00:00:00.000Z"));
}

/// Checks how many matches the test `name` is expected to have.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, it is
/// expected to have another number, or the application's tournaments are not stood up or cannot be
/// read.
#[then(expr = "the test {string} is expected to have {int} matches")]
async fn expected_to_have(world: &mut Accounts, name: String, matches: u64) {
    let CompetitionShape::Test {
        expected_matches, ..
    } = world.test_called(&name).await
    else {
        unreachable!("a test");
    };
    assert_eq!(expected_matches.count(), matches);
}

/// Checks the test `name` is in the group `group`.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, it is in
/// another group or in none, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the test {string} is in the group {string}")]
async fn in_the_group(world: &mut Accounts, name: String, group: String) {
    let CompetitionShape::Test { group: kept, .. } = world.test_called(&name).await else {
        unreachable!("a test");
    };
    assert_eq!(kept.map(|kept| kept.as_str().to_owned()), Some(group));
}

/// Checks the test `name` is in no group.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, it is not a test, it is in a
/// group, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the test {string} is in no group")]
async fn in_no_group(world: &mut Accounts, name: String) {
    let CompetitionShape::Test { group, .. } = world.test_called(&name).await else {
        unreachable!("a test");
    };
    assert!(group.is_none(), "It is in a group.");
}

/// Nothing in its stream, which a test's first game would begin.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, something is kept in its
/// stream, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the competition {string} has had nothing done to it")]
async fn nothing_done(world: &mut Accounts, name: String) {
    let id = world.competition_called(&name).await.reference.id().clone();
    let events = world.tournaments_keeping().stream_events(id.value()).await;
    assert!(events.is_empty(), "Something has been done to it.");
}

/// Checks the rule last named is about the test's first team.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about the test's first team")]
fn about_the_first_team(world: &mut Accounts) {
    about(world, "firstTeam");
}

/// Checks the rule last named is about the test's second team.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about the test's second team")]
fn about_the_second_team(world: &mut Accounts) {
    about(world, "secondTeam");
}

/// Checks the rule last named is about the day the test starts.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about the day the test starts")]
fn about_the_start(world: &mut Accounts) {
    about(world, "starts");
}

/// Checks the rule last named is about the day the test finishes.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about the day the test finishes")]
fn about_the_finish(world: &mut Accounts) {
    about(world, "finishes");
}

/// Checks the rule last named is about how many matches the test is expected to have.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about how many matches the test is expected to have")]
fn about_the_expected_matches(world: &mut Accounts) {
    about(world, "expectedMatches");
}

/// Checks the rule last named is about the test's group.
///
/// # Panics
///
/// Where no rule has been named yet, or the one last named is about another field.
#[then(expr = "that rule is about the test's group")]
fn about_the_group(world: &mut Accounts) {
    about(world, "group");
}
