//! The steps of listing a tournament's teams, over the world of the application's features about
//! accounts and tournaments: listings sent through the mediator the application's tournaments are
//! stood up in, of the tournament the scenario asks about, and what they answered, each team named
//! by what it is called. Included by the steps of listing a tournament's teams.
use croquetscores_application::operations::tournaments::its_teams::teams_of_tournament::{
    ListedTeam, TeamsOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Lists the teams of the tournament asked about as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario asks about no tournament, no part of the application has been stood up,
    /// or the mediator panics on the listing.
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

    /// The teams answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn teams_answered(&self) -> &[ListedTeam] {
        self.tournaments
            .teams_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the teams was refused: {:?}", self.failure))
    }

    /// The team called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no team called `name` was
    /// answered.
    fn team_answered(&self, name: &str) -> &ListedTeam {
        self.teams_answered()
            .iter()
            .find(|team| team.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }
}

// Listing ---------------------------------------------------------------------------------------

/// Lists the teams as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario asks about no tournament, no part of
/// the application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to the account for {string} lists the teams")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_teams(account.value()).await;
}

/// Lists the teams as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario asks about no tournament, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the teams")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_teams(&account).await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks no teams are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any team is answered.
#[then(expr = "no teams are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.teams_answered(), &[]);
}

/// Checks how many teams are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} teams are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.teams_answered().len(), count);
}

/// Checks the team `name` is answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.team_answered(&name);
}

/// Checks the first team answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another team, or none, is answered
/// first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks the last team answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another team, or none, is answered
/// last.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last team answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world.teams_answered().last().map(|team| team.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the team `name` is answered with its id.
///
/// # Panics
///
/// Where no tournament the scenario created has a team called `name`, nothing has been listed yet,
/// listing was refused, `name` is not answered, or it is answered with another id.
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

/// Checks `name` is answered known for short as `short_name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered known for short as something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered known for short as {string}")]
fn answered_known_for_short_as(world: &mut Accounts, name: String, short_name: String) {
    assert_eq!(world.team_answered(&name).short_name, short_name);
}

/// Checks `name` is answered flying the flag `flag`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered flying another flag, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.team_answered(&name).flag, Some(flag));
}

/// Checks `name` is answered flying no flag.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered flying a flag.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered flying no flag")]
fn answered_flying_none(world: &mut Accounts, name: String) {
    assert_eq!(world.team_answered(&name).flag, None);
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
#[then(expr = "the team {string} is answered with the slug {string}")]
fn answered_with_the_slug(world: &mut Accounts, name: String, slug: String) {
    assert_eq!(world.team_answered(&name).slug, slug);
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
#[then(expr = "the team {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.team_answered(&name).archived);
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
#[then(expr = "the team {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.team_answered(&name).archived);
}

/// Checks `name` is answered as in a test.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as in no test.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered as in a test")]
fn answered_in_a_test(world: &mut Accounts, name: String) {
    assert!(world.team_answered(&name).in_a_test);
}

/// Checks `name` is answered as in no test.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or it is
/// answered as in a test.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} is answered as in no test")]
fn answered_in_no_test(world: &mut Accounts, name: String) {
    assert!(!world.team_answered(&name).in_a_test);
}
