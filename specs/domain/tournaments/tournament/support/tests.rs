//! The steps of the tournament's features about its tests, the matches between two teams: what a
//! test is to be added as or updated to, what happened to the stream's tests, what is asked of a
//! test, and what the tests are.

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{Event, Maybe, Number, TestAdded};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape, TestDetails, TestPlayed,
    Tournament,
};
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;
use cucumber::{given, then, when};

use super::{
    Said, TestSaid, Tournaments, best_of_of, code_of, competition_id, competition_named, played_of,
    team_ref_of, updated_with,
};

/// The day a test starts and finishes on where a scenario does not say, which is the first day of
/// the tournament the scenarios are about.
const FIRST_DAY: &str = "2026-10-03";

/// The first moment of the day written as `written`.
///
/// # Panics
///
/// Where `written` is not a day written as `FIRST_DAY` is.
fn day_moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(&format!("{written}T00:00:00.000Z")).expect("a day")
}

fn day_written_of(moment: ReadOnlyDate) -> String {
    moment.to_iso_string()[..10].to_owned()
}

// Owned, so that the details built from it can borrow its teams and its group.
/// A test as a scenario has it, before the details the tournament is asked with are made from it.
struct TestBase {
    first: TeamId,
    second: TeamId,
    starts: String,
    finishes: String,
    expected: f64,
    best_of: f64,
    group: Option<String>,
}

/// What a test added is, where the scenario does not say: the defaults, with the teams it names. A
/// team the tournament does not have is given a new id, so that it is refused as one it does not
/// have, not failed to be asked at all.
fn base_of_new(tournament: &Tournament, said: &TestSaid) -> TestBase {
    TestBase {
        first: said
            .first
            .as_deref()
            .map_or_else(TeamId::mint, |written| team_ref_of(tournament, written)),
        second: said
            .second
            .as_deref()
            .map_or_else(TeamId::mint, |written| team_ref_of(tournament, written)),
        starts: said.starts.clone().unwrap_or_else(|| FIRST_DAY.to_owned()),
        finishes: said
            .finishes
            .clone()
            .unwrap_or_else(|| FIRST_DAY.to_owned()),
        expected: said.expected_matches.unwrap_or(1.0),
        best_of: said.best_of.unwrap_or(1.0),
        group: match &said.group {
            Maybe::Value(group) => Some(group.clone()),
            Maybe::Null | Maybe::Absent => None,
        },
    }
}

/// What a test updated is, where the update says nothing of a part: what the test already is. A
/// competition that is not a test is updated as a test added would be, so that the tournament
/// refuses it for being no test.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of matches or games is small, which a float holds exactly"
)]
fn test_as_updated(
    tournament: &Tournament,
    found: &CompetitionInTournament,
    said: &TestSaid,
) -> TestBase {
    let CompetitionShape::Test {
        first_team,
        second_team,
        starts,
        finishes,
        expected_matches,
        best_of,
        group,
    } = &found.shape
    else {
        return base_of_new(tournament, said);
    };
    TestBase {
        first: said.first.as_deref().map_or_else(
            || first_team.clone(),
            |written| team_ref_of(tournament, written),
        ),
        second: said.second.as_deref().map_or_else(
            || second_team.clone(),
            |written| team_ref_of(tournament, written),
        ),
        starts: said
            .starts
            .clone()
            .unwrap_or_else(|| day_written_of(*starts)),
        finishes: said
            .finishes
            .clone()
            .unwrap_or_else(|| day_written_of(*finishes)),
        expected: said
            .expected_matches
            .unwrap_or_else(|| expected_matches.count() as f64),
        best_of: said.best_of.unwrap_or_else(|| best_of.count() as f64),
        group: match &said.group {
            Maybe::Absent => group.as_ref().map(|group| group.as_str().to_owned()),
            Maybe::Null => None,
            Maybe::Value(group) => Some(group.clone()),
        },
    }
}

