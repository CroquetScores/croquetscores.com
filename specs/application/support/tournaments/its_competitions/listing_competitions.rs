//! The steps of listing a tournament's competitions, over the world of the application's features
//! about accounts and tournaments: listings sent through the mediator the application's tournaments
//! are stood up in, of the tournament the scenario asks about, and what they answered, each
//! competition named by what it is called. Included by the steps of listing a tournament's
//! competitions.
use croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::{
    CompetitionsOfTournament, ListedCompetition, ListedKind,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
    /// Lists the competitions of the tournament asked about as `account`, and keeps what was
    /// answered.
    ///
    /// # Panics
    ///
    /// Where the scenario asks about no tournament, no part of the application has been stood up,
    /// or the mediator panics on the listing.
    async fn list_the_competitions(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let outcome = self
            .mediator()
            .query(CompetitionsOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.competitions_listed = self.answered_or_refused(outcome);
    }

    /// The competitions answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn competitions_answered(&self) -> &[ListedCompetition] {
        self.tournaments
            .competitions_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the competitions was refused: {:?}", self.failure))
    }

    /// The competition called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no competition called `name` was
    /// answered.
    fn competition_answered(&self, name: &str) -> &ListedCompetition {
        self.competitions_answered()
            .iter()
            .find(|competition| competition.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    /// The knockout called `name` among those answered: its places, its rounds' best-ofs, whether
    /// its players are set by hand, and the competition and round whose losers it takes.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or `name` is not answered as a
    /// knockout.
    fn knockout_answered(&self, name: &str) -> (u64, &[u64], bool, Option<(String, f64)>) {
        match &self.competition_answered(name).kind {
            ListedKind::Knockout {
                places,
                rounds,
                can_set_players,
                losers_of,
            } => (
                *places,
                rounds,
                *can_set_players,
                losers_of
                    .as_ref()
                    .map(|taking| (taking.competition.clone(), taking.round)),
            ),
            other => panic!("{name} was answered as {other:?}, not a knockout."),
        }
    }

    /// What the test called `name` among those answered is.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or `name` is not answered as a test.
    fn test_answered(&self, name: &str) -> &ListedKind {
        let kind = &self.competition_answered(name).kind;
        assert!(
            matches!(kind, ListedKind::Test { .. }),
            "{name} was answered as {kind:?}, not a test."
        );
        kind
    }
}

/// The kind of a competition as a scenario says it.
fn kind_said(kind: &ListedKind) -> &'static str {
    match kind {
        ListedKind::Block { .. } => "block",
        ListedKind::Swiss { .. } => "Swiss",
        ListedKind::Knockout { .. } => "knockout",
        ListedKind::Test { .. } => "test",
    }
}

// Listing ---------------------------------------------------------------------------------------

/// Lists the competitions as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario asks about no tournament, no part of
/// the application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to the account for {string} lists the competitions")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_competitions(account.value()).await;
}

/// Lists the competitions as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario asks about no tournament, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the competitions")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_competitions(&account).await;
}

/// Lists the competitions as the account written as `written`.
///
/// # Panics
///
/// Where the scenario asks about no tournament, no part of the application has been stood up, or
/// the mediator panics on the listing.
#[when(expr = "the reader signed in to the account written as {string} lists the competitions")]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_competitions(&written).await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks no competitions are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any competition is answered.
#[then(expr = "no competitions are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.competitions_answered(), &[]);
}

/// Checks the competition `name` is answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.competition_answered(&name);
}

/// Checks the first competition answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another competition, or none, is
/// answered first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first competition answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .competitions_answered()
            .first()
            .map(|competition| competition.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks `name` is answered with the id it has in the tournament looked at.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `name`, nothing has been listed yet,
/// listing was refused, `name` is not answered, or it is answered with another id.
#[then(expr = "the competition {string} is answered with its id")]
async fn answered_with_its_id(world: &mut Accounts, name: String) {
    let id = world
        .competition_called(&name)
        .await
        .reference
        .id()
        .to_string();
    assert_eq!(world.competition_answered(&name).id, id);
}

/// Checks `name` is answered as archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).archived);
}

/// Checks `name` is answered as not archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).archived);
}

/// Checks `name` is answered with the slug `slug`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered with another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered with the slug {string}")]
fn answered_with_the_slug(world: &mut Accounts, name: String, slug: String) {
    assert_eq!(world.competition_answered(&name).slug, slug);
}

/// Checks `name` is answered as the kind of competition `kind` says.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition "([^"]*)" is answered as a (block|knockout|Swiss|test)$"#)]
fn answered_as_kind(world: &mut Accounts, name: String, kind: String) {
    assert_eq!(kind_said(&world.competition_answered(&name).kind), kind);
}

// What each kind has besides ---------------------------------------------------------------------

