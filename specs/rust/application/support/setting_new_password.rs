// The steps of setting a new password with the link that was emailed, and of asking what that link
// is worth, over the world of the application's features about accounts: their handlers, and
// setting's validator, are put in the mediator asking for a way back in, or asking to set a
// password, is stood up in. Included by the steps of setting a new password, of asking to set one,
// and of asking what a link to set one is worth.
use croquetscores_application::failure::Failure;
use croquetscores_application::links::LinkPurpose;
use croquetscores_application::moments::{AN_HOUR, shifted_by};
use croquetscores_application::operations::accounts::set_new_password::SetNewPassword;
use croquetscores_application::operations::accounts::what_a_set_new_password_link_is_worth::WhatASetNewPasswordLinkIsWorth;
use croquetscores_application::validation_behaviour::broken_by;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Setting, a_key, code_of};

impl Accounts {
    fn link_in_hand(&self) -> String {
        self.confirmations
            .link_in_hand
            .clone()
            .expect("The scenario has hold of no link.")
    }

    // Sent, and kept for the scenario to look at: the account answered with, or the code it was
    // refused with and the rules it broke.
    async fn set(&mut self, setting: Setting) {
        let command = SetNewPassword::new(
            &setting.request_id,
            &setting.link,
            &setting.password,
            &setting.confirmation,
            Some(self.moment()),
        )
        .expect("a setting");
        self.setting = Some(setting);
        let outcome = self.mediator().send(command).await;
        self.broken = Vec::new();
        self.rules_checked = 0;
        if let Err(failure) = &outcome
            && let Some(broken) = broken_by(failure)
        {
            self.broken = broken.to_vec();
        }
        self.signed_in(outcome.map_err(|failure: Failure| -> Failure { code_of(&failure).into() }));
    }

    // With a request id of its own and the password confirmed as it was typed, unless the
    // scenario said otherwise of the next setting.
    async fn set_with_that_link(&mut self, password: &str) {
        let setting = Setting {
            request_id: self.next_request_id.take().unwrap_or_else(a_key),
            link: self.link_in_hand(),
            password: password.to_owned(),
            confirmation: self
                .next_confirmation
                .take()
                .unwrap_or_else(|| password.to_owned()),
        };
        self.set(setting).await;
    }
}

// The links the scenario has hold of ------------------------------------------------------------

#[given(expr = "the second link emailed to {string} is taken out of it")]
async fn the_second_link(world: &mut Accounts, address: String) {
    let link = world.link_emailed_to(&address, Some(2)).await;
    world.confirmations.link_in_hand = Some(link);
}

#[given(expr = "a link to confirm the email address, sent to {string}")]
async fn a_link_to_confirm(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let until = shifted_by(world.moment(), 24 * AN_HOUR);
    let link = world
        .links()
        .make(
            Website::CroquetScores,
            LinkPurpose::ConfirmEmailAddress,
            &id,
            until,
            None,
        )
        .expect("a link");
    world.confirmations.link_in_hand = Some(link);
}

// An hour, as a link asking for a way back in sends: how long it works is not what the scenario is
// about, only whose account it names.
#[given(expr = "a link to set a new password, sent to {string}")]
async fn a_link_to_set(world: &mut Accounts, address: String) {
    let id = world.the_account_at(&address).await.id().clone();
    let until = shifted_by(world.moment(), AN_HOUR);
    let link = world
        .links()
        .make(
            Website::CroquetScores,
            LinkPurpose::SetNewPassword,
            &id,
            until,
            None,
        )
        .expect("a link");
    world.confirmations.link_in_hand = Some(link);
}

// What the form a page shows sends: the link the email carried, beside something the page's own
// address adds.
#[given(expr = "that link is carried in another page's address")]
fn in_another_address(world: &mut Accounts) {
    let link = world.link_in_hand();
    world.confirmations.link_in_hand = Some(format!("{link}&from=another-page"));
}

#[given(expr = "59 minutes have passed")]
fn fifty_nine_minutes(world: &mut Accounts) {
    world.now = Some(shifted_by(world.moment(), 59 * 60 * 1000));
}

// Setting ----------------------------------------------------------------------------------------

