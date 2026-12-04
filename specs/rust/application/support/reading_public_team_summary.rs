// The steps of reading a tournament's team summary, over the world of the application's features
// about accounts and tournaments: askings sent through the mediator the application's tournaments
// are stood up in, by the tournament's address, with nobody signed in, and what they answered:
// each team by its name, and the teams ranked by their places. A group's page answers its teams as
// the summary does, so these read them of a group answered as well. What every page says of its
// tournament is in reading_tournament_pages.rs. Included by the steps of reading a tournament's
// team summary and a group of its tests.
use croquetscores_application::operations::tournaments::public_group_of_tournament::GroupToRead;
use croquetscores_application::operations::tournaments::public_team_summary_of_tournament::{
    PublicTeamSummaryOfTournament, TeamSummaryToRead,
};
use croquetscores_application::operations::tournaments::team_standings::TeamStanding;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_team_summary(&mut self, address: &str) {
        let outcome = self
            .mediator()
            .query(PublicTeamSummaryOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn team_summary(&self) -> &TeamSummaryToRead {
        self.page_answered_if::<TeamSummaryToRead>()
            .or_else(|| {
                self.page_answered_if::<GroupToRead>()
                    .map(|group| &group.summary)
            })
            .expect("The page read was neither a team summary nor a group.")
    }

    fn team_of_the_summary(&self, name: &str) -> &TeamStanding {
        self.team_summary()
            .teams
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("No team called {name} is answered in the summary."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the summary of the teams of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_team_summary(&address).await;
}

// Its teams ---------------------------------------------------------------------------------------

#[then(expr = "the team {string} is answered in the summary known for short as {string}")]
fn known_for_short(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.team_of_the_summary(&name).short_name, short_name);
}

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

#[then(expr = "{int} teams are answered in the summary")]
fn so_many_teams(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_summary().teams.len(), count);
}

// One count of a team's, named as the feature names it.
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

#[then(expr = "the summary is answered with no test of matches the best of more than 1")]
fn no_best_of_more_than_one(world: &mut Accounts) {
    assert!(!world.team_summary().best_of_more_than_one);
}

#[then(expr = "the summary is answered with a test of matches the best of more than 1")]
fn a_best_of_more_than_one(world: &mut Accounts) {
    assert!(world.team_summary().best_of_more_than_one);
}

#[then(expr = "the summary is answered as showing net matches and net games")]
fn shows_nets(world: &mut Accounts) {
    assert!(world.team_summary().shows_nets);
}

#[then(expr = "the summary is answered as not showing net matches and net games")]
fn does_not_show_nets(world: &mut Accounts) {
    assert!(!world.team_summary().shows_nets);
}

// The teams ranked --------------------------------------------------------------------------------

#[then(expr = "the {word} team of the summary ranked is {string}")]
fn ranked(world: &mut Accounts, which: String, name: String) {
    let id = &world.team_of_the_summary(&name).id;
    assert_eq!(world.team_summary().ranked.get(place(&which)), Some(id));
}

#[then(expr = "{int} teams are ranked in the summary")]
fn so_many_ranked(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_summary().ranked.len(), count);
}