/// Checks `name` is answered as the best of `games`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as a knockout, or as the best of another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as the best of {int}")]
fn answered_best_of(world: &mut Accounts, name: String, games: u64) {
    let best_of = match &world.competition_answered(&name).kind {
        ListedKind::Block { best_of, .. }
        | ListedKind::Swiss { best_of }
        | ListedKind::Test { best_of, .. } => *best_of,
        ListedKind::Knockout { .. } => panic!("A knockout is the best of a number by round."),
    };
    assert_eq!(best_of, games);
}

/// Checks the block `name` is answered as played in `count` rounds.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a block, or it
/// is answered as played in another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as played in {int} rounds")]
fn answered_rounds(world: &mut Accounts, name: String, count: u64) {
    let ListedKind::Block { rounds, .. } = &world.competition_answered(&name).kind else {
        panic!("{name} was not answered as a block.");
    };
    assert_eq!(*rounds, count);
}

/// Checks the block `name` is answered as going by the tie break `code`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a block, or it
/// is answered as going by another tie break.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as going by the tie break {string}")]
fn answered_tie_break(world: &mut Accounts, name: String, code: String) {
    let ListedKind::Block { tie_break, .. } = &world.competition_answered(&name).kind else {
        panic!("{name} was not answered as a block.");
    };
    assert_eq!(*tie_break, code);
}

/// Checks the knockout `name` is answered with `places` places.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a knockout, or
/// it is answered with another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the knockout {string} is answered with {int} places")]
fn answered_places(world: &mut Accounts, name: String, places: u64) {
    assert_eq!(world.knockout_answered(&name).0, places);
}

/// Checks the round `ordinal` says of the knockout `name` is answered as the best of `games`.
///
/// # Panics
///
/// Where `ordinal` is not a round a scenario says, nothing has been listed yet, listing was
/// refused, `name` is not answered as a knockout, or it is answered without that round, or with it
/// the best of another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} round of the knockout {string} is answered as the best of {int}")]
fn answered_round_best_of(world: &mut Accounts, ordinal: String, name: String, games: u64) {
    assert_eq!(
        world
            .knockout_answered(&name)
            .1
            .get(round_index(&ordinal))
            .copied(),
        Some(games)
    );
}

/// Checks the knockout `name` is answered as having its players set by hand.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a knockout, or
/// it is answered as not having them set by hand.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the knockout {string} is answered as having its players set by hand")]
fn answered_set_by_hand(world: &mut Accounts, name: String) {
    assert!(world.knockout_answered(&name).2);
}

/// Checks the knockout `name` is answered as not having its players set by hand.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a knockout, or
/// it is answered as having them set by hand.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the knockout {string} is answered as not having its players set by hand")]
fn answered_not_set_by_hand(world: &mut Accounts, name: String) {
    assert!(!world.knockout_answered(&name).2);
}

/// Checks the knockout `name` is answered as taking nobody's losers.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a knockout, or
/// it is answered as taking somebody's losers.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the knockout {string} is answered as taking nobody's losers")]
fn answered_taking_nobody(world: &mut Accounts, name: String) {
    assert_eq!(world.knockout_answered(&name).3, None);
}

/// Checks the knockout `name` is answered as taking the losers of the round `ordinal` says of
/// `from`.
///
/// # Panics
///
/// Where the tournament looked at has no competition called `from`, `ordinal` is not a round a
/// scenario says, nothing has been listed yet, listing was refused, `name` is not answered as a
/// knockout, or it is answered as taking other losers, or none.
#[expect(
    clippy::cast_precision_loss,
    reason = "a round's index is at most 4, which a float holds exactly"
)]
#[then(
    expr = "the knockout {string} is answered as taking the losers of the {word} round of {string}"
)]
async fn answered_taking_losers(world: &mut Accounts, name: String, ordinal: String, from: String) {
    let id = world
        .competition_called(&from)
        .await
        .reference
        .id()
        .to_string();
    assert_eq!(
        world.knockout_answered(&name).3,
        Some((id, round_index(&ordinal) as f64))
    );
}

// How each is played and counted -----------------------------------------------------------------

/// Checks `name` is answered as played under handicap.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as not played under handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as played under handicap")]
fn answered_handicap(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).handicap);
}

/// Checks `name` is answered as not played under handicap.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as played under handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as not played under handicap")]
fn answered_not_handicap(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).handicap);
}

/// Checks `name` is answered as allowing drawn results.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as not allowing them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as allowing drawn results")]
fn answered_draws(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).draws_allowed);
}

/// Checks `name` is answered as not allowing drawn results.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as allowing them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as not allowing drawn results")]
fn answered_not_draws(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).draws_allowed);
}

/// Checks `name` is answered as counting towards the world rankings.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as not counting towards them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as counting towards the world rankings")]
fn answered_counting(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).world_rankings);
}

/// Checks `name` is answered as not counting towards the world rankings.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as counting towards them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as not counting towards the world rankings")]
fn answered_not_counting(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).world_rankings);
}

