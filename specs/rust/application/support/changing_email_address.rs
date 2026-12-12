//! The steps of moving an account to another email address, over the world of the application's
//! features about accounts: askings, and moves with the link they send, sent through the mediator
//! moving is stood up in, beside registering. The password given is the one changing a password
//! gives, in `support/changing_password.rs`, and the link is read out of the email the queue holds,
//! as confirming reads one. Included by the steps of moving an account.
use croquetscores_application::links::LinkPurpose;
use croquetscores_application::moments::{AN_HOUR, shifted_by};
use croquetscores_application::operations::accounts::ask_to_change_email_address::AskToChangeEmailAddress;
use croquetscores_application::operations::accounts::change_email_address::ChangeEmailAddress;
use croquetscores_application::operations::accounts::what_a_moving_link_is_worth::{
    MovingLinkWorth, WhatAMovingLinkIsWorth,
};
use croquetscores_application::validation_behaviour::broken_by;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    /// From the site's own website, unless the scenario said otherwise.
    fn website(&self) -> String {
        self.confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned())
    }

    /// The id of the account at `address`, as a session would carry it.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or reading it fails.
    async fn signed_in_to(&self, address: &str) -> String {
        self.the_account_at(address).await.id().value().to_owned()
    }

    /// The account the scenario took hold of.
    ///
    /// # Panics
    ///
    /// Where no account has been taken hold of.
    fn held_account(&self) -> String {
        self.confirmations
            .held
            .clone()
            .expect("No account has been taken hold of.")
    }

    /// Asks with the address and the password the scenario gave, keeping how it was answered and
    /// the rules the refusal named.
    ///
    /// # Panics
    ///
    /// Where no new address or no password has been given, no part of the application has been
    /// stood up, or sending the asking panics, as `Mediator::send` says.
    async fn ask_to_move(&mut self, account: &str) {
        let address = self
            .new_address
            .clone()
            .expect("No new address has been given.");
        let password = self
            .changing
            .current
            .clone()
            .expect("No password has been given.");
        let command = AskToChangeEmailAddress::new(
            account,
            &address,
            &password,
            "en",
            self.website(),
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.broken = Vec::new();
        self.rules_checked = 0;
        if let Err(failure) = &outcome
            && let Some(broken) = broken_by(failure)
        {
            self.broken = broken.to_vec();
        }
        self.settle(outcome);
    }

    /// Moves an account with the link in hand, as the reader signed in to `reader`.
    ///
    /// # Panics
    ///
    /// Where the scenario has hold of no link, no part of the application has been stood up, or
    /// sending the move panics, as `Mediator::send` says.
    async fn move_with_that_link(&mut self, reader: &str) {
        let link = self
            .confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link.");
        let command = ChangeEmailAddress::new(&link, reader, "en", self.website(), self.moment());
        let outcome = self.mediator().send(command).await;
        self.signed_in(outcome.map_err(|failure| code_of(&failure).into()));
    }
}

// What is given ------------------------------------------------------------------------------------

#[given(expr = "the new address is given as {string}")]
fn the_new_address(world: &mut Accounts, address: String) {
    world.new_address = Some(address);
}

#[given(expr = "the link in hand is {string}")]
fn the_link_in_hand(world: &mut Accounts, link: String) {
    world.confirmations.link_in_hand = Some(link);
}

// Made by the site, for the same account, until the same moment and with the same reference as the
// link that was emailed, and for another purpose: so that only its purpose can make it worth
// nothing.
/// Takes hold of a link to confirm forgetting, carrying what the link emailed to `address` carries.
///
/// # Panics
///
/// Where no email is queued for `address`, the first carries no link or one the site did not
/// make, or no part of the application that makes links has been stood up.
#[given(expr = "a link to confirm forgetting, carrying what the link emailed to {string} carries")]
async fn a_forgetting_link_like(world: &mut Accounts, address: String) {
    let emailed = world.link_emailed_to(&address, Some(1)).await;
    let carried = world.links().read(&emailed).expect("a link the site made");
    let link = world
        .links()
        .make(
            Website::CroquetScores,
            LinkPurpose::ConfirmForgetting,
            &carried.account,
            carried.works_until,
            carried.reference.as_deref(),
        )
        .expect("a link");
    world.confirmations.link_in_hand = Some(link);
}

