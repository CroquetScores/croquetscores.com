//! The steps of listing a tournament's scorers, over the world of the application's features about
//! accounts and tournaments: listings asked through the mediator the application's tournaments are
//! stood up in, about the tournament the scenario looks at, and what they answered, each scorer
//! found by its account's id. Included by the steps of listing the scorers.
use croquetscores_application::operations::tournaments::its_people::scorers_of_tournament::{
    ListedScorer, ScorersOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Lists the scorers of the tournament asked about as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote the tournament asked about nor looks at one, no part of the
    /// application has been stood up, or the mediator panics on the listing.
    async fn list_the_scorers(&mut self, account: &str) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        let outcome = self
            .mediator()
            .query(ScorersOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.scorers_listed = self.answered_or_refused(outcome);
    }

    /// The scorers answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn the_scorers_listed(&self) -> &[ListedScorer] {
        self.tournaments
            .scorers_listed
            .as_deref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }

    /// The scorer answered for the account registered at `address`, or nothing.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, nothing has been listed yet, or listing was
    /// refused.
    fn the_scorer_answered(&self, address: &str) -> Option<&ListedScorer> {
        let id = self.account_id_for(address);
        self.the_scorers_listed()
            .iter()
            .find(|scorer| scorer.id == id.value())
    }
}

/// Lists the scorers of the tournament as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario neither wrote the tournament asked
/// about nor looks at one, no part of the application has been stood up, or the mediator panics on
/// the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the scorers of the tournament"
)]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_scorers(account.value()).await;
}

/// Lists the scorers of the tournament as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario neither wrote the tournament asked about
/// nor looks at one, no part of the application has been stood up, or the mediator panics on the
/// listing.
#[when(expr = "the reader signed in to that account lists the scorers of the tournament")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_scorers(&account).await;
}

/// Lists the scorers of the tournament as the account written as `written`.
///
/// # Panics
///
/// Where the scenario neither wrote the tournament asked about nor looks at one, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account written as {string} lists the scorers of the tournament"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_scorers(&written).await;
}

/// Checks the account for `address` is answered as a scorer.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or that account is not answered as a scorer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is answered as a scorer")]
fn answered(world: &mut Accounts, address: String) {
    assert!(
        world.the_scorer_answered(&address).is_some(),
        "The account for {address} is not answered."
    );
}

/// Checks the account for `address` is not answered as a scorer.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or that account is answered as a scorer.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is not answered as a scorer")]
fn not_answered(world: &mut Accounts, address: String) {
    assert_eq!(world.the_scorer_answered(&address), None);
}

/// Checks the account for `address` is the first scorer answered.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or another scorer, or none, is answered first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is the first scorer answered")]
fn answered_first(world: &mut Accounts, address: String) {
    let id = world.account_id_for(&address);
    assert_eq!(
        world
            .the_scorers_listed()
            .first()
            .map(|scorer| scorer.id.as_str()),
        Some(id.value())
    );
}

/// Checks how many scorers are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} scorer(s) is/are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_scorers_listed().len(), count);
}

/// Checks the scorer answered for `address` is named `name`.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a scorer, or it is answered with another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the scorer answered for {string} is named {string}")]
fn answered_named(world: &mut Accounts, address: String, name: String) {
    let scorer = world
        .the_scorer_answered(&address)
        .unwrap_or_else(|| panic!("The account for {address} is not answered."));
    assert_eq!(scorer.name, name);
}
