//! What adding a test and correcting one share: what a request says a test is, as it was chosen
//! and typed, what it breaks of its own values' rules, and what the tournament is given of it.

use std::str::FromStr;

use croquetscores_domain::read_only_date::{ReadOnlyDate, ReadOnlyDateError};
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, TestDetails};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;
use croquetscores_domain::validation::Code;

use crate::broken_rule::BrokenRule;
use crate::operations::tournaments::tournament_operations::broken_as;

/// What a request says a test is, each as it was chosen and typed.
#[derive(Debug, Clone, Default)]
pub struct TestRequest {
    /// The team it is first between, as its id is written, or nothing where none was chosen.
    pub first_team: Option<String>,
    /// The team it is second between, as the first is.
    pub second_team: Option<String>,
    /// The day it starts on, as "2026-10-03".
    pub starts: String,
    /// The day it finishes on, as the start is.
    pub finishes: String,
    /// How many matches it is expected to have.
    pub expected_matches: f64,
    /// What each match is the best of.
    pub best_of: f64,
    /// The group it is in: nothing, or nothing but whitespace, where it is in none.
    pub group: Option<String>,
    /// How it is played and counted, or nothing to leave that to the tournament.
    pub rules: Option<CompetitionRulesSaid>,
}

/// The codes a test's operation refuses a team not chosen with, which are its own.
#[derive(Debug, Clone, Copy)]
pub struct TeamsMissing {
    /// For the first team.
    pub first: &'static str,
    /// For the second team.
    pub second: &'static str,
}

// The start of the day `written` in UTC, which is what a test's day is. A writing that is no day
// is refused as a moment that cannot be read, and so is a day the calendar has not got, as 30
// February.
fn day_from(written: &str) -> Result<ReadOnlyDate, &'static str> {
    ReadOnlyDate::from_iso_string(&format!("{written}T00:00:00.000Z"))
        .map_err(ReadOnlyDateError::code)
}

fn chosen(team: Option<&String>) -> Option<&str> {
    team.map(|written| written.trim())
        .filter(|written| !written.is_empty())
}

// Read as it was sent, not trimmed as whether one was chosen is asked: an id with spaces about it
// is no id, as the TypeScript has it.
fn team_of(team: Option<&String>, missing: &'static str) -> Result<TeamId, Refused> {
    let written = team
        .filter(|_| chosen(team).is_some())
        .ok_or_else(|| Refused::new(missing, "A team of the test was not chosen."))?;
    TeamId::from_str(written)
        .map_err(|failure| Refused::new(failure.code(), "A team asked about is not a team's id."))
}

fn expected_matches_of(request: &TestRequest) -> Result<ExpectedMatches, &'static str> {
    ExpectedMatches::new(request.expected_matches).map_err(|broken| broken.code().as_str())
}

fn best_of_of(request: &TestRequest) -> Result<BestOf, &'static str> {
    BestOf::new(request.best_of).map_err(|broken| broken.code().as_str())
}

fn group_of(request: &TestRequest) -> Result<Option<TestGroup>, &'static str> {
    TestGroup::new(request.group.as_deref().unwrap_or("")).map_err(|broken| broken.code().as_str())
}

/// Every rule `request` breaks of its values' own, in the order a form asks them. A team not
/// chosen breaks the operation's own code for it, in `missing`.
#[must_use]
pub fn broken_by_test(request: &TestRequest, missing: TeamsMissing) -> Vec<BrokenRule> {
    [
        broken_as(
            "firstTeam",
            chosen(request.first_team.as_ref()).ok_or(missing.first),
        ),
        broken_as(
            "secondTeam",
            chosen(request.second_team.as_ref()).ok_or(missing.second),
        ),
        broken_as("starts", day_from(&request.starts)),
        broken_as("finishes", day_from(&request.finishes)),
        broken_as("expectedMatches", expected_matches_of(request)),
        broken_as("bestOf", best_of_of(request)),
        broken_as("group", group_of(request)),
    ]
    .concat()
}

/// What `request` says, as the tournament is given it, its teams' ids alongside.
#[derive(Debug)]
pub struct TestValues {
    /// The team it is first between.
    pub first_team: TeamId,
    /// The team it is second between.
    pub second_team: TeamId,
    starts: ReadOnlyDate,
    finishes: ReadOnlyDate,
    expected_matches: ExpectedMatches,
    best_of: BestOf,
    group: Option<TestGroup>,
}

impl TestValues {
    /// The test as the tournament is given it, played and counted as `rules` says.
    #[must_use]
    pub fn details<'a>(&'a self, rules: Option<&'a CompetitionRulesSaid>) -> TestDetails<'a> {
        TestDetails {
            first_team: &self.first_team,
            second_team: &self.second_team,
            starts: self.starts,
            finishes: self.finishes,
            expected_matches: self.expected_matches,
            best_of: self.best_of,
            group: self.group.clone(),
            rules,
        }
    }
}

/// What `request` says, once it breaks nothing.
///
/// # Errors
///
/// The code of the first rule it breaks, which validation has refused it for already. A team's
/// id written as no id could be is refused with the id's own code, as validation does not ask it.
pub fn test_values(request: &TestRequest, missing: TeamsMissing) -> Result<TestValues, Refused> {
    let broken = |code| Refused::new(code, "The test asked for breaks a rule of its own.");
    Ok(TestValues {
        first_team: team_of(request.first_team.as_ref(), missing.first)?,
        second_team: team_of(request.second_team.as_ref(), missing.second)?,
        starts: day_from(&request.starts).map_err(broken)?,
        finishes: day_from(&request.finishes).map_err(broken)?,
        expected_matches: expected_matches_of(request).map_err(broken)?,
        best_of: best_of_of(request).map_err(broken)?,
        group: group_of(request).map_err(broken)?,
    })
}