/// Moves the scenario's moment on by `hours`.
///
/// # Panics
///
/// Where so many hours pass that the moment moved to is further from the start of 1970 than a
/// moment can be.
#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR));
}

// Asking -------------------------------------------------------------------------------------------

/// Asks to move the account at `address`, as the reader signed in to it.
///
/// # Panics
///
/// Where there is no account at `address`, or asking panics, as `Accounts::ask_to_move` says.
#[when(expr = "the reader signed in to the account for {string} asks to move it")]
async fn asks_to_move(world: &mut Accounts, address: String) {
    let account = world.signed_in_to(&address).await;
    world.ask_to_move(&account).await;
}

/// Asks to move the account at `address`, as the reader signed in to it, and not refused.
///
/// # Panics
///
/// Where the asking is refused, there is no account at `address`, or asking panics, as
/// `Accounts::ask_to_move` says.
#[given(expr = "the reader signed in to the account for {string} has asked to move it")]
async fn has_asked_to_move(world: &mut Accounts, address: String) {
    asks_to_move(world, address).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

// Each answered as the first was, so that each counts.
/// Asks to move the account at `address` `times` times, as the reader signed in to it.
///
/// # Panics
///
/// Where an asking is refused, there is no account at `address`, or asking panics, as
/// `Accounts::ask_to_move` says.
#[given(expr = "the reader signed in to the account for {string} has asked to move it {int} times")]
async fn has_asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        has_asked_to_move(world, address.clone()).await;
    }
}

/// Asks to move the account taken hold of, as the reader signed in to it.
///
/// # Panics
///
/// Where no account has been taken hold of, or asking panics, as `Accounts::ask_to_move` says.
#[when(expr = "the reader signed in to that account asks to move it")]
async fn that_account_asks(world: &mut Accounts) {
    let account = world.held_account();
    world.ask_to_move(&account).await;
}

/// Asks to move the account taken hold of, as the reader signed in to it, and not refused.
///
/// # Panics
///
/// Where the asking is refused, no account has been taken hold of, or asking panics, as
/// `Accounts::ask_to_move` says.
#[given(expr = "the reader signed in to that account has asked to move it")]
async fn that_account_has_asked(world: &mut Accounts) {
    that_account_asks(world).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

/// Asks to move an account nobody has, as the reader signed in to it.
///
/// # Panics
///
/// Where asking panics, as `Accounts::ask_to_move` says.
#[when(expr = "the reader signed in to an account nobody has asks to move it")]
async fn nobodys_asks(world: &mut Accounts) {
    world.ask_to_move(AccountId::mint().value()).await;
}

/// Asks to move the account written as `account`, as the reader signed in to it.
///
/// # Panics
///
/// Where asking panics, as `Accounts::ask_to_move` says.
#[when(expr = "the reader signed in to the account written as {string} asks to move it")]
async fn written_as_asks(world: &mut Accounts, account: String) {
    world.ask_to_move(&account).await;
}

// What a link is worth -----------------------------------------------------------------------------

/// Asks what the link in hand is worth, as the reader signed in to the account at `address`.
///
/// # Panics
///
/// Where the scenario has hold of no link, there is no account at `address`, no part of the
/// application has been stood up, or asking fails or panics, as `Mediator::query` says.
#[when(expr = "the reader signed in to the account for {string} asks what that link is worth")]
async fn asks_what_it_is_worth(world: &mut Accounts, address: String) {
    let query = WhatAMovingLinkIsWorth {
        link: world
            .confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link."),
        reader: world.signed_in_to(&address).await,
        followed_at: world.moment(),
    };
    world.moving_worth = Some(world.mediator().query(query).await.expect("an answer"));
}

/// Asks what the link in hand is worth, as the reader signed in to the account written as
/// `reader`.
///
/// # Panics
///
/// Where the scenario has hold of no link, no part of the application has been stood up, or
/// asking panics, as `Mediator::query` says.
#[when(
    expr = "the reader signed in to the account written as {string} asks what that link is worth"
)]
async fn written_as_asks_what_it_is_worth(world: &mut Accounts, reader: String) {
    let query = WhatAMovingLinkIsWorth {
        link: world
            .confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link."),
        reader,
        followed_at: world.moment(),
    };
    match world.mediator().query(query).await {
        Ok(worth) => world.moving_worth = Some(worth),
        Err(failure) => world.failure = Some(code_of(&failure)),
    }
}

