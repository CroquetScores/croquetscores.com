//! The steps of correcting a tournament's test, over the world of the application's features about
//! accounts and tournaments: updates sent through the mediator the application's tournaments are
//! stood up in, of the competition the scenario names, in the tournament it looks at, saying the
//! test again as it is but for what the scenario says the update changes. What every update says,
//! and the competition it asks about, are the steps every feature about correcting a competition
//! shares, in `support/competitions/updating_competitions.rs`, and what came of them is read by
//! those of adding a test, in `support/tournaments/its_competitions/adding_tests.rs`, and of adding
//! any competition, in `support/competitions/adding_competitions.rs`. Included by the steps of
//! correcting a test.
use croquetscores_application::operations::tournaments::its_competitions::test_operations::TestRequest;
use croquetscores_application::operations::tournaments::its_competitions::update_test::UpdateTest;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::{CompetitionInTournament, CompetitionShape};
use cucumber::{given, when};

use crate::accounts::{Accounts, Said};

/// A test's day as a request writes it, which is the date alone.
fn day_written(day: ReadOnlyDate) -> String {
    day.to_iso_string()[..10].to_owned()
}

impl Accounts {
    /// The test as it is kept, but for what the scenario says the update changes. One the
    /// tournament refuses before it looks at the teams, as a competition the scenario wrote is, is
    /// said with teams' ids no tournament has, since whichever teams the tournament has are never
    /// asked about, on the tournament's first day.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no competition's id and looks at no tournament, the application's
    /// tournaments are not stood up or cannot be read, or the tournament has no competition called
    /// `name`.
    async fn test_update_of(&mut self, name: &str) -> (String, TestRequest) {
        let (id, found, said) = self.competition_to_update(name).await;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of games is small, which a float holds exactly"
        )]
        let mut test = match found {
            Some(CompetitionInTournament {
                shape:
                    CompetitionShape::Test {
                        first_team,
                        second_team,
                        starts,
                        finishes,
                        expected_matches,
                        best_of,
                        group,
                    },
                ..
            }) => TestRequest {
                first_team: Some(first_team.to_string()),
                second_team: Some(second_team.to_string()),
                starts: day_written(starts),
                finishes: day_written(finishes),
                expected_matches: expected_matches.count() as f64,
                best_of: best_of.count() as f64,
                group: group.map(|kept| kept.as_str().to_owned()),
                rules: None,
            },
            _ => TestRequest {
                first_team: Some(TeamId::mint().to_string()),
                second_team: Some(TeamId::mint().to_string()),
                starts: "2026-10-03".to_owned(),
                finishes: "2026-10-03".to_owned(),
                expected_matches: 1.0,
                best_of: 1.0,
                group: None,
                rules: None,
            },
        };
        let changes = said.test;
        match changes.first_team {
            Said::Unsaid => {}
            Said::Nothing => test.first_team = None,
            Said::Value(team) => test.first_team = Some(team),
        }
        match changes.second_team {
            Said::Unsaid => {}
            Said::Nothing => test.second_team = None,
            Said::Value(team) => test.second_team = Some(team),
        }
        if let Some(day) = changes.starts {
            test.starts = day;
        }
        if let Some(day) = changes.finishes {
            test.finishes = day;
        }
        if let Some(group) = changes.group {
            test.group = Some(group);
        }
        if let Some(matches) = said.expected_matches {
            test.expected_matches = matches;
        }
        if let Some(games) = said.best_of {
            test.best_of = games;
        }
        test.rules = said.rules;
        (id, test)
    }

    /// Sends an update of the test `name` from the account written as `account`, noting what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, the tournament has no competition called
    /// `name`, or the mediator panics on the update.
    async fn update_the_test(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, test) = self.test_update_of(name).await;
        let command = UpdateTest::new(account, &tournament, &competition, test, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// What the next update is to change -------------------------------------------------------------

/// Says the update makes the team called `name` the test's first team.
///
/// # Panics
///
/// Where the application's tournaments are not stood up, or no tournament the scenario created has
/// a team called `name`.
#[given(expr = "the update makes the test's first team {string}")]
async fn update_first_team(world: &mut Accounts, name: String) {
    let team = world.team_id_called(&name).await;
    world.tournaments.competition_update.test.first_team = Said::Value(team);
}

/// Says the update makes the team called `name` the test's second team.
///
/// # Panics
///
/// Where the application's tournaments are not stood up, or no tournament the scenario created has
/// a team called `name`.
#[given(expr = "the update makes the test's second team {string}")]
async fn update_second_team(world: &mut Accounts, name: String) {
    let team = world.team_id_called(&name).await;
    world.tournaments.competition_update.test.second_team = Said::Value(team);
}

#[given(expr = "the update makes the test's second team one written as {string}")]
fn update_second_team_written_as(world: &mut Accounts, written: String) {
    world.tournaments.competition_update.test.second_team = Said::Value(written);
}

#[given(expr = "the update leaves the test no first team")]
fn update_no_first_team(world: &mut Accounts) {
    world.tournaments.competition_update.test.first_team = Said::Nothing;
}

#[given(expr = "the update leaves the test no second team")]
fn update_no_second_team(world: &mut Accounts) {
    world.tournaments.competition_update.test.second_team = Said::Nothing;
}

#[given(expr = "the update makes the test start on {string}")]
fn update_starts(world: &mut Accounts, day: String) {
    world.tournaments.competition_update.test.starts = Some(day);
}

#[given(expr = "the update makes the test finish on {string}")]
fn update_finishes(world: &mut Accounts, day: String) {
    world.tournaments.competition_update.test.finishes = Some(day);
}

#[given(expr = "the update makes the test expected to have {int} matches")]
fn update_expected_matches(world: &mut Accounts, matches: i32) {
    world.tournaments.competition_update.expected_matches = Some(f64::from(matches));
}

#[given(expr = "the update puts the test in the group {string}")]
fn update_group(world: &mut Accounts, group: String) {
    world.tournaments.competition_update.test.group = Some(group);
}

#[given(expr = "the update puts the test in a group of {int} characters")]
fn update_group_of(world: &mut Accounts, length: usize) {
    world.tournaments.competition_update.test.group = Some("g".repeat(length));
}

// A group of nothing is no group, as a test added with one is in none.
#[given(expr = "the update takes the test out of its group")]
fn update_no_group(world: &mut Accounts) {
    world.tournaments.competition_update.test.group = Some(String::new());
}

// Done before ------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
/// Updates the test `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_test` says.
#[given(expr = "{string} has updated the test {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_test(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the test was refused.");
}

// Updating ---------------------------------------------------------------------------------------

/// Updates the test `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_test` says.
#[when(expr = "the reader signed in to the account for {string} updates the test {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_test(account.value(), &name).await;
}

/// Updates the test `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as `update_the_test`
/// says.
#[when(expr = "the reader signed in to that account updates the test {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_test(&account, &name).await;
}

/// Updates the test `name` from the account written as `written`.
///
/// # Panics
///
/// Where the update cannot be sent, as `update_the_test` says.
#[when(expr = "the reader signed in to the account written as {string} updates the test {string}")]
async fn the_account_written_as_updates(world: &mut Accounts, written: String, name: String) {
    world.update_the_test(&written, &name).await;
}
