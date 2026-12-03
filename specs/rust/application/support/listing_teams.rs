// The steps of listing a tournament's teams, over the world of the application's features about
// accounts and tournaments: listings sent through the mediator the application's tournaments are
// stood up in, of the tournament the scenario asks about, and what they answered, each team named
// by what it is called. Included by the steps of listing a tournament's teams.
use croquetscores_application::operations::tournaments::teams_of_tournament::{
    ListedTeam, TeamsOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn list_the_teams(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let outcome = self
            .mediator()
            .query(TeamsOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.teams_listed = self.answered_or_refused(outcome);
    }

    fn teams_answered(&self) -> &[ListedTeam] {
        self.tournaments
            .teams_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the teams was refused: {:?}", self.failure))
    }

    fn team_answered(&self, name: &str) -> &ListedTeam {
        self.teams_answered()
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }
}

// Listing ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the teams")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_teams(account.value()).await;
}

#[when(expr = "the reader signed in to that account lists the teams")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_teams(&account).await;
}

// What was answered ------------------------------------------------------------------------------

#[then(expr = "no teams are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.teams_answered(), &[]);
}

#[then(expr = "{int} teams are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.teams_answered().len(), count);
}

#[then(expr = "the team {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.team_answered(&name);
}

#[then(expr = "the first team answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .teams_answered()
            .first()
            .map(|team| team.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the last team answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world.teams_answered().last().map(|team| team.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the team {string} is answered with its id")]
async fn answered_with_its_id(world: &mut Accounts, name: String) {
    let id = world
        .team_called(&name)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
        .id()
        .to_string();
    assert_eq!(world.team_answered(&name).id, id);
}

#[then(expr = "the team {string} is answered known for short as {string}")]
fn answered_known_for_short_as(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.team_answered(&name).short_name, short_name);
}

#[then(expr = "the team {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.team_answered(&name).flag, Some(flag));
}

#[then(expr = "the team {string} is answered flying no flag")]
fn answered_flying_none(world: &mut Accounts, name: String) {
    assert_eq!(world.team_answered(&name).flag, None);
}

#[then(expr = "the team {string} is answered with the slug {string}")]
fn answered_with_the_slug(world: &mut Accounts, name: String, slug: String) {
    assert_eq!(world.team_answered(&name).slug, slug);
}

#[then(expr = "the team {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.team_answered(&name).archived);
}

#[then(expr = "the team {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.team_answered(&name).archived);
}

#[then(expr = "the team {string} is answered as in a test")]
fn answered_in_a_test(world: &mut Accounts, name: String) {
    assert!(world.team_answered(&name).in_a_test);
}

#[then(expr = "the team {string} is answered as in no test")]
fn answered_in_no_test(world: &mut Accounts, name: String) {
    assert!(!world.team_answered(&name).in_a_test);
}
