//! The steps of forgetting an account, and of asking what a link to confirm forgetting is worth,
//! over the world of the application's features about accounts: askings and forgettings sent
//! through the mediator forgetting is stood up in, the link read out of the email the queue holds,
//! as confirming reads one. Included by the steps of forgetting and of asking.
use std::str::FromStr;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::forgetting::ask_to_forget_account::AskToForgetAccount;
use croquetscores_application::operations::accounts::forgetting::forget_account::ForgetAccount;
use croquetscores_application::operations::accounts::forgetting::what_a_forgetting_link_is_worth::WhatAForgettingLinkIsWorth;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    /// The id of the account at `address`, as it is written.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`.
    async fn id_at(&self, address: &str) -> String {
        self.the_account_at(address).await.id().value().to_owned()
    }

    /// Sends an asking to forget the account written as `account`, from the website the scenario
    /// asks from, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts, or the mediator panics, as `Mediator::send` says. Otherwise
    /// never in practice: only where `Account::email_address` does, and it says why it does not.
    async fn ask_to_forget(&mut self, account: &str) {
        // The address whose emails "that email" means, where the account has one.
        if let Ok(id) = AccountId::from_str(account)
            && let Ok(asked) = self.read_back(&id).await
        {
            self.confirmations.address_in_hand = Some(asked.email_address().as_str().to_owned());
        }
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = AskToForgetAccount::new(account, "en", &website, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// A forgetting with the link the scenario has hold of, as `reader`, at the scenario's moment.
    ///
    /// # Panics
    ///
    /// Where the scenario has hold of no link.
    fn forgetting(&self, reader: &str) -> ForgetAccount {
        let link = self
            .confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link.");
        ForgetAccount::new(&link, reader, self.moment())
    }

    /// Sends a forgetting with the link the scenario has hold of, as `reader`, and keeps what it
    /// was answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario has hold of no link, no part of the application has been stood up, or the
    /// mediator panics, as `Mediator::send` says.
    async fn forget_with_that_link(&mut self, reader: &str) {
        let command = self.forgetting(reader);
        let outcome = self.mediator().send(command).await;
        let answered = self.answered_or_refused(outcome);
        self.answers.push(answered);
    }

    /// An answer goes among the worths asking what a link to confirm an address is worth answers
    /// with, so that "the link is worth" and "both askings answer the same" read either. A refusal
    /// is kept rather than thrown, since one scenario is about how the asking is refused.
    ///
    /// # Panics
    ///
    /// Where the scenario has hold of no link, no part of the application has been stood up, or the
    /// mediator panics, as `Mediator::query` says.
    async fn ask_what_that_link_is_worth(&mut self, reader: &str) {
        let query = WhatAForgettingLinkIsWorth {
            link: self
                .confirmations
                .link_in_hand
                .clone()
                .expect("The scenario has hold of no link."),
            reader: reader.to_owned(),
            followed_at: self.moment(),
        };
        let outcome = self.mediator().query(query).await;
        if let Some(worth) = self.answered_or_refused(outcome) {
            self.confirmations.worths.push(worth.code().to_owned());
        }
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks to forget the account at `address`, as it.
///
/// # Panics
///
/// Where there is no account at `address`, or the mediator panics on the asking. Where
/// `ask_to_forget` does, as it says.
#[when(expr = "the reader signed in to the account for {string} asks to forget it")]
async fn asks_to_forget(world: &mut Accounts, address: String) {
    let account = world.id_at(&address).await;
    world.ask_to_forget(&account).await;
}

/// Asks to forget the account at `address`, as it, and expects it done.
///
/// # Panics
///
/// Where asking was refused, there is no account at `address`, or the mediator panics on the
/// asking.
#[given(expr = "the reader signed in to the account for {string} has asked to forget it")]
async fn has_asked_to_forget(world: &mut Accounts, address: String) {
    asks_to_forget(world, address).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

/// Asks to forget the account the scenario took hold of, as it.
///
/// # Panics
///
/// Where no account has been taken hold of, or the mediator panics on the asking. Where
/// `ask_to_forget` does, as it says.
#[when(expr = "the reader signed in to that account asks to forget it")]
async fn that_account_asks(world: &mut Accounts) {
    let account = world.account_held();
    world.ask_to_forget(&account).await;
}

/// Asks to forget an account never registered.
///
/// # Panics
///
/// Where nothing keeps accounts, or the mediator panics on the asking. Where `ask_to_forget` does,
/// as it says.
#[when(expr = "the reader signed in to an account nobody has asks to forget it")]
async fn nobody_asks(world: &mut Accounts) {
    world.ask_to_forget(AccountId::mint().value()).await;
}

/// Asks to forget the account written as `account`.
///
/// # Panics
///
/// Where nothing keeps accounts, or the mediator panics on the asking. Where `ask_to_forget` does,
/// as it says.
#[when(expr = "the reader signed in to the account written as {string} asks to forget it")]
async fn written_as_asks(world: &mut Accounts, account: String) {
    world.ask_to_forget(&account).await;
}

// Forgetting --------------------------------------------------------------------------------------

/// Forgets with the link the scenario has hold of, as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, the scenario has hold of no link, or the mediator panics
/// on the forgetting.
#[when(expr = "the reader signed in to the account for {string} forgets it with that link")]
async fn forgets_it(world: &mut Accounts, address: String) {
    let reader = world.id_at(&address).await;
    world.forget_with_that_link(&reader).await;
}

/// Forgets with the link the scenario has hold of, as the account it took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario has hold of no link, or the mediator
/// panics on the forgetting.
#[when(expr = "the reader signed in to that account forgets it with that link")]
async fn that_account_forgets_it(world: &mut Accounts) {
    let reader = world.account_held();
    world.forget_with_that_link(&reader).await;
}

/// Forgets with the link the scenario has hold of, as the account it took hold of, and expects it
/// done.
///
/// # Panics
///
/// Where forgetting was refused, no account has been taken hold of, the scenario has hold of no
/// link, or the mediator panics on the forgetting.
#[given(expr = "the reader signed in to that account has forgotten it with that link")]
async fn that_account_has_forgotten_it(world: &mut Accounts) {
    that_account_forgets_it(world).await;
    assert_eq!(world.failure, None, "Forgetting was refused.");
}

/// Forgets with the link the scenario has hold of, as the account written as `reader`.
///
/// # Panics
///
/// Where the scenario has hold of no link, or the mediator panics on the forgetting.
#[when(expr = "the reader signed in to the account written as {string} forgets it with that link")]
async fn written_as_forgets_it(world: &mut Accounts, reader: String) {
    world.forget_with_that_link(&reader).await;
}

// Asking what a link is worth ---------------------------------------------------------------------

/// Asks what the link the scenario has hold of is worth, as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, the scenario has hold of no link, or the mediator panics
/// on the asking.
#[when(expr = "the reader signed in to the account for {string} asks what that link is worth")]
async fn asks_what_it_is_worth(world: &mut Accounts, address: String) {
    let reader = world.id_at(&address).await;
    world.ask_what_that_link_is_worth(&reader).await;
}

/// Asks what the link the scenario has hold of is worth, as the account at `address`, and
/// expects it answered.
///
/// # Panics
///
/// Where asking was refused, there is no account at `address`, the scenario has hold of no link, or
/// the mediator panics on the asking.
#[given(
    expr = "the reader signed in to the account for {string} has asked what that link is worth"
)]
async fn has_asked_what_it_is_worth(world: &mut Accounts, address: String) {
    asks_what_it_is_worth(world, address).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

/// Asks what the link the scenario has hold of is worth, as the account it took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario has hold of no link, or the mediator
/// panics on the asking.
#[when(expr = "the reader signed in to that account asks what that link is worth")]
async fn that_account_asks_what_it_is_worth(world: &mut Accounts) {
    let reader = world.account_held();
    world.ask_what_that_link_is_worth(&reader).await;
}

/// Asks what the link the scenario has hold of is worth, as the account written as `reader`.
///
/// # Panics
///
/// Where the scenario has hold of no link, or the mediator panics on the asking.
#[when(
    expr = "the reader signed in to the account written as {string} asks what that link is worth"
)]
async fn written_as_asks_what_it_is_worth(world: &mut Accounts, reader: String) {
    world.ask_what_that_link_is_worth(&reader).await;
}

/// Asked for, its link taken out of the email, and made ready to send with the others waiting.
///
/// # Panics
///
/// Where asking was refused, there is no account at `address`, no email is queued for `address` or
/// the first carries no link, or the mediator panics on the asking.
#[given(expr = "the reader signed in to the account for {string} is to forget it")]
async fn is_to_forget(world: &mut Accounts, address: String) {
    has_asked_to_forget(world, address.clone()).await;
    world.confirmations.link_in_hand = Some(world.link_emailed_to(&address, Some(1)).await);
    let reader = world.id_at(&address).await;
    let command = world.forgetting(&reader);
    world.forgettings.0.push(command);
}

/// Each in a request of its own, both underway at once.
///
/// # Panics
///
/// Where other than two forgettings are waiting, no part of the application has been stood up, or
/// the mediator panics on either.
#[when(expr = "the two forgettings are sent at once")]
async fn the_two_at_once(world: &mut Accounts) {
    let forgettings = std::mem::take(&mut world.forgettings.0);
    assert_eq!(
        forgettings.len(),
        2,
        "{} forgettings are waiting.",
        forgettings.len()
    );
    let mediator = world.mediator();
    let outcomes: Vec<Result<AccountId, Failure>> = futures::future::join_all(
        forgettings
            .into_iter()
            .map(|command| mediator.send(command)),
    )
    .await;
    world.outcomes = outcomes
        .iter()
        .map(|outcome| outcome.as_ref().err().map(code_of))
        .collect();
}

/// Checks how many of `first` and `second` an account is found at.
///
/// # Panics
///
/// Where another number are, either is not an email address, or nothing keeps accounts.
#[then(expr = "{int} of {string} and {string} has an account")]
async fn so_many_have_an_account(world: &mut Accounts, many: usize, first: String, second: String) {
    let mut having = 0;
    for address in [first, second] {
        if world.account_at(&address).await.is_some() {
            having += 1;
        }
    }
    assert_eq!(having, many);
}
