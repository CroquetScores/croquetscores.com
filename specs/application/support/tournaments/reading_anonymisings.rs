//! The steps of reading the anonymisings done before, over the world of the application's features
//! about accounts and tournaments: the query sent through the mediator the application's
//! tournaments are stood up in, and what it answered. Included by the steps of
//! `anonymisings_done.feature`.
use croquetscores_application::operations::tournaments::anonymising::anonymisings_done::{
    AnonymisingDone, AnonymisingsDone,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// What the last reading of the anonymisings done answered.
    ///
    /// # Panics
    ///
    /// Where nothing was answered.
    fn anonymisings_answered(&self) -> &[AnonymisingDone] {
        self.tournaments
            .anonymisings_done
            .as_deref()
            .expect("the anonymisings done were answered")
    }

    /// The anonymising answered `nth`, counting from 1.
    ///
    /// # Panics
    ///
    /// Where fewer were answered.
    fn anonymising_answered(&self, nth: usize) -> &AnonymisingDone {
        let answered = self.anonymisings_answered();
        answered
            .get(nth - 1)
            .unwrap_or_else(|| panic!("Only {} were answered.", answered.len()))
    }
}

// The order a step names an anonymising answered by.
fn place(ordinal: &str) -> usize {
    match ordinal {
        "first" => 1,
        "second" => 2,
        other => panic!("{other} is not an order a step names"),
    }
}

#[when(
    expr = "the reader signed in to the account for {string} reads the anonymisings done before"
)]
async fn reads_anonymisings(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let outcome = world
        .mediator()
        .query(AnonymisingsDone {
            account: account.value().to_owned(),
        })
        .await;
    world.tournaments.anonymisings_done = world.answered_or_refused(outcome);
}

#[then("no anonymising is answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.anonymisings_answered(), []);
}

#[then(expr = "{int} anonymising(s) is/are answered")]
fn count_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.anonymisings_answered().len(), count);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) anonymising answered has the comment "([^"]*)"$"#)]
fn answered_comment(world: &mut Accounts, ordinal: String, comment: String) {
    assert_eq!(
        world.anonymising_answered(place(&ordinal)).comment,
        comment.replace("\\n", "\n")
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first anonymising answered was done at {string}")]
fn answered_at(world: &mut Accounts, at: String) {
    assert_eq!(
        world.anonymising_answered(1).done_at.to_millis(),
        moment(&at).to_millis()
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first anonymising answered was done by {string}")]
fn answered_by(world: &mut Accounts, name: String) {
    assert_eq!(
        world.anonymising_answered(1).done_by.as_deref(),
        Some(name.as_str())
    );
}

#[then("the first anonymising answered was done by nobody named")]
fn answered_by_nobody(world: &mut Accounts) {
    assert_eq!(world.anonymising_answered(1).done_by, None);
}

#[then(expr = "the first anonymising answered chose {int} player(s)")]
fn answered_players(world: &mut Accounts, count: usize) {
    assert_eq!(world.anonymising_answered(1).players, count);
}

#[then(
    regex = r"^the first anonymising answered took the name out of (\d+) commentar(?:y|ies) or notes?$"
)]
fn answered_writing(world: &mut Accounts, count: usize) {
    assert_eq!(world.anonymising_answered(1).writing, count);
}

#[then("the first anonymising answered has an id before the second's")]
fn answered_in_order_of_ids(world: &mut Accounts) {
    let (first, second) = (world.anonymising_answered(1), world.anonymising_answered(2));
    assert!(
        first.id < second.id,
        "{} is answered before {}.",
        first.id,
        second.id
    );
}
