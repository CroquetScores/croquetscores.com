//! The steps of asking for the years of the tournaments of the account the reader is signed in to,
//! over the world of the application's features about accounts and tournaments: askings sent
//! through the mediator the application's tournaments are stood up in, and what they answered. What
//! the years answered are is said by the steps of asking for a website's years, in
//! `listing_tournament_years.rs`, which read the same answer. Included by the steps of asking for
//! an account's years.
use croquetscores_application::operations::tournaments::itself::tournament_years_of_account::TournamentYearsOfAccount;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the years of the tournaments of `account` on `website`, and keeps what was
    /// answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_years_of(&mut self, account: String, website: &str) {
        let outcome = self
            .mediator()
            .query(TournamentYearsOfAccount {
                account,
                website: website.to_owned(),
            })
            .await;
        self.tournaments.years = self.answered_or_refused(outcome);
    }
}

/// Asks for the years of the tournaments of the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, no part of the application has been stood up, or
/// the mediator panics on the asking.
#[when(expr = "the years of the tournaments of the account for {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_the_years_of(account, "croquetscores.com")
        .await;
}

/// Asks for the years of the tournaments on `website` of the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, no part of the application has been stood up, or
/// the mediator panics on the asking.
#[when(expr = "the years of the tournaments of the account for {string} on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, address: String, website: String) {
    let account = world.account_id_for(&address).value().to_owned();
    world.ask_for_the_years_of(account, &website).await;
}

// A forgotten account is no longer found by its address, so it is named by the id taken hold of
// before it was forgotten.
/// Asks for the years of the tournaments of the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no part of the application has been stood up, or the
/// mediator panics on the asking.
#[when(expr = "the years of the tournaments of the account taken hold of are asked for")]
async fn asked_for_the_one_held(world: &mut Accounts) {
    let account = world.account_held();
    world
        .ask_for_the_years_of(account, "croquetscores.com")
        .await;
}

/// Asks for the years of the tournaments of the account written as `written`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the years of the tournaments of the account written as {string} are asked for")]
async fn asked_for_written_as(world: &mut Accounts, written: String) {
    world
        .ask_for_the_years_of(written, "croquetscores.com")
        .await;
}

/// Asks for the years of the tournaments of an account there is not.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the years of the tournaments of an account there is not are asked for")]
async fn asked_for_nobody(world: &mut Accounts) {
    let account = AccountId::mint().value().to_owned();
    world
        .ask_for_the_years_of(account, "croquetscores.com")
        .await;
}
