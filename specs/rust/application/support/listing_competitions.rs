// The steps of listing a tournament's competitions, over the world of the application's features
// about accounts and tournaments: listings sent through the mediator the application's tournaments
// are stood up in, of the tournament the scenario asks about, and what they answered, each
// competition named by what it is called. Included by the steps of listing a tournament's
// competitions.
use croquetscores_application::operations::tournaments::competitions_of_tournament::{
    CompetitionsOfTournament, ListedCompetition, ListedKind,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;

impl Accounts {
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

    fn competitions_answered(&self) -> &[ListedCompetition] {
        self.tournaments
            .competitions_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the competitions was refused: {:?}", self.failure))
    }

    fn competition_answered(&self, name: &str) -> &ListedCompetition {
        self.competitions_answered()
            .iter()
            .find(|competition| competition.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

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

    fn test_answered(&self, name: &str) -> &ListedKind {
        let kind = &self.competition_answered(name).kind;
        assert!(
            matches!(kind, ListedKind::Test { .. }),
            "{name} was answered as {kind:?}, not a test."
        );
        kind
    }
}

// The kind of a competition as a scenario says it.
fn kind_said(kind: &ListedKind) -> &'static str {
    match kind {
        ListedKind::Block { .. } => "block",
        ListedKind::Swiss { .. } => "Swiss",
        ListedKind::Knockout { .. } => "knockout",
        ListedKind::Test { .. } => "test",
    }
}

// Listing ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the competitions")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_competitions(account.value()).await;
}

#[when(expr = "the reader signed in to that account lists the competitions")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_competitions(&account).await;
}

#[when(expr = "the reader signed in to the account written as {string} lists the competitions")]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_competitions(&written).await;
}

// What was answered ------------------------------------------------------------------------------

#[then(expr = "no competitions are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.competitions_answered(), &[]);
}

#[then(expr = "the competition {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.competition_answered(&name);
}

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

#[then(expr = "the competition {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).archived);
}

#[then(expr = "the competition {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).archived);
}

#[then(expr = "the competition {string} is answered with the slug {string}")]
fn answered_with_the_slug(world: &mut Accounts, name: String, slug: String) {
    assert_eq!(world.competition_answered(&name).slug, slug);
}

#[then(regex = r#"^the competition "([^"]*)" is answered as a (block|knockout|Swiss|test)$"#)]
fn answered_as_kind(world: &mut Accounts, name: String, kind: String) {
    assert_eq!(kind_said(&world.competition_answered(&name).kind), kind);
}

// What each kind has besides ---------------------------------------------------------------------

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

#[then(expr = "the competition {string} is answered as played in {int} rounds")]
fn answered_rounds(world: &mut Accounts, name: String, count: u64) {
    let ListedKind::Block { rounds, .. } = &world.competition_answered(&name).kind else {
        panic!("{name} was not answered as a block.");
    };
    assert_eq!(*rounds, count);
}

#[then(expr = "the competition {string} is answered as going by the tie break {string}")]
fn answered_tie_break(world: &mut Accounts, name: String, code: String) {
    let ListedKind::Block { tie_break, .. } = &world.competition_answered(&name).kind else {
        panic!("{name} was not answered as a block.");
    };
    assert_eq!(*tie_break, code);
}

#[then(expr = "the knockout {string} is answered with {int} places")]
fn answered_places(world: &mut Accounts, name: String, places: u64) {
    assert_eq!(world.knockout_answered(&name).0, places);
}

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

#[then(expr = "the knockout {string} is answered as having its players set by hand")]
fn answered_set_by_hand(world: &mut Accounts, name: String) {
    assert!(world.knockout_answered(&name).2);
}

#[then(expr = "the knockout {string} is answered as not having its players set by hand")]
fn answered_not_set_by_hand(world: &mut Accounts, name: String) {
    assert!(!world.knockout_answered(&name).2);
}

#[then(expr = "the knockout {string} is answered as taking nobody's losers")]
fn answered_taking_nobody(world: &mut Accounts, name: String) {
    assert_eq!(world.knockout_answered(&name).3, None);
}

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

#[then(expr = "the competition {string} is answered as played under handicap")]
fn answered_handicap(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).handicap);
}

#[then(expr = "the competition {string} is answered as not played under handicap")]
fn answered_not_handicap(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).handicap);
}

#[then(expr = "the competition {string} is answered as allowing drawn results")]
fn answered_draws(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).draws_allowed);
}

#[then(expr = "the competition {string} is answered as not allowing drawn results")]
fn answered_not_draws(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).draws_allowed);
}

#[then(expr = "the competition {string} is answered as counting towards the world rankings")]
fn answered_counting(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).world_rankings);
}

#[then(expr = "the competition {string} is answered as not counting towards the world rankings")]
fn answered_not_counting(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).world_rankings);
}

#[then(expr = "the competition {string} is answered as Advantage")]
fn answered_advantage(world: &mut Accounts, name: String) {
    assert!(world.competition_answered(&name).advantage);
}

#[then(expr = "the competition {string} is answered as not Advantage")]
fn answered_not_advantage(world: &mut Accounts, name: String) {
    assert!(!world.competition_answered(&name).advantage);
}

#[then(expr = "the competition {string} is answered as played to at most {int} hoops")]
fn answered_most_hoops(world: &mut Accounts, name: String, hoops: u32) {
    assert_eq!(
        world.competition_answered(&name).maximum_hoops,
        Some(f64::from(hoops))
    );
}

#[then(expr = "the competition {string} is answered as played to no most hoops")]
fn answered_no_most_hoops(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_answered(&name).maximum_hoops, None);
}

// What a test has besides ------------------------------------------------------------------------

impl Accounts {
    fn test_teams_answered(&self, name: &str) -> Vec<String> {
        let ListedKind::Test { teams, .. } = self.test_answered(name) else {
            unreachable!("a test");
        };
        teams.iter().map(|team| team.name.clone()).collect()
    }
}

#[then(expr = "the test {string} is answered with the first team {string}")]
fn answered_first_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(world.test_teams_answered(&name).first(), Some(&team));
}

#[then(expr = "the test {string} is answered with the second team {string}")]
fn answered_second_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(world.test_teams_answered(&name).get(1), Some(&team));
}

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

#[then(expr = "the test {string} is answered starting on {string}")]
fn answered_starting(world: &mut Accounts, name: String, day: String) {
    let ListedKind::Test { starts, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*starts, day);
}

#[then(expr = "the test {string} is answered finishing on {string}")]
fn answered_finishing(world: &mut Accounts, name: String, day: String) {
    let ListedKind::Test { finishes, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*finishes, day);
}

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

#[then(expr = "the test {string} is answered in the group {string}")]
fn answered_group(world: &mut Accounts, name: String, group_said: String) {
    let ListedKind::Test { group, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(group.as_deref(), Some(group_said.as_str()));
}

#[then(expr = "the test {string} is answered in no group")]
fn answered_no_group(world: &mut Accounts, name: String) {
    let ListedKind::Test { group, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert_eq!(*group, None);
}

#[then(expr = "the test {string} is answered as having games")]
fn answered_having_games(world: &mut Accounts, name: String) {
    let ListedKind::Test { has_games, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert!(*has_games);
}

#[then(expr = "the test {string} is answered as having no games")]
fn answered_no_games(world: &mut Accounts, name: String) {
    let ListedKind::Test { has_games, .. } = world.test_answered(&name) else {
        unreachable!("a test");
    };
    assert!(!*has_games);
}
