//! The steps of asking for a way back in, over the world of the application's features about
//! accounts: askings sent through the mediator asking is stood up in, over accounts found by their
//! address, which the scenario can have forget an account just after finding it. Included by the
//! steps of asking for a way back in.
use croquetscores_application::moments::shifted_by;
use croquetscores_application::operations::accounts::passwords::reset_password::ResetPassword;
use croquetscores_application::ports::email::emails_written::WrittenTo;
use croquetscores_domain::accounts::account::Account;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, a_key};

impl Accounts {
    // From the site's own website, unless the scenario said otherwise, and remembered, so that the
    // same asking can be sent again.
    /// Sends the mediator an asking for a way back in for `address`, with `request_id`, and keeps
    /// how it was answered.
    ///
    /// # Panics
    ///
    /// Where `request_id` is empty, or no part of the application has been stood up, or sending the
    /// asking through the mediator panics, as `Mediator::send` says.
    async fn ask_for_a_way_back_in(&mut self, request_id: String, address: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = ResetPassword::new(&request_id, &address, "en", &website, self.moment())
            .expect("an asking");
        // The address whose emails "that email" means.
        self.confirmations.address_in_hand = Some(address.trim().to_owned());
        self.confirmations.asking = Some((request_id, address));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }
}

// Written a few minutes ago, so that they are inside the hour whatever the scenario's moment is,
// and counted by the address's keyed hash, as an address with no account is.
/// Counts `times` emails as written to `address` in the last hour.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, or recording what was written
/// fails.
#[given(expr = "{string} has been written to {int} times in the last hour")]
async fn written_to(world: &mut Accounts, address: String, times: usize) {
    let whom = WrittenTo::EmailAddressHash(world.hash(&address));
    let at = shifted_by(world.moment(), -5 * 60 * 1000);
    for _ in 0..times {
        world
            .keeping()
            .record_written(&whom, "Email.RegisterInstead", at)
            .await;
    }
}

/// Has the account at `address` forgotten, in a request of its own, just after the next asking
/// finds it by its address.
///
/// # Panics
///
/// Where no account is found at `address`, or it cannot be read back, as `the_account_at` says, or
/// the lock on what finding an account does next is poisoned. Otherwise never in practice: only
/// where `Account::forget` does, and it says why it does not.
#[given(expr = "the account for {string} is forgotten just after it is found by its address")]
async fn forgotten_just_after(world: &mut Accounts, address: String) {
    let done = world.changed_later(&address, Account::forget).await;
    *world
        .confirmations
        .address_finding
        .0
        .lock()
        .expect("what the next does") = Some(done);
}

/// Asks for a way back in for `address`.
///
/// # Panics
///
/// Where the request id the next asking was given is empty, or no part of the application has been
/// stood up, or sending the asking through the mediator panics, as `Mediator::send` says.
#[given(expr = "a way back in is asked for {string}")]
#[when(expr = "a way back in is asked for {string}")]
async fn asked_for(world: &mut Accounts, address: String) {
    let request_id = world.next_request_id.take().unwrap_or_else(a_key);
    world.ask_for_a_way_back_in(request_id, address).await;
}

/// The next registration carries the id the asking was sent with: the address a form is sent to can
/// be written to carry any id.
///
/// # Panics
///
/// Where nothing has been asked yet.
#[given(expr = "the next registration carries the request id of that asking")]
fn next_registration_carries_the_askings_id(world: &mut Accounts) {
    let (request_id, _) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.next_request_id = Some(request_id);
}

// Each with a request id of its own, so that each is an asking of its own.
/// Asks for a way back in for `address` `times` times, and expects each done.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending the asking through the mediator
/// panics, as `Mediator::send` says, or an asking was refused.
#[given(expr = "a way back in has been asked for {string} {int} times")]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        world.ask_for_a_way_back_in(a_key(), address.clone()).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

/// Sends the last asking again, with the same request id.
///
/// # Panics
///
/// Where nothing has been asked yet, or no part of the application has been stood up, or sending
/// the asking through the mediator panics, as `Mediator::send` says.
#[when(expr = "the same asking is sent again")]
async fn sent_again(world: &mut Accounts) {
    let (request_id, address) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask_for_a_way_back_in(request_id, address).await;
}

#[when(expr = "an asking for a way back in is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = ResetPassword::new(
        "",
        "someone@example.com",
        "en",
        "croquetscores.com",
        world.moment(),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

/// Checks no email of the kind `kind` is queued.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, or an email of the kind `kind` is queued.
#[then(expr = "nothing of the kind {string} is queued")]
async fn nothing_of_the_kind(world: &mut Accounts, kind: String) {
    let emails = world.emails().await;
    assert!(
        !emails.iter().any(|email| email.kind == kind),
        "One is queued: {emails:?}"
    );
}

/// Checks the last two askings were answered the same.
///
/// # Panics
///
/// Where fewer than two answers came back, or the last two differ.
#[then(expr = "the two askings answer the same")]
fn the_two_answer_the_same(world: &mut Accounts) {
    let last: Vec<_> = world.outcomes.iter().rev().take(2).collect();
    assert_eq!(last.len(), 2, "{} answers came back.", last.len());
    assert_eq!(last[0], last[1]);
}
