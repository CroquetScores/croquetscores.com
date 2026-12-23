//! The steps of registering an account, over the world of the application's features about
//! accounts: registrations sent through the mediator registering is stood up in, and what came of
//! them read back from what keeps the accounts. What registering is stood up over is the
//! infrastructure's to say (`specs/infrastructure/support/postgres/postgres_accounts.rs`). Included
//! by the steps of registering, and of the features whose accounts are registered the same way.
use std::sync::atomic::Ordering;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::moments::shifted_by;
use croquetscores_application::operations::accounts::registering::register_account::RegisterAccount;
use croquetscores_application::ports::email::emails_written::WrittenTo;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, SeenEmail, a_key, moment};

impl Accounts {
    /// Sends the registration at `which`, keeping how it was answered.
    ///
    /// # Panics
    ///
    /// Where no registration has been written at `which`, or no part of the application has been
    /// stood up, or sending it through the mediator panics, as `Mediator::send` says.
    pub async fn send(&mut self, which: usize) {
        self.send_from(which, "croquetscores.com").await;
    }

    /// Sends the registration at `which` from `website`, keeping how it was answered.
    ///
    /// # Panics
    ///
    /// Where no registration has been written at `which`, or no part of the application has been
    /// stood up, or sending it through the mediator panics, as `Mediator::send` says.
    async fn send_from(&mut self, which: usize, website: &str) {
        let (request_id, address) = self.registrations[which].clone();
        let command = RegisterAccount::new(&request_id, &address, "en", website, self.moment())
            .expect("a registration");
        let outcome = self.mediator().send(command).await;
        self.settle(outcome);
    }

    /// Kept as any answer is, and among the answers sent so far.
    pub fn settle(&mut self, outcome: Result<(), Failure>) {
        let answered = self.answered_or_refused(outcome).is_some();
        let code = (!answered).then(|| self.failure.clone()).flatten();
        self.outcomes.push(code);
    }

    /// Writes a registration for `address`, carrying the request id the next asking was given, or a
    /// new one.
    pub fn write(&mut self, address: &str) {
        let request_id = self.next_request_id.take().unwrap_or_else(a_key);
        self.registrations.push((request_id, address.to_owned()));
    }

    /// Every email queued for `address`, given up or not, in the order it was queued.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts, or reading the queue fails.
    async fn queued_for(&self, address: &str) -> Vec<SeenEmail> {
        self.emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect()
    }

    /// The one email queued for `address`.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts, reading the queue fails, or not exactly one email is queued
    /// for `address`.
    async fn the_email_queued_for(&self, address: &str) -> SeenEmail {
        let queued = self.queued_for(address).await;
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("one email")
    }

    /// The codes the two registrations sent were refused with, each `None` where it was not.
    ///
    /// # Panics
    ///
    /// Where other than two answers came back.
    fn two_outcomes(&self) -> (Option<String>, Option<String>) {
        assert_eq!(
            self.outcomes.len(),
            2,
            "{} answers came back.",
            self.outcomes.len()
        );
        (self.outcomes[0].clone(), self.outcomes[1].clone())
    }
}

// What is there already -----------------------------------------------------------------

/// Registers an account for `address`, confirmed as Sam Someone where `confirmed`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, or, for an account to be
/// confirmed, recording it is refused or fails and it cannot be read back. Where
/// `has_an_account_called` does, as it says.
async fn has_an_account(world: &mut Accounts, address: &str, confirmed: bool) {
    has_an_account_called(world, address, confirmed.then_some("Sam Someone")).await;
}

// One step for both, so that an account confirmed without a name given is called "Sam Someone"
// as it always was, and the steps that name it are confirmed the same way.
/// Registers an account for `address`, confirmed and called `called` where it is given.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, recording the account is
/// refused or fails and it cannot be read back, or `called` is not a person's name. Where
/// `Accounts::register` does, as it says. Otherwise never in practice: only where
/// `Account::confirm` does, and it says why it does not.
async fn has_an_account_called(world: &mut Accounts, address: &str, called: Option<&str>) {
    world.register(address, AccountId::mint()).await;
    if let Some(called) = called {
        let name = PersonName::new(called).expect("a name");
        world
            .change(|account, at| {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed");
            })
            .await;
    }
}

/// Registers an account for `address`, confirmed.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, recording the account is
/// refused or fails and it cannot be read back. Where `has_an_account` does, as it says.
#[given(expr = "{string} has an account, confirmed")]
async fn has_an_account_confirmed(world: &mut Accounts, address: String) {
    has_an_account(world, &address, true).await;
}

