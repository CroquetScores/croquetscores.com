//! The steps of asking for the tournaments of the account the reader is signed in to, over the
//! world of the application's features about accounts and tournaments: askings sent through the
//! mediator the application's tournaments are stood up in, and what they answered. Included by the
//! steps of asking for an account's tournaments.
use croquetscores_application::operations::tournaments::itself::tournaments_of_account::{
    TournamentOfAccount, TournamentsOfAccount,
};
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the tournaments of `account` on `website` in `year`, and keeps what was answered or
    /// why it was refused.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_tournaments_of(&mut self, account: String, website: &str, year: i32) {
        let outcome = self
            .mediator()
            .query(TournamentsOfAccount {
                account,
                website: website.to_owned(),
                year,
            })
            .await;
        self.tournaments.of_account = self.answered_or_refused(outcome);
    }

    /// The tournaments answered, once asking was not refused: a step reading them from a refused
    /// request would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_tournaments_of_account_answered(&self) -> &[TournamentOfAccount] {
        self.tournaments
            .of_account
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    /// The tournament called `name` the last asking answered.
    ///
    /// # Panics
    ///
    /// Where `name` is not answered, nothing has been asked yet, or the last asking was refused.
    fn the_tournament_of_account_called(&self, name: &str) -> &TournamentOfAccount {
        let answered = self.the_tournaments_of_account_answered();
        answered
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} is not among {answered:?}."))
    }
}

/// Asks for the tournaments on `croquetscores.com` in `year` of the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no part of the
/// application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments of the account for {string} in {int} are asked for")]
async fn asked_for(world: &mut Accounts, address: String, year: i32) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

/// Asks for the tournaments on `website` in `year` of the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no part of the
/// application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments of the account for {string} on {string} in {int} are asked for")]
async fn asked_for_on(world: &mut Accounts, address: String, website: String, year: i32) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_the_tournaments_of(account, &website, year)
        .await;
}

// A forgotten account is no longer found by its address, so it is named by the id taken hold of
// before it was forgotten.
/// Asks for the tournaments on `croquetscores.com` in `year` of the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no part of the application has been stood up, or the
/// mediator panics on the asking.
#[when(expr = "the tournaments of the account taken hold of in {int} are asked for")]
async fn asked_for_the_one_held(world: &mut Accounts, year: i32) {
    let account = world.account_held();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

/// Asks for the tournaments on `croquetscores.com` in `year` of the account written as `written`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments of the account written as {string} in {int} are asked for")]
async fn asked_for_written_as(world: &mut Accounts, written: String, year: i32) {
    world
        .ask_for_the_tournaments_of(written, "croquetscores.com", year)
        .await;
}

/// Asks for the tournaments on `croquetscores.com` in `year` of an account there is not.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments of an account there is not in {int} are asked for")]
async fn asked_for_nobody(world: &mut Accounts, year: i32) {
    let account = AccountId::mint().value().to_owned();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

/// Checks the account's tournament `name` is answered.
///
/// # Panics
///
/// Where `name` is not answered, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account's tournament {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.the_tournament_of_account_called(&name);
}

/// Checks the account's tournament `name` is not answered.
///
/// # Panics
///
/// Where `name` is answered, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account's tournament {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    let answered = world.the_tournaments_of_account_answered();
    assert!(
        !answered.iter().any(|each| each.name == name),
        "{name} is among {answered:?}."
    );
}

/// Checks no tournament of the account is answered.
///
/// # Panics
///
/// Where any is answered, nothing has been asked yet, or the last asking was refused.
#[then(expr = "no tournament of the account is answered")]
fn none_answered(world: &mut Accounts) {
    let answered = world.the_tournaments_of_account_answered();
    assert!(answered.is_empty(), "Answered: {answered:?}.");
}

/// Checks the account's part in the tournament `name`.
///
/// # Panics
///
/// Where it is answered as another part, `name` is not answered, nothing has been asked yet, or the
/// last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account's part in the tournament {string} is {string}")]
fn part_is(world: &mut Accounts, name: String, part: String) {
    assert_eq!(
        world.the_tournament_of_account_called(&name).part.code(),
        part
    );
}