/// The details of a test as `base` says it is, which the tournament asks of, as it is asked when it
/// is added or updated. A group too long, an expected number of matches or a best-of that is not a
/// whole number from 1 up is refused here, as it would be on its own.
///
/// # Panics
///
/// Where `base` gives a day that is not written as a day, as `day_moment` says.
fn test_details_of<'a>(
    base: &'a TestBase,
    rules: Option<&'a CompetitionRulesSaid>,
) -> Result<TestDetails<'a>, String> {
    Ok(TestDetails {
        first_team: &base.first,
        second_team: &base.second,
        starts: day_moment(&base.starts),
        finishes: day_moment(&base.finishes),
        expected_matches: ExpectedMatches::new(base.expected).map_err(code_of)?,
        best_of: best_of_of(base.best_of)?,
        group: match &base.group {
            Some(name) => TestGroup::new(name).map_err(code_of)?,
            None => None,
        },
        rules,
    })
}

/// Asks `tournament` to add the test known by `id` as `said` says, with the defaults where it says
/// nothing.
///
/// # Panics
///
/// Where `said` gives a day that is not written as a day, as `day_moment` says, or the domain
/// panics on adding the test, which `Tournament::add_test` says never happens in practice.
fn add_test_now(
    tournament: &mut Tournament,
    id: &CompetitionId,
    said: &TestSaid,
    rules: Option<&CompetitionRulesSaid>,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let base = base_of_new(tournament, said);
    let details = test_details_of(&base, rules)?;
    tournament.add_test(id, &details, by, at).map_err(code_of)
}

/// An update of a test, as a step asks it: the test known by `id`, which is `found` where the
/// tournament has it, what the scenario's update says, what has been played in it, and the rules
/// the update says.
struct TestUpdate<'a> {
    id: &'a CompetitionId,
    found: Option<&'a CompetitionInTournament>,
    said: &'a TestSaid,
    played: &'a TestPlayed,
    rules: Option<&'a CompetitionRulesSaid>,
}

impl TestUpdate<'_> {
    /// Asks `tournament` to update the test as `said` says, and otherwise as `found` already is.
    ///
    /// # Panics
    ///
    /// Where `said` gives a day that is not written as a day, as `day_moment` says, or the domain
    /// panics on updating the test, which `Tournament::update_test` says never happens in practice.
    fn ask(&self, tournament: &mut Tournament, by: &Asker, at: ReadOnlyDate) -> Result<(), String> {
        let base = match self.found {
            Some(found) => test_as_updated(tournament, found, self.said),
            None => base_of_new(tournament, self.said),
        };
        let details = test_details_of(&base, self.rules)?;
        tournament
            .update_test(self.id, &details, self.played, by, at)
            .map_err(code_of)
    }
}

/// The name of the team of `tournament` known by `id`.
///
/// # Panics
///
/// Where `tournament` has no team known by `id`.
fn team_name_for(tournament: &Tournament, id: &TeamId) -> String {
    tournament
        .teams()
        .into_iter()
        .find(|team| team.id() == id)
        .map(|team| team.name().to_string())
        .expect("the test is between a team the tournament has")
}

/// The first and second team of the test `competition`, or a panic where it is not a test.
///
/// # Panics
///
/// Where `competition` is not a test.
fn test_teams_of(competition: &CompetitionInTournament) -> (&TeamId, &TeamId) {
    match &competition.shape {
        CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } => (first_team, second_team),
        other => panic!("not a test: {other:?}"),
    }
}

/// When the test `competition` starts and finishes, how many matches it is expected to have, what
/// each is the best of, and its group.
///
/// # Panics
///
/// Where `competition` is not a test.
fn test_details_kept(
    competition: &CompetitionInTournament,
) -> (ReadOnlyDate, ReadOnlyDate, u64, u64, Option<String>) {
    match &competition.shape {
        CompetitionShape::Test {
            starts,
            finishes,
            expected_matches,
            best_of,
            group,
            ..
        } => (
            *starts,
            *finishes,
            expected_matches.count(),
            best_of.count(),
            group.as_ref().map(|group| group.as_str().to_owned()),
        ),
        other => panic!("not a test: {other:?}"),
    }
}

// Taken, so that a test added next is not asked with what this one was given.
/// What the scenario said the test between `first` and `second` is to be, the id it is to be known
/// by, and its rules.
///
/// # Panics
///
/// Where the scenario gave the test an id that is not a competition id, as `competition_id` says.
fn take_test_said(
    world: &mut Tournaments,
    first: String,
    second: String,
) -> (TestSaid, CompetitionId, Option<CompetitionRulesSaid>) {
    let mut said = std::mem::take(&mut world.test);
    said.first = Some(first);
    said.second = Some(second);
    let competition = std::mem::take(&mut world.competition);
    let id = competition
        .id
        .as_deref()
        .map_or_else(CompetitionId::mint, competition_id);
    (said, id, competition.rules)
}