/// Registers an account for `address`, confirmed and called `name`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, recording the account is
/// refused or fails and it cannot be read back, or `name` is not a person's name. Where
/// `has_an_account_called` does, as it says.
#[given(expr = "{string} has an account, confirmed, called {string}")]
async fn has_an_account_confirmed_called(world: &mut Accounts, address: String, name: String) {
    has_an_account_called(world, &address, Some(&name)).await;
}

/// Registers an account for `address`, not confirmed.
///
/// # Panics
///
/// Where `address` is not an email address, or nothing keeps accounts. Where `has_an_account` does,
/// as it says.
#[given(expr = "{string} has an account, not confirmed")]
async fn has_an_account_not_confirmed(world: &mut Accounts, address: String) {
    has_an_account(world, &address, false).await;
}

// Written a few minutes ago, so that they are inside the hour whatever the scenario's moment is.
/// Counts `times` emails of `kind` as written to the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or recording what was written fails.
async fn written_to(world: &mut Accounts, address: &str, kind: &str, times: usize) {
    let id = world
        .account_at(address)
        .await
        .expect("an account")
        .id()
        .clone();
    let at = shifted_by(world.moment(), -5 * 60 * 1000);
    for _ in 0..times {
        world
            .keeping()
            .record_written(&WrittenTo::Account(id.clone()), kind, at)
            .await;
    }
}

/// Counts `times` registrations of `address` in the last hour.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or recording what was written fails.
#[given(expr = "{string} has been registered {int} times in the last hour")]
async fn registered_times(world: &mut Accounts, address: String, times: usize) {
    written_to(world, &address, "Email.AlreadyRegistered", times).await;
}

/// Counts the link as sent again to `address` `times` times in the last hour.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or recording what was written fails.
#[given(expr = "the link has been sent again to {string} {int} times in the last hour")]
async fn sent_again_times(world: &mut Accounts, address: String, times: usize) {
    written_to(world, &address, "Email.ConfirmAddressAgain", times).await;
}

#[given(expr = "recording the account will fail")]
fn recording_will_fail(world: &mut Accounts) {
    world.refusing.store(true, Ordering::Relaxed);
}

#[given(expr = "an hour and a minute have passed")]
fn an_hour_and_a_minute(world: &mut Accounts) {
    world.now = Some(shifted_by(world.moment(), 61 * 60 * 1000));
}

// Making and sending ----------------------------------------------------------------------

#[when(expr = "a registration is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = RegisterAccount::new(
        "",
        "someone@example.com",
        "en",
        "croquetscores.com",
        world.moment(),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

