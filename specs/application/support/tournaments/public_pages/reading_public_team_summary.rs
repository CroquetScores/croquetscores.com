//! The steps of reading a tournament's team summary, over the world of the application's features
//! about accounts and tournaments: askings sent through the mediator the application's tournaments
//! are stood up in, by the tournament's address, with nobody signed in, and what they answered:
//! each team by its name, and the teams ranked by their places. A group's page answers its teams as
//! the summary does, so these read them of a group answered as well. What every page says of its
//! tournament is in `reading_tournament_pages.rs`. Included by the steps of reading a tournament's
//! team summary and a group of its tests.
use croquetscores_application::operations::tournaments::public_pages::public_group_of_tournament::GroupToRead;
use croquetscores_application::operations::tournaments::public_pages::public_team_summary_of_tournament::{
    PublicTeamSummaryOfTournament, TeamSummaryToRead,
};
use croquetscores_application::operations::tournaments::its_competitions::team_standings::TeamStanding;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks the mediator for the summary of the teams of the tournament at `address`, and keeps
    /// what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or asking the mediator panics, as
    /// `Mediator::query` says.
    async fn read_the_team_summary(&mut self, address: &str) {
        let outcome = self
            .page_asked_for(PublicTeamSummaryOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The summary of the teams the page last read answered, of a team summary or of a group.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page read was neither a team summary nor a group.
    fn team_summary(&self) -> &TeamSummaryToRead {
        self.page_answered_if::<TeamSummaryToRead>()
            .or_else(|| {
                self.page_answered_if::<GroupToRead>()
                    .map(|group| &group.summary)
            })
            .expect("The page read was neither a team summary nor a group.")
    }

    /// The team called `name` in the summary answered.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page read was neither a team summary nor a group, or no
    /// team called `name` is answered in the summary.
    fn team_of_the_summary(&self, name: &str) -> &TeamStanding {
        self.team_summary()
            .teams
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("No team called {name} is answered in the summary."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the summary of the teams of the tournament at `address`, and counts what it asks of the
/// database.
///
/// # Panics
///
/// Where the page is refused, no part of the application has been stood up, or the asking panics on
/// its way through the mediator, as `Mediator::query` says.
#[given(
    expr = "the questions asked of the database for the summary of the teams of the tournament at {string} are counted"
)]
async fn questions_counted(world: &mut Accounts, address: String) {
    world.read_the_team_summary(&address).await;
    world.questions_are_counted();
}

/// Asks for the summary of the teams of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or asking the mediator panics, as
/// `Mediator::query` says.
#[when(expr = "the summary of the teams of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_team_summary(&address).await;
}

// Its teams ---------------------------------------------------------------------------------------

/// Checks the name a team of the summary is known by for short.
///
/// # Panics
///
/// Where no team summary or group was answered, no team called `name` is answered in the summary,
/// or it is known for short by another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered in the summary known for short as {string}")]
fn known_for_short(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.team_of_the_summary(&name).short_name, short_name);
}

/// Checks which team is answered at a place in the summary.
///
/// # Panics
///
/// Where no team summary or group was answered, `which` is no place in a list, or another team, or
/// none, is answered at that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team answered in the summary is {string}")]
fn team_in_place(world: &mut Accounts, which: String, name: String) {
    assert_eq!(
        world
            .team_summary()
            .teams
            .get(place(&which))
            .map(|team| team.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks how many teams are answered in the summary.
///
/// # Panics
///
/// Where no team summary or group was answered, or another number of teams are answered.
#[then(expr = "{int} teams are answered in the summary")]
fn so_many_teams(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_summary().teams.len(), count);
}

/// One count of a team's, named as the feature names it.
///
/// # Panics
///
/// Where no team summary or group was answered, no team called `name` is answered in the summary,
/// the count is none the step knows, or the team is answered with another count.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the team "([^"]*)" is answered in the summary with (-?\d+) (tests? won|tests? lost|tests? drawn|match(?:es)? won|match(?:es)? lost|games? won|games? lost|hoops for|hoops against|net match(?:es)?|net games?|net hoops)$"#
)]
fn team_count(world: &mut Accounts, name: String, count: i64, what: String) {
    let team = world.team_of_the_summary(&name);
    let answered = match what.as_str() {
        "test won" | "tests won" => team.tests_won,
        "test lost" | "tests lost" => team.tests_lost,
        "test drawn" | "tests drawn" => team.tests_drawn,
        "match won" | "matches won" => team.matches_won,
        "match lost" | "matches lost" => team.matches_lost,
        "game won" | "games won" => team.games_won,
        "game lost" | "games lost" => team.games_lost,
        "hoops for" => team.hoops_for,
        "hoops against" => team.hoops_against,
        "net match" | "net matches" => team.net_matches(),
        "net game" | "net games" => team.net_games(),
        "net hoops" => team.net_hoops(),
        other => panic!("{other} is nothing a team is answered with."),
    };
    assert_eq!(answered, count);
}

// The summary -------------------------------------------------------------------------------------

/// Checks the summary has no test of matches the best of more than one.
///
/// # Panics
///
/// Where no team summary or group was answered, or the summary is answered with a test of matches
/// the best of more than one.
#[then(expr = "the summary is answered with no test of matches the best of more than 1")]
fn no_best_of_more_than_one(world: &mut Accounts) {
    assert!(!world.team_summary().best_of_more_than_one);
}

/// Checks the summary has a test of matches the best of more than one.
///
/// # Panics
///
/// Where no team summary or group was answered, or the summary is answered with no test of matches
/// the best of more than one.
#[then(expr = "the summary is answered with a test of matches the best of more than 1")]
fn a_best_of_more_than_one(world: &mut Accounts) {
    assert!(world.team_summary().best_of_more_than_one);
}

/// Checks the summary shows net matches and net games.
///
/// # Panics
///
/// Where no team summary or group was answered, or the summary is answered as not showing them.
#[then(expr = "the summary is answered as showing net matches and net games")]
fn shows_nets(world: &mut Accounts) {
    assert!(world.team_summary().shows_nets);
}

/// Checks the summary does not show net matches and net games.
///
/// # Panics
///
/// Where no team summary or group was answered, or the summary is answered as showing them.
#[then(expr = "the summary is answered as not showing net matches and net games")]
fn does_not_show_nets(world: &mut Accounts) {
    assert!(!world.team_summary().shows_nets);
}

// The teams ranked --------------------------------------------------------------------------------

/// Checks which team the summary ranks at a place.
///
/// # Panics
///
/// Where no team summary or group was answered, no team called `name` is answered in the summary,
/// `which` is no place in a list, or another team, or none, is ranked at that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the summary ranked is {string}")]
fn ranked(world: &mut Accounts, which: String, name: String) {
    let id = &world.team_of_the_summary(&name).id;
    assert_eq!(world.team_summary().ranked.get(place(&which)), Some(id));
}

/// Checks how many teams the summary ranks.
///
/// # Panics
///
/// Where no team summary or group was answered, or another number of teams are ranked.
#[then(expr = "{int} teams are ranked in the summary")]
fn so_many_ranked(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_summary().ranked.len(), count);
}