/// Recorded after what the stream already holds, as the scenario's steps happen in order.
///
/// # Panics
///
/// Where the scenario gave the test an id that is not a competition id, or a day that is not
/// written as a day; or as `Tournaments::happened` says: where the stream makes no tournament, or
/// the test is refused; or where the domain panics on adding it, which `Tournament::add_test` says
/// never happens in practice.
fn the_test_was_added(world: &mut Tournaments, first: String, second: String) {
    let (said, id, rules) = take_test_said(world, first, second);
    world.happened(|tournament, by, at| {
        add_test_now(tournament, &id, &said, rules.as_ref(), by, at)
    });
}

// Shared by the given and the asked forms of a test's update, which differ only in how the
// update is recorded.
/// Updates the test `name` with what the scenario's update says, as given when `when_given` and as
/// asked otherwise.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no competition called `name`, as
/// `Tournaments::competition_of` says; or where the update gives a day that is not written as a
/// day. Where given, as `Tournaments::happened` says, where the update is refused; and where asked,
/// as `Tournaments::ask` says, where the scenario has no tournament or named no moment or nobody to
/// ask. Or where the domain panics on updating it, which `Tournament::update_test` says never
/// happens in practice.
fn update_named_test(world: &mut Tournaments, name: &str, when_given: bool) {
    let found = world.competition_of(name);
    let id = found.reference.id().clone();
    let said = std::mem::take(&mut world.test_update);
    let played = played_of(world, name);
    let rules = world.competition_update.rules.clone();
    let update = |tournament: &mut Tournament, by: &Asker, at: ReadOnlyDate| {
        TestUpdate {
            id: &id,
            found: Some(&found),
            said: &said,
            played: &played,
            rules: rules.as_ref(),
        }
        .ask(tournament, by, at)
    };
    if when_given {
        world.happened(update);
    } else {
        world.ask(update);
    }
}

/// The competition of the tournament known by `id`, if it has one.
///
/// # Panics
///
/// Where the scenario has no tournament.
fn competition_by_id(world: &Tournaments, id: &CompetitionId) -> Option<CompetitionInTournament> {
    world
        .tournament()
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.id() == id)
        .cloned()
}

/// Adds the test between the teams `first` and `second` to the tournament the stream makes.
///
/// # Panics
///
/// As `the_test_was_added` does: where the scenario gave the test an id or a day that cannot be
/// read, the stream makes no tournament, or the test is refused.
#[given(regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it$"#)]
fn the_test_between_was_added_to_it(world: &mut Tournaments, first: String, second: String) {
    the_test_was_added(world, first, second);
}

/// Adds the test between the teams `first` and `second` to the tournament the stream makes, known
/// by `id`.
///
/// # Panics
///
/// Where `id` is not a competition id; or as `the_test_was_added` does: where the scenario gave the
/// test a day that cannot be read, the stream makes no tournament, or the test is refused.
#[given(regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it as "([^"]*)"$"#)]
fn the_test_between_was_added_to_it_as(
    world: &mut Tournaments,
    first: String,
    second: String,
    id: String,
) {
    world.competition.id = Some(id);
    the_test_was_added(world, first, second);
}

/// Keeps a test between `first` and `second` as added by an event that says nothing of Advantage,
/// as nothing asked of the tournament would.
///
/// # Panics
///
/// Where the stream makes no tournament, or the scenario named no account or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the test between "([^"]*)" and "([^"]*)" was added to it by an event that says nothing of Advantage$"#
)]
fn the_test_was_added_by_an_event_that_says_nothing_of_advantage(
    world: &mut Tournaments,
    first: String,
    second: String,
) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let (first, second) = (
        team_ref_of(&tournament, &first),
        team_ref_of(&tournament, &second),
    );
    let (by, at) = world.kept_by();
    world.push_kept(Event::TestAdded(TestAdded {
        created_by: by,
        occurred_at: at,
        competition_id: CompetitionId::mint().to_string(),
        first_team_id: first.to_string(),
        second_team_id: second.to_string(),
        slug: "aus-v-eng".to_owned(),
        starts: FIRST_DAY.to_owned(),
        finishes: FIRST_DAY.to_owned(),
        group: None,
        order: Number::from(10_000),
        expected_matches: Number::from(1),
        best_of: Number::from(1),
        handicap: false,
        draws_allowed: false,
        world_rankings: false,
        maximum_hoops: Maybe::Value(Number::from(13)),
        advantage: None,
    }));
}

