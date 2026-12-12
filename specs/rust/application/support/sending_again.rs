//! The steps of sending the link to confirm an email address again, over the world of the
//! application's features about accounts and registering's steps: its handler is put in the
//! mediator registering is stood up in, so that confirming, stood up beside it, reads the links it
//! sends. Included by the steps of sending the link again.
use croquetscores_application::operations::accounts::send_confirmation_link_again::SendConfirmationLinkAgain;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{given, when};

use crate::accounts::{Accounts, a_key};

impl Accounts {
    /// The id of the account found at `address`, as it is written.
    ///
    /// # Panics
    ///
    /// Where no account is found at `address`, or `address` is not an email address; or where
    /// nothing keeps accounts, or looking for the account or reading it back fails.
    async fn id_for(&self, address: &str) -> String {
        self.account_at(address)
            .await
            .unwrap_or_else(|| panic!("There is no account for {address}."))
            .id()
            .value()
            .to_owned()
    }

    // From the site's own website, unless the scenario said otherwise.
    /// Sends the asking `request_id` for the link to be sent again to the account written as
    /// `account`, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where `request_id` is empty; or where no part of the application has been stood up, or a
    /// behaviour or the handler panics on the request, as `Mediator::send` says.
    async fn ask(&mut self, request_id: String, account: String) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command =
            SendConfirmationLinkAgain::new(&request_id, &account, "en", &website, self.moment())
                .expect("an asking");
        self.confirmations.asking = Some((request_id, account));
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }

    /// Asked for the account at `address`, which is the address whose emails "that email" then
    /// means, with a request id of its own.
    ///
    /// # Panics
    ///
    /// Where no account is found at `address`, as `id_for` says, or the asking cannot be sent, as
    /// `ask` says.
    async fn ask_for(&mut self, address: &str) {
        self.confirmations.address_in_hand = Some(address.to_owned());
        let account = self.id_for(address).await;
        let request_id = self.next_request_id.take().unwrap_or_else(a_key);
        self.ask(request_id, account).await;
    }
}

/// Asks for the link to be sent again to the account at `address`.
///
/// # Panics
///
/// Where no account is found at `address`, or the asking cannot be sent, as `ask_for` says.
#[given(expr = "sending the link again is asked for the account for {string}")]
#[when(expr = "sending the link again is asked for the account for {string}")]
async fn asked_for_the_account_for(world: &mut Accounts, address: String) {
    world.ask_for(&address).await;
}

#[given(expr = "the asking is from {string}")]
fn the_asking_is_from(world: &mut Accounts, website: String) {
    world.confirmations.asking_from = Some(website);
}

/// Asks for the link to be sent again to an account nobody has.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
#[when(expr = "sending the link again is asked for an account nobody has")]
async fn asked_for_nobody(world: &mut Accounts) {
    world
        .ask(a_key(), AccountId::mint().value().to_owned())
        .await;
}

/// Asks for the link to be sent again to the account written as `account`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// request, as `Mediator::send` says.
#[when(expr = "sending the link again is asked for the account written as {string}")]
async fn asked_for_written_as(world: &mut Accounts, account: String) {
    world.ask(a_key(), account).await;
}

#[when(expr = "an asking is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = SendConfirmationLinkAgain::new(
        "",
        AccountId::mint().value(),
        "en",
        "croquetscores.com",
        world.moment(),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

// Each with a request id of its own, so that each is an asking of its own.
/// Asks `times` times for the link to be sent again to the account at `address`.
///
/// # Panics
///
/// Where an asking is refused, or no account is found at `address`; or where the asking cannot be
/// sent, as `ask` says.
#[given(expr = "sending the link again has been asked for the account for {string} {int} times")]
async fn asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        world.ask_for(&address).await;
        assert_eq!(world.failure, None, "Asking was refused.");
    }
}

/// Takes hold of the account at `address`.
///
/// # Panics
///
/// Where no account is found at `address`, as `id_for` says.
#[given(expr = "the account for {string} is taken hold of")]
async fn taken_hold_of(world: &mut Accounts, address: String) {
    world.confirmations.held = Some(world.id_for(&address).await);
}

/// Asks for the link to be sent again to the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of; or where no part of the application has been stood up,
/// or a behaviour or the handler panics on the request, as `Mediator::send` says.
#[when(expr = "sending the link again is asked for that account")]
async fn asked_for_that_account(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.ask(a_key(), account).await;
}

/// Sends the last asking again, with its request id.
///
/// # Panics
///
/// Where nothing has been asked yet; or where no part of the application has been stood up, or a
/// behaviour or the handler panics on the request, as `Mediator::send` says.
#[when(expr = "it is asked again with the same request id")]
async fn asked_again(world: &mut Accounts) {
    let (request_id, account) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.ask(request_id, account).await;
}

// The next asking carries the id the last one did, whatever it asks for: a retry only where it asks
// for what the last one asked for.
/// Gives the next asking the request id the last one carried.
///
/// # Panics
///
/// Where nothing has been asked yet.
#[given(expr = "the next asking carries the same request id")]
fn the_next_carries_the_same_id(world: &mut Accounts) {
    let (request_id, _) = world
        .confirmations
        .asking
        .clone()
        .expect("Nothing has been asked.");
    world.next_request_id = Some(request_id);
}