/// Checks `name` is answered as Advantage.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as not Advantage.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as Advantage")]
fn answered_advantage(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).advantage);
}

/// Checks `name` is answered as not Advantage.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as Advantage.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as not Advantage")]
fn answered_not_advantage(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).advantage);
}

/// Checks `name` is answered as played to at most `hoops` hoops.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as played to another most, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as played to at most {int} hoops")]
fn answered_most_hoops(world: &mut Accounts, name: String, hoops: u32) {
    assert_eq!(
        world.competition_answered(&name).maximum_hoops,
        Some(f64::from(hoops))
    );
}

/// Checks `name` is answered as played to no most hoops.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as played to a most.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as played to no most hoops")]
fn answered_no_most_hoops(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_answered(&name).maximum_hoops, None);
}

// What a test has besides ------------------------------------------------------------------------

impl Accounts {
    /// The names of the teams of the test called `name` among those answered, the first team's
    /// first.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or `name` is not answered as a test.
    fn test_teams_answered(&self, name: &str) -> Vec<String> {
        let ListedKind::Test { teams, .. } = self.test_answered(name) else {
            unreachable!("a test");
        };
        teams.iter().map(|team| team.name.clone()).collect()
    }
}

/// Checks the test `name` is answered with the first team `team`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered with another first team, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered with the first team {string}")]
fn answered_first_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(world.test_teams_answered(&name).first(), Some(&team));
}

/// Checks the test `name` is answered with the second team `team`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered with another second team, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered with the second team {string}")]
fn answered_second_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(world.test_teams_answered(&name).get(1), Some(&team));
}

/// Checks the test `name` is answered with the first team's short name `short_name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered with another first team's short name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered with the first team's short name {string}")]
fn answered_first_short_name(world: &mut Accounts, name: String, short_name: String) {
    let ListedKind::Test { teams, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(
        teams.first().map(|team| team.short_name.as_str()),
        Some(short_name.as_str())
    );
}

/// Checks the test `name` is answered with the second team's short name `short_name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered with another second team's short name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered with the second team's short name {string}")]
fn answered_second_short_name(world: &mut Accounts, name: String, short_name: String) {
    let ListedKind::Test { teams, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(
        teams.get(1).map(|team| team.short_name.as_str()),
        Some(short_name.as_str())
    );
}

/// Checks the test `name` is answered with the id of the team `team` in the place `ordinal` says.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `team`, `ordinal` is neither first
/// nor second, nothing has been listed yet, listing was refused, `name` is not answered as a test,
/// or it is answered with another id in that place, or none.
#[then(expr = "the test {string} is answered with the id of the {word} team {string}")]
async fn answered_team_id(world: &mut Accounts, name: String, ordinal: String, team: String) {
    let id = world
        .team_called(&team)
        .await
        .unwrap_or_else(|| panic!("No tournament has a team called {team}."))
        .id()
        .to_string();
    let place = match ordinal.as_str() {
        "first" => 0,
        "second" => 1,
        _ => panic!("A test has a first team and a second, not a {ordinal}."),
    };
    let ListedKind::Test { teams, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(teams.get(place).map(|each| each.id.clone()), Some(id));
}

/// Checks the test `name` is answered starting on `day`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered starting on another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered starting on {string}")]
fn answered_starting(world: &mut Accounts, name: String, day: String) {
    let ListedKind::Test { starts, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*starts, day);
}

/// Checks the test `name` is answered finishing on `day`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered finishing on another day.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered finishing on {string}")]
fn answered_finishing(world: &mut Accounts, name: String, day: String) {
    let ListedKind::Test { finishes, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*finishes, day);
}

/// Checks the test `name` is answered expected to have `count` matches.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered expected to have another number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered expected to have {int} matches")]
fn answered_expected(world: &mut Accounts, name: String, count: u64) {
    let ListedKind::Test {
        expected_matches, ..
    } = world.test_answered(&name)
    else {
        unreachable!("a test");
    };
    assert_eq!(*expected_matches, count);
}

/// Checks the test `name` is answered in the group `group_said`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered in another group, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered in the group {string}")]
fn answered_group(world: &mut Accounts, name: String, group_said: String) {
    let ListedKind::Test { group, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(group.as_deref(), Some(group_said.as_str()));
}

/// Checks the test `name` is answered in no group.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered in a group.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered in no group")]
fn answered_no_group(world: &mut Accounts, name: String) {
    let ListedKind::Test { group, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*group, None);
}

/// Checks the test `name` is answered as having games.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered as having none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered as having games")]
fn answered_having_games(world: &mut Accounts, name: String) {
    let ListedKind::Test { has_games, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert!(*has_games);
}

/// Checks the test `name` is answered as having no games.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered as a test, or it
/// is answered as having some.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the test {string} is answered as having no games")]
fn answered_no_games(world: &mut Accounts, name: String) {
    let ListedKind::Test { has_games, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert!(!*has_games);
}