/// Updates the test `name` to be in the group `group`.
///
/// # Panics
///
/// As `update_named_test` does: where the stream makes no tournament or it has no competition
/// called `name`, or the update is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the test "([^"]*)" was updated to be in the group "([^"]*)"$"#)]
fn the_test_was_updated_to_be_in_the_group(world: &mut Tournaments, name: String, group: String) {
    world.test_update.group = Maybe::Value(group);
    update_named_test(world, &name, true);
}

/// Updates the test `name` to be expected to have `count` matches.
///
/// # Panics
///
/// As `update_named_test` does: where the stream makes no tournament or it has no competition
/// called `name`, or the update is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the test "([^"]*)" was updated to be expected to have (\d+) match(?:es)?$"#)]
fn the_test_was_updated_to_be_expected_to_have(world: &mut Tournaments, name: String, count: f64) {
    world.test_update.expected_matches = Some(count);
    update_named_test(world, &name, true);
}

/// Updates the test `name` to have each match the best of `games`.
///
/// # Panics
///
/// As `update_named_test` does: where the stream makes no tournament or it has no competition
/// called `name`, or the update is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the test "([^"]*)" was updated to have each match the best of (\d+)$"#)]
fn the_test_was_updated_to_have_each_match_the_best_of(
    world: &mut Tournaments,
    name: String,
    games: f64,
) {
    world.test_update.best_of = Some(games);
    update_named_test(world, &name, true);
}

/// Updates the test `name` to be between the teams `first` and `second`.
///
/// # Panics
///
/// As `update_named_test` does: where the stream makes no tournament or it has no competition
/// called `name`, or the update is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the test "([^"]*)" was updated to be between "([^"]*)" and "([^"]*)"$"#)]
fn the_test_was_updated_to_be_between(
    world: &mut Tournaments,
    name: String,
    first: String,
    second: String,
) {
    world.test_update.first = Some(first);
    world.test_update.second = Some(second);
    update_named_test(world, &name, true);
}

#[given(regex = r#"^the test is to start on "([^"]*)"$"#)]
fn the_test_is_to_start_on(world: &mut Tournaments, day: String) {
    world.test.starts = Some(day);
}

#[given(regex = r#"^the test is to finish on "([^"]*)"$"#)]
fn the_test_is_to_finish_on(world: &mut Tournaments, day: String) {
    world.test.finishes = Some(day);
}

#[given(regex = r"^the test is to be expected to have (\d+) match(?:es)?$")]
fn the_test_is_to_be_expected_to_have(world: &mut Tournaments, count: f64) {
    world.test.expected_matches = Some(count);
}

#[given(regex = r"^each match of the test is to be the best of (\d+)$")]
fn each_match_of_the_test_is_to_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.test.best_of = Some(games);
}

#[given(regex = r#"^the test is to be in the group "([^"]*)"$"#)]
fn the_test_is_to_be_in_the_group(world: &mut Tournaments, group: String) {
    world.test.group = Maybe::Value(group);
}

#[given("the test is to be in a group of 255 characters")]
fn the_test_is_to_be_in_a_group_of_255_characters(world: &mut Tournaments) {
    world.test.group = Maybe::Value("A".repeat(255));
}

#[given(regex = r#"^the test "([^"]*)" has no games$"#)]
fn the_test_has_no_games(world: &mut Tournaments, name: String) {
    world.tests_played.insert(name, TestPlayed::default());
}

#[given(regex = r#"^the test "([^"]*)" has (\d+) match(?:es)? started$"#)]
fn the_test_has_matches_started(world: &mut Tournaments, name: String, started: u64) {
    let played = world.tests_played.entry(name).or_default();
    played.matches_started = started;
    played.has_games = started > 0;
}