/// Checks the code making the registration was refused with.
///
/// # Panics
///
/// Where making it was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "making it is refused with {string}")]
fn making_it_is_refused(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a registration for {string}")]
#[given(expr = "another registration for {string}")]
fn a_registration_for(world: &mut Accounts, address: String) {
    world.write(&address);
}

/// Sends the first registration written.
///
/// # Panics
///
/// Where no registration has been written, or no part of the application has been stood up, or
/// sending it through the mediator panics, as `Mediator::send` says.
#[when(expr = "it is sent")]
#[when(expr = "it is sent again with the same request id")]
async fn it_is_sent(world: &mut Accounts) {
    world.send(0).await;
}

/// Writes a registration for `address` and sends it.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending it through the mediator panics,
/// as `Mediator::send` says.
#[when(expr = "a registration for {string} is sent")]
async fn a_registration_is_sent(world: &mut Accounts, address: String) {
    world.write(&address);
    world.send(world.registrations.len() - 1).await;
}

/// Each in a request of its own, all underway at once.
///
/// # Panics
///
/// Where no registration has been written at a place in `which`, or no part of the application has
/// been stood up, or sending any of them through the mediator panics, as `Mediator::send` says.
async fn sent_at_once(world: &mut Accounts, which: std::ops::Range<usize>) {
    let at = world.moment();
    let commands: Vec<RegisterAccount> = world.registrations[which]
        .iter()
        .map(|(request_id, address)| {
            RegisterAccount::new(request_id, address, "en", "croquetscores.com", at)
                .expect("a registration")
        })
        .collect();
    let mediator = world.mediator();
    let outcomes =
        futures::future::join_all(commands.into_iter().map(|command| mediator.send(command))).await;
    for outcome in outcomes {
        world.settle(outcome);
    }
}

/// Sends the first two registrations written, both at once.
///
/// # Panics
///
/// Where fewer than two registrations have been written, or no part of the application has been
/// stood up, or sending either through the mediator panics, as `Mediator::send` says.
#[when(expr = "the two are sent at once")]
async fn the_two_at_once(world: &mut Accounts) {
    sent_at_once(world, 0..2).await;
}

/// Writes `count` registrations for `address` and sends them all at once.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending any of them through the mediator
/// panics, as `Mediator::send` says.
#[when(expr = "{int} registrations for {string} are sent at once")]
async fn many_at_once(world: &mut Accounts, count: usize, address: String) {
    let first = world.registrations.len();
    for _ in 0..count {
        world.write(&address);
    }
    sent_at_once(world, first..first + count).await;
}

// What came of it ---------------------------------------------------------------------------

/// Checks the first rule broken, and counts it as checked.
///
/// # Panics
///
/// Where no rule is broken, or the first is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first rule broken is {string}")]
fn the_first_rule(world: &mut Accounts, code: String) {
    assert_eq!(
        world.broken.first().map(|rule| rule.code),
        Some(code.as_str())
    );
    world.rules_checked = 1;
}

/// Checks the rule broken after those checked, and counts it as checked.
///
/// # Panics
///
/// Where no rule is broken after those checked, or the next is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the next rule broken is {string}")]
fn the_next_rule(world: &mut Accounts, code: String) {
    assert_eq!(
        world.broken.get(world.rules_checked).map(|rule| rule.code),
        Some(code.as_str()),
        "{:?}",
        world.broken
    );
    world.rules_checked += 1;
}

// The field a page shows the rule beside, as the request names it.
/// Checks the first rule broken is shown beside the email address.
///
/// # Panics
///
/// Where no rule is broken, or the first is shown beside a field other than the email address
/// alone.
#[then(expr = "it is broken for the email address")]
fn broken_for_the_email_address(world: &mut Accounts) {
    let rule = world.broken.first().expect("No rule is broken.");
    assert_eq!(rule.fields, vec!["emailAddress"]);
}

/// Checks no rule is broken beyond those checked.
///
/// # Panics
///
/// Where more rules are broken than those checked.
#[then(expr = "no other rule is broken")]
fn no_other_rule(world: &mut Accounts) {
    assert_eq!(world.broken.len(), world.rules_checked);
}

/// Checks an account is found at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// or no account is found at `address`, or it cannot be read back.
#[then(expr = "there is an account for {string}")]
async fn there_is_an_account(world: &mut Accounts, address: String) {
    assert!(
        world.account_at(&address).await.is_some(),
        "There is no account for {address}."
    );
}

/// Checks no account is found at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// or an account is found at `address`, or it cannot be read back.
#[then(expr = "there is no account for {string}")]
async fn there_is_no_account(world: &mut Accounts, address: String) {
    assert!(
        world.account_at(&address).await.is_none(),
        "There is an account for {address}."
    );
}

/// Checks one account, and no more, is found at `address`.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, counting the accounts fails, or
/// another number of accounts are found at `address`.
#[then(expr = "there is one account for {string}")]
async fn there_is_one_account(world: &mut Accounts, address: String) {
    let address = EmailAddress::new(&address).expect("an email address");
    assert_eq!(world.keeping().accounts_at(&address).await, 1);
}

/// Checks the account at `address` is not confirmed.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or the account is confirmed.
#[then(expr = "the account for {string} is not confirmed")]
async fn not_confirmed(world: &mut Accounts, address: String) {
    assert!(
        !world
            .account_at(&address)
            .await
            .expect("an account")
            .confirmed()
    );
}

/// Checks the account at `address` has no name.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or the account has a name.
#[then(expr = "the account for {string} has no name")]
async fn has_no_name(world: &mut Accounts, address: String) {
    assert!(
        world
            .account_at(&address)
            .await
            .expect("an account")
            .name()
            .is_none()
    );
}

/// Checks the account at `address` has no password.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or the account has a password.
#[then(expr = "the account for {string} has no password")]
async fn has_no_password(world: &mut Accounts, address: String) {
    assert!(
        world
            .account_at(&address)
            .await
            .expect("an account")
            .password_hash()
            .is_none()
    );
}

/// Checks how many events the account at `address` has recorded.
///
/// # Panics
///
/// Where `address` is not an email address, nothing keeps accounts, looking for the account fails,
/// no account is found at `address` or it cannot be read back, or the account has recorded another
/// number of events.
#[then(expr = "the account for {string} has recorded {int} event(s)")]
async fn has_recorded(world: &mut Accounts, address: String, count: u64) {
    let account = world.account_at(&address).await.expect("an account");
    assert_eq!(account.expected_version(), count);
}

/// Checks the email queued for `address` carries a link.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, not exactly one email is queued for
/// `address`, or it carries no link.
#[then(expr = "the email queued for {string} carries a link")]
async fn carries_a_link(world: &mut Accounts, address: String) {
    assert!(
        world.the_email_queued_for(&address).await.link.is_some(),
        "It carries no link."
    );
}

/// Checks the email queued for `address` carries no link.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, not exactly one email is queued for
/// `address`, or it carries a link.
#[then(expr = "the email queued for {string} is filled with no link")]
async fn filled_with_no_link(world: &mut Accounts, address: String) {
    assert_eq!(world.the_email_queued_for(&address).await.link, None);
}

/// Checks the link of the email queued for `address` never stops working.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, not exactly one email is queued for
/// `address`, or its link stops working at some moment.
#[then(expr = "the email queued for {string} never stops working")]
async fn never_stops(world: &mut Accounts, address: String) {
    assert_eq!(
        world.the_email_queued_for(&address).await.link_works_until,
        None
    );
}

/// Checks when the link of the email queued for `address` stops working.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, not exactly one email is queued for
/// `address`, `at` cannot be read as a moment, or the link stops working at another moment, or
/// never.
#[then(expr = "the email queued for {string} stops working at {string}")]
async fn stops_working_at(world: &mut Accounts, address: String, at: String) {
    let until = world.the_email_queued_for(&address).await.link_works_until;
    assert_eq!(until, Some(moment(&at)));
}

/// Checks how many emails are queued for `address`.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, or another number of emails are queued
/// for `address`.
#[then(expr = "{int} emails are queued for {string}")]
async fn emails_are_queued_for(world: &mut Accounts, count: usize, address: String) {
    assert_eq!(world.queued_for(&address).await.len(), count);
}

/// Checks one email is queued for `address`.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, or another number of emails are queued
/// for `address`.
#[then(expr = "one email is queued for {string}")]
async fn one_email_is_queued_for(world: &mut Accounts, address: String) {
    assert_eq!(world.queued_for(&address).await.len(), 1);
}

/// Checks nothing is queued for `address`.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, or something is queued for `address`.
#[then(expr = "nothing is queued for {string}")]
#[then(expr = "nothing more is queued for {string}")]
async fn nothing_is_queued_for(world: &mut Accounts, address: String) {
    let queued = world.queued_for(&address).await;
    assert!(
        queued.is_empty(),
        "Something is queued for {address}: {queued:?}"
    );
}

/// Checks nothing is queued, to any address.
///
/// # Panics
///
/// Where nothing keeps accounts, reading the queue fails, or something is queued.
#[then(expr = "nothing more is queued to be sent, to any address")]
async fn nothing_more_to_any(world: &mut Accounts) {
    let queued = world.emails().await;
    assert!(queued.is_empty(), "Something is queued: {queued:?}");
}

/// Checks the two registrations sent were answered the same.
///
/// # Panics
///
/// Where other than two answers came back, or they differ.
#[then(expr = "the two answers are the same")]
fn the_two_answers_are_the_same(world: &mut Accounts) {
    let (first, second) = world.two_outcomes();
    assert_eq!(first, second);
}

/// Checks neither of the two registrations sent was refused.
///
/// # Panics
///
/// Where other than two answers came back, or either was refused.
#[then(expr = "neither of them was refused")]
fn neither_was_refused(world: &mut Accounts) {
    let (first, second) = world.two_outcomes();
    assert_eq!((first, second), (None, None));
}

/// Checks none of the registrations sent was refused.
///
/// # Panics
///
/// Where one of the registrations sent was refused.
#[then(expr = "none of them was refused")]
fn none_was_refused(world: &mut Accounts) {
    assert!(
        world.outcomes.iter().all(Option::is_none),
        "One was refused: {:?}",
        world.outcomes
    );
}

/// Checks neither of the two answers names `code`.
///
/// # Panics
///
/// Where other than two answers came back, or either names `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "neither answer names {string}")]
fn neither_names(world: &mut Accounts, code: String) {
    let (first, second) = world.two_outcomes();
    for outcome in [first, second].into_iter().flatten() {
        assert!(!outcome.contains(&code), "An answer names {code}.");
    }
}

/// Writes a registration for `address` and sends it from `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending it through the mediator panics,
/// as `Mediator::send` says.
#[when(expr = "a registration for {string} from {string} is sent")]
async fn a_registration_from_is_sent(world: &mut Accounts, address: String, website: String) {
    world.write(&address);
    world
        .send_from(world.registrations.len() - 1, &website)
        .await;
}

/// The next asking carries the id the last registration was sent with: the address a form is sent
/// to can be written to carry any id.
///
/// # Panics
///
/// Where no registration has been written.
#[given(expr = "the next asking carries the request id of that registration")]
fn next_asking_carries_the_registrations_id(world: &mut Accounts) {
    let (request_id, _) = world
        .registrations
        .last()
        .cloned()
        .expect("Nothing has been registered.");
    world.next_request_id = Some(request_id);
}