/// Checks the link was answered to be worth moving to `address`.
///
/// # Panics
///
/// Where it was answered to be worth something else, or nothing has been asked.
#[then(expr = "it is worth moving to {string}")]
fn worth_moving_to(world: &mut Accounts, address: String) {
    assert_eq!(world.moving_worth, Some(MovingLinkWorth::Works(address)));
}

/// Checks the link was answered to be worth nothing.
///
/// # Panics
///
/// Where it was answered to be worth moving, or nothing has been asked.
#[then(expr = "it is worth nothing")]
fn worth_nothing(world: &mut Accounts) {
    assert_eq!(world.moving_worth, Some(MovingLinkWorth::NoLongerWorks));
}

// Moving -------------------------------------------------------------------------------------------

/// Moves an account with the link in hand, as the reader signed in to the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, or moving panics, as
/// `Accounts::move_with_that_link` says.
#[when(expr = "the reader signed in to the account for {string} moves it with that link")]
async fn moves_it(world: &mut Accounts, address: String) {
    let reader = world.signed_in_to(&address).await;
    world.move_with_that_link(&reader).await;
}

/// Moves an account with the link in hand, as the reader signed in to the account written as
/// `reader`.
///
/// # Panics
///
/// Where moving panics, as `Accounts::move_with_that_link` says.
#[when(expr = "the reader signed in to the account written as {string} moves it with that link")]
async fn written_as_moves_it(world: &mut Accounts, reader: String) {
    world.move_with_that_link(&reader).await;
}

/// Moves an account with the link in hand, as the reader signed in to the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or moving panics, as
/// `Accounts::move_with_that_link` says.
#[when(expr = "the reader signed in to that account moves it with that link")]
async fn that_account_moves_it(world: &mut Accounts) {
    let reader = world.held_account();
    world.move_with_that_link(&reader).await;
}

/// Moves an account with the link in hand, as the reader signed in to the account taken hold of,
/// and not refused.
///
/// # Panics
///
/// Where the move is refused, no account has been taken hold of, or moving panics, as
/// `Accounts::move_with_that_link` says.
#[given(expr = "the reader signed in to that account has moved it with that link")]
async fn that_account_has_moved_it(world: &mut Accounts) {
    that_account_moves_it(world).await;
    assert_eq!(world.failure, None, "Moving was refused.");
}

// What came of it ----------------------------------------------------------------------------------

/// Checks the account at `address` is the account taken hold of.
///
/// # Panics
///
/// Where it is another, there is no account at `address`, or no account has been taken hold of.
#[then(expr = "the account for {string} is that account")]
async fn is_that_account(world: &mut Accounts, address: String) {
    assert_eq!(world.signed_in_to(&address).await, world.held_account());
}

/// Checks the account at `address` is not the account taken hold of.
///
/// # Panics
///
/// Where it is, there is no account at `address`, or no account has been taken hold of.
#[then(expr = "the account for {string} is not that account")]
async fn is_not_that_account(world: &mut Accounts, address: String) {
    assert_ne!(
        world.signed_in_to(&address).await,
        world.held_account(),
        "{address} is still the account that moved away from it."
    );
}