#[given(regex = r#"^the most games two players have played in the test "([^"]*)" is (\d+)$"#)]
fn the_most_games_two_players_have_played_in_the_test(
    world: &mut Tournaments,
    name: String,
    games: u64,
) {
    world
        .tests_played
        .entry(name)
        .or_default()
        .most_games_between_two = games;
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the update has the test's (first|second) team be "([^"]*)"(?: by its id)?$"#)]
fn the_update_has_the_tests_team_be(world: &mut Tournaments, which: String, team: String) {
    if which == "first" {
        world.test_update.first = Some(team);
    } else {
        world.test_update.second = Some(team);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the update has the test (start|finish) on "([^"]*)"$"#)]
fn the_update_has_the_test_start_or_finish_on(world: &mut Tournaments, which: String, day: String) {
    if which == "start" {
        world.test_update.starts = Some(day);
    } else {
        world.test_update.finishes = Some(day);
    }
}

#[given(regex = r"^the update has the test expected to have (\d+) match(?:es)?$")]
fn the_update_has_the_test_expected_to_have(world: &mut Tournaments, count: f64) {
    world.test_update.expected_matches = Some(count);
}

#[given(regex = r"^the update has each match of the test be the best of (\d+)$")]
fn the_update_has_each_match_of_the_test_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.test_update.best_of = Some(games);
}

#[given(regex = r#"^the update has the test in the group "([^"]*)"$"#)]
fn the_update_has_the_test_in_the_group(world: &mut Tournaments, group: String) {
    world.test_update.group = Maybe::Value(group);
}

#[given("the update has the test in no group")]
fn the_update_has_the_test_in_no_group(world: &mut Tournaments) {
    world.test_update.group = Maybe::Null;
}

/// Updates the tournament the stream makes to start on `day`.
///
/// # Panics
///
/// Where `day` is not written as a day, as `day_moment` says; or as `updated_with` does: where the
/// stream makes no tournament, or the update cannot be made or is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^it was updated to start on "([^"]*)"$"#)]
fn it_was_updated_to_start_on(world: &mut Tournaments, day: String) {
    updated_with(
        world,
        &Said {
            starts: Some(day_moment(&day).to_millis()),
            ..Said::default()
        },
    );
}

/// Updates the tournament the stream makes to finish on `day`.
///
/// # Panics
///
/// Where `day` is not written as a day, as `day_moment` says; or as `updated_with` does: where the
/// stream makes no tournament, or the update cannot be made or is refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^it was updated to finish on "([^"]*)"$"#)]
fn it_was_updated_to_finish_on(world: &mut Tournaments, day: String) {
    updated_with(
        world,
        &Said {
            finishes: Some(day_moment(&day).to_millis()),
            ..Said::default()
        },
    );
}

/// Asks the tournament to add the test between the teams `first` and `second`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; where the scenario gave the test an id or a day that cannot be read; or where the domain
/// panics on adding it, which `Tournament::add_test` says never happens in practice.
#[when(
    regex = r#"^the test between "([^"]*)" and "([^"]*)" is added(?: by the (?:first|second) team's id)?$"#
)]
fn the_test_between_is_added(world: &mut Tournaments, first: String, second: String) {
    let (said, id, rules) = take_test_said(world, first, second);
    world.ask(|tournament, by, at| add_test_now(tournament, &id, &said, rules.as_ref(), by, at));
}

/// Asks the tournament to add a test between Australia and England.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; where the scenario gave the test an id or a day that cannot be read; or where the domain
/// panics on adding it, which `Tournament::add_test` says never happens in practice.
#[when("a test between two teams is added")]
fn a_test_between_two_teams_is_added(world: &mut Tournaments) {
    let (said, id, rules) = take_test_said(world, "Australia".to_owned(), "England".to_owned());
    world.ask(|tournament, by, at| add_test_now(tournament, &id, &said, rules.as_ref(), by, at));
}

/// Asks the tournament to update the test `name` with what the scenario's update says.
///
/// # Panics
///
/// As `update_named_test` does: where the stream makes no tournament or it has no competition
/// called `name`, the scenario has no tournament to ask, or the update gives a day that cannot be
/// read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the test "([^"]*)" is updated$"#)]
fn the_test_is_updated(world: &mut Tournaments, name: String) {
    update_named_test(world, &name, false);
}

