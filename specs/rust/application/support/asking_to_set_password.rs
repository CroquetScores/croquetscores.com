//! The steps of asking for a link to set a password, over the world of the application's features
//! about accounts: askings sent through the mediator asking is stood up in. Included by the steps
//! of asking to set a password.
use croquetscores_application::operations::accounts::ask_to_set_password::AskToSetPassword;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, a_key};

impl Accounts {
    /// Asks for a link to set the password of `account`, in the request `request_id`.
    ///
    /// From the site's own website, unless the scenario said otherwise, and remembered, so that the
    /// same asking can be sent again.
    ///
    /// # Panics
    ///
    /// Where `request_id` is blank, no part of the application has been stood up, or sending the
    /// asking panics, as `Mediator::send` says.
    async fn ask_to_set_password(&mut self, request_id: String, account: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = AskToSetPassword::new(&request_id, &account, "en", &website, self.moment())
            .expect("an asking");
        self.confirmations.asking = Some((request_id, account));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }
}

/// Asks for a link to set a password as the reader signed in to the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, the request id the scenario gave is blank, or sending
/// the asking panics, as `Accounts::ask_to_set_password` says.
#[given(
    expr = "setting a password has been asked for by the reader signed in to the account for {string}"
)]
#[when(
    expr = "setting a password is asked for by the reader signed in to the account for {string}"
)]
async fn asked_for_the_account_for(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    let request_id = world.next_request_id.take().unwrap_or_else(a_key);
    world.ask_to_set_password(request_id, account).await;
}

// Each with a request id of its own, so that each is an asking of its own.
/// Asks for a link to set a password `times` times as the reader signed in to the account at
/// `address`.
///
/// # Panics
///
/// Where there is no account at `address`, an asking is refused, or sending one panics, as
/// `Accounts::ask_to_set_password` says.
#[given(
    expr = "setting a password has been asked for by the reader signed in to the account for {string} {int} times"
)]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    for _ in 0..times {
        world.ask_to_set_password(a_key(), account.clone()).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

/// Checks no email has been counted as written to the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, something is counted as written to it, or the
/// scenario's database cannot be reached, as `KeepsAccounts::written_to` says.
#[then(expr = "nothing has been counted as written to that account")]
async fn nothing_counted(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    let written = world.keeping().written_to().await;
    assert!(
        !written.iter().any(|whom| whom.contains(&account)),
        "Something is counted against it: {written:?}"
    );
}

/// Asks for a link to set a password as the reader signed in to the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or sending the asking panics, as
/// `Accounts::ask_to_set_password` says.
#[when(expr = "setting a password is asked for by the reader signed in to that account")]
async fn asked_for_that_account(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.ask_to_set_password(a_key(), account).await;
}

/// An account nobody has, taken hold of, so that what was counted against it can be looked for.
///
/// # Panics
///
/// Where sending the asking panics, as `Accounts::ask_to_set_password` says.
#[when(expr = "setting a password is asked for by the reader signed in to an account nobody has")]
async fn asked_for_nobody(world: &mut Accounts) {
    let account = AccountId::mint().value().to_owned();
    world.confirmations.held = Some(account.clone());
    world.ask_to_set_password(a_key(), account).await;
}

/// Asks for a link to set a password as the reader signed in to the account written as `account`.
///
/// # Panics
///
/// Where sending the asking panics, as `Accounts::ask_to_set_password` says.
#[when(
    expr = "setting a password is asked for by the reader signed in to the account written as {string}"
)]
async fn asked_for_written_as(world: &mut Accounts, account: String) {
    world.ask_to_set_password(a_key(), account).await;
}

/// Sends the last asking to set a password again, in the same request.
///
/// # Panics
///
/// Where nothing has been asked yet, or sending the asking panics, as
/// `Accounts::ask_to_set_password` says.
#[when(expr = "the same asking to set a password is sent again")]
async fn sent_again(world: &mut Accounts) {
    let (request_id, account) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask_to_set_password(request_id, account).await;
}

#[when(expr = "an asking to set a password is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = AskToSetPassword::new(
        "",
        AccountId::mint().value(),
        "en",
        "croquetscores.com",
        world.moment(),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}
