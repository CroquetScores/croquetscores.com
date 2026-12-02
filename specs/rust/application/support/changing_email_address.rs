// The steps of moving an account to another email address, over the world of the application's
// features about accounts: askings, and moves with the link they send, sent through the mediator
// moving is stood up in, beside registering. The password given is the one changing a password
// gives, in support/changing_password.rs, and the link is read out of the email the queue holds,
// as confirming reads one. Included by the steps of moving an account.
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
    // From the site's own website, unless the scenario said otherwise.
    fn website(&self) -> String {
        self.confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned())
    }

    // The id of the account at `address`, as a session would carry it.
    async fn signed_in_to(&self, address: &str) -> String {
        self.the_account_at(address).await.id().value().to_owned()
    }

    fn held_account(&self) -> String {
        self.confirmations
            .held
            .clone()
            .expect("No account has been taken hold of.")
    }

    // Asks with the address and the password the scenario gave, keeping how it was answered and
    // the rules the refusal named.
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
            &self.website(),
            Some(self.moment()),
        )
        .expect("an asking");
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

    async fn move_with_that_link(&mut self, reader: &str) {
        let link = self
            .confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link.");
        let command =
            ChangeEmailAddress::new(&link, reader, "en", &self.website(), Some(self.moment()))
                .expect("a move");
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

#[given(expr = "{int} hours have passed")]
fn hours_have_passed(world: &mut Accounts, hours: i64) {
    world.now = Some(shifted_by(world.moment(), hours * AN_HOUR));
}

// Asking -------------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} asks to move it")]
async fn asks_to_move(world: &mut Accounts, address: String) {
    let account = world.signed_in_to(&address).await;
    world.ask_to_move(&account).await;
}

#[given(expr = "the reader signed in to the account for {string} has asked to move it")]
async fn has_asked_to_move(world: &mut Accounts, address: String) {
    asks_to_move(world, address).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

// Each answered as the first was, so that each counts.
#[given(expr = "the reader signed in to the account for {string} has asked to move it {int} times")]
async fn has_asked_times(world: &mut Accounts, address: String, times: usize) {
    for _ in 0..times {
        has_asked_to_move(world, address.clone()).await;
    }
}

#[when(expr = "the reader signed in to that account asks to move it")]
async fn that_account_asks(world: &mut Accounts) {
    let account = world.held_account();
    world.ask_to_move(&account).await;
}

#[given(expr = "the reader signed in to that account has asked to move it")]
async fn that_account_has_asked(world: &mut Accounts) {
    that_account_asks(world).await;
    assert_eq!(world.failure, None, "Asking was refused.");
}

#[when(expr = "the reader signed in to an account nobody has asks to move it")]
async fn nobodys_asks(world: &mut Accounts) {
    world.ask_to_move(AccountId::mint().value()).await;
}

#[when(expr = "the reader signed in to the account written as {string} asks to move it")]
async fn written_as_asks(world: &mut Accounts, account: String) {
    world.ask_to_move(&account).await;
}

// What a link is worth -----------------------------------------------------------------------------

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

#[then(expr = "it is worth moving to {string}")]
fn worth_moving_to(world: &mut Accounts, address: String) {
    assert_eq!(world.moving_worth, Some(MovingLinkWorth::Works(address)));
}

#[then(expr = "it is worth nothing")]
fn worth_nothing(world: &mut Accounts) {
    assert_eq!(world.moving_worth, Some(MovingLinkWorth::NoLongerWorks));
}

// Moving -------------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} moves it with that link")]
async fn moves_it(world: &mut Accounts, address: String) {
    let reader = world.signed_in_to(&address).await;
    world.move_with_that_link(&reader).await;
}

#[when(expr = "the reader signed in to the account written as {string} moves it with that link")]
async fn written_as_moves_it(world: &mut Accounts, reader: String) {
    world.move_with_that_link(&reader).await;
}

#[when(expr = "the reader signed in to that account moves it with that link")]
async fn that_account_moves_it(world: &mut Accounts) {
    let reader = world.held_account();
    world.move_with_that_link(&reader).await;
}

#[given(expr = "the reader signed in to that account has moved it with that link")]
async fn that_account_has_moved_it(world: &mut Accounts) {
    that_account_moves_it(world).await;
    assert_eq!(world.failure, None, "Moving was refused.");
}

// What came of it ----------------------------------------------------------------------------------

#[then(expr = "the account for {string} is that account")]
async fn is_that_account(world: &mut Accounts, address: String) {
    assert_eq!(world.signed_in_to(&address).await, world.held_account());
}

#[then(expr = "the account for {string} is not that account")]
async fn is_not_that_account(world: &mut Accounts, address: String) {
    assert_ne!(
        world.signed_in_to(&address).await,
        world.held_account(),
        "{address} is still the account that moved away from it."
    );
}

#[then(expr = "the email {string} is not queued for {string}")]
async fn is_not_queued_for(world: &mut Accounts, kind: String, to: String) {
    let emails = world.emails().await;
    assert!(
        !emails
            .iter()
            .any(|email| email.kind == kind && email.to.as_deref() == Some(to.as_str())),
        "It is queued: {emails:?}"
    );
}