/// Asks the tournament to update the test known by `written` with what the scenario's update says.
///
/// # Panics
///
/// Where `written` is not a competition id, or the scenario has no tournament, or named no moment
/// or nobody to ask, as `Tournaments::ask` says; where the update gives a day that cannot be read;
/// or where the domain panics on updating it, which `Tournament::update_test` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the test "([^"]*)" is updated by its id$"#)]
fn the_test_is_updated_by_its_id(world: &mut Tournaments, written: String) {
    let id = competition_id(&written);
    let found = competition_by_id(world, &id);
    let said = std::mem::take(&mut world.test_update);
    let name = found
        .as_ref()
        .map_or_else(String::new, |found| found.reference.name().to_string());
    let played = played_of(world, &name);
    let rules = world.competition_update.rules.clone();
    world.ask(|tournament, by, at| {
        TestUpdate {
            id: &id,
            found: found.as_ref(),
            said: &said,
            played: &played,
            rules: rules.as_ref(),
        }
        .ask(tournament, by, at)
    });
}

/// Checks that the first team of the test `name` is `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the tournament has no team the test names first, or that team is not called
/// `team`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the first team of the test "([^"]*)" is "([^"]*)"$"#)]
fn the_first_team_of_the_test_is(world: &mut Tournaments, name: String, team: String) {
    let found = competition_named(world.tournament(), &name);
    let (first, _) = test_teams_of(&found);
    assert_eq!(team_name_for(world.tournament(), first), team);
}

/// Checks that the second team of the test `name` is `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the tournament has no team the test names second, or that team is not called
/// `team`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the second team of the test "([^"]*)" is "([^"]*)"$"#)]
fn the_second_team_of_the_test_is(world: &mut Tournaments, name: String, team: String) {
    let found = competition_named(world.tournament(), &name);
    let (_, second) = test_teams_of(&found);
    assert_eq!(team_name_for(world.tournament(), second), team);
}

/// Checks the day the test `name` starts on.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the test starts on another day than `day`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the test "([^"]*)" starts on "([^"]*)"$"#)]
fn the_test_starts_on(world: &mut Tournaments, name: String, day: String) {
    let (starts, _, _, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(day_written_of(starts), day);
}

/// Checks the day the test `name` finishes on.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the test finishes on another day than `day`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the test "([^"]*)" finishes on "([^"]*)"$"#)]
fn the_test_finishes_on(world: &mut Tournaments, name: String, day: String) {
    let (_, finishes, _, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(day_written_of(finishes), day);
}

/// Checks how many matches the test `name` is expected to have.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the test is expected to have another number than `count`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the test "([^"]*)" is expected to have (\d+) match(?:es)?$"#)]
fn the_test_is_expected_to_have(world: &mut Tournaments, name: String, count: u64) {
    let (_, _, expected, _, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(expected, count);
}

/// Checks what each match of the test `name` is the best of.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or each match is the best of another number than `games`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^each match of the test "([^"]*)" is the best of (\d+)$"#)]
fn each_match_of_the_test_is_the_best_of(world: &mut Tournaments, name: String, games: u64) {
    let (_, _, _, best_of, _) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(best_of, games);
}

/// Checks the group the test `name` is in.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the test is in no group, or another than `group`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the test "([^"]*)" is in the group "([^"]*)"$"#)]
fn the_test_is_in_the_group(world: &mut Tournaments, name: String, group: String) {
    let (_, _, _, _, kept) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(kept, Some(group));
}

/// Checks that the test `name` is in no group.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no competition called `name` or that competition is
/// not a test, or the test is in a group.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the test "([^"]*)" is in no group$"#)]
fn the_test_is_in_no_group(world: &mut Tournaments, name: String) {
    let (_, _, _, _, kept) = test_details_kept(&competition_named(world.tournament(), &name));
    assert_eq!(kept, None);
}

/// Checks the slug of the second of the tournament's competitions called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has fewer than two competitions called `name`, or the
/// second has a slug other than `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the second test "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_second_test_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    let second = world
        .tournament()
        .competitions()
        .into_iter()
        .filter(|competition| competition.reference.name().as_str() == name)
        .nth(1)
        .unwrap_or_else(|| panic!("the tournament has no second competition {name}"))
        .reference
        .slug()
        .to_string();
    assert_eq!(second, slug);
}