#[given(expr = "the new password {string} has been set with that link")]
#[when(expr = "the new password {string} is set with that link")]
async fn set_with_that_link(world: &mut Accounts, password: String) {
    world.set_with_that_link(&password).await;
}

#[given(expr = "the next new password is confirmed as {string}")]
fn next_confirmed_as(world: &mut Accounts, confirmation: String) {
    world.next_confirmation = Some(confirmation);
}

#[given(expr = "the next setting carries the request id the last one did")]
fn next_carries_the_same_request_id(world: &mut Accounts) {
    world.next_request_id = Some(
        world
            .setting
            .as_ref()
            .expect("Nothing has been set.")
            .request_id
            .clone(),
    );
}

// The same setting, its request id and all, in two requests of its own underway at once.
#[when(expr = "the new password {string} is set with that link, twice at once")]
async fn set_twice_at_once(world: &mut Accounts, password: String) {
    let setting = Setting {
        request_id: a_key(),
        link: world.link_in_hand(),
        password: password.clone(),
        confirmation: password,
    };
    let command = || {
        SetNewPassword::new(
            &setting.request_id,
            &setting.link,
            &setting.password,
            &setting.confirmation,
            Some(world.moment()),
        )
        .expect("a setting")
    };
    let (first, second) = (command(), command());
    world.setting = Some(setting.clone());
    world.broken = Vec::new();
    let mediator = world.mediator();
    let (first, second) = tokio::join!(mediator.send(first), mediator.send(second));
    world.answers.clear();
    world.outcomes.clear();
    for outcome in [first, second] {
        world.outcomes.push(outcome.as_ref().err().map(code_of));
        world.signed_in(outcome);
    }
}

#[then(expr = "neither setting was refused")]
fn neither_refused(world: &mut Accounts) {
    assert_eq!(
        world.outcomes,
        [None, None],
        "They were answered {:?}.",
        world.outcomes
    );
}

#[when(expr = "the same setting is sent again")]
async fn sent_again(world: &mut Accounts) {
    let setting = world.setting.clone().expect("Nothing has been set.");
    world.set(setting).await;
}

#[when(expr = "a setting of a new password is made with no request id")]
fn made_with_no_request_id(world: &mut Accounts) {
    world.failure = SetNewPassword::new(
        "",
        "a link",
        "a different long password",
        "a different long password",
        Some(world.moment()),
    )
    .err()
    .map(|refusal| refusal.code().to_owned());
}

// Asking what it is worth ------------------------------------------------------------------------

#[given(expr = "what the link is worth for setting a password has been asked")]
#[when(expr = "what the link is worth for setting a password is asked")]
async fn what_it_is_worth(world: &mut Accounts) {
    let query = WhatASetNewPasswordLinkIsWorth {
        link: world.link_in_hand(),
        followed_at: world.moment(),
    };
    let worth = world.mediator().query(query).await.expect("an answer");
    world
        .confirmations
        .set_new_password_worths
        .push(worth.code().to_owned());
}

#[then(expr = "the link is worth {string} for setting a password")]
fn the_link_is_worth(world: &mut Accounts, worth: String) {
    assert_eq!(
        world
            .confirmations
            .set_new_password_worths
            .last()
            .map(String::as_str),
        Some(worth.as_str())
    );
}

#[then(expr = "both askings about setting a password answer the same")]
fn both_answer_the_same(world: &mut Accounts) {
    let worths = &world.confirmations.set_new_password_worths;
    assert_eq!(worths.len(), 2, "{} answers came back.", worths.len());
    assert_eq!(worths[0], worths[1]);
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "{string} is the password of the account for {string}")]
async fn is_the_password(world: &mut Accounts, password: String, address: String) {
    let account = world.the_account_at(&address).await;
    let checked = world
        .passwords()
        .check(&password, account.password_hash())
        .await
        .expect("checked");
    assert!(checked.matches, "It is not the account's password.");
}

#[then(expr = "it is answered with that account")]
fn answered_with_that_account(world: &mut Accounts) {
    let held = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    let answered = world.answers.last().cloned().flatten();
    assert_eq!(answered.map(|id| id.value().to_owned()), Some(held));
}
