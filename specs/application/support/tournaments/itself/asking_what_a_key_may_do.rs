//! The steps of asking what a key may do in a tournament, over the world of the application's
//! features about accounts and tournaments and the steps of making keys: keys made through the
//! application, asked about a tournament as an app asks, through the mediator the application's
//! tournaments and keys are stood up in, and what that answered. Included by the steps of asking
//! what a key may do in a tournament. A reader signed in asks the same of their own account, and is
//! answered in the same shape, which these keep where a key's answer is kept.
use croquetscores_application::operations::tournaments::itself::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDo, WhatAKeyMayDoInTournament, WhatAReaderMayDoInTournament,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, Lookup};

impl Accounts {
    /// Asks what `key` may do in `tournament`, as an app asks, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or asking panics, as `Mediator::query`
    /// says.
    async fn ask_what_it_may_do(&mut self, key: String, tournament: String) {
        let outcome = self
            .mediator()
            .query(WhatAKeyMayDoInTournament { key, tournament })
            .await;
        self.tournaments.key_may_do = self
            .answered_or_refused(outcome)
            .map_or(Lookup::NotLookedFor, Lookup::from);
    }

    /// Asks what the reader signed in to the account for `address` may do in `tournament`, as an
    /// app known by their session asks, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, no part of the application has been stood
    /// up, or asking panics, as `Mediator::query` says.
    async fn ask_what_the_reader_may_do(&mut self, address: &str, tournament: String) {
        let account = self.account_id_for(address);
        let outcome = self
            .mediator()
            .query(WhatAReaderMayDoInTournament {
                account,
                tournament,
            })
            .await;
        self.tournaments.key_may_do = self
            .answered_or_refused(outcome)
            .map_or(Lookup::NotLookedFor, Lookup::Found);
    }

    /// The key made last.
    ///
    /// # Panics
    ///
    /// Where no key was made.
    fn that_keys(&self) -> String {
        self.keys_made
            .0
            .last()
            .map(|(_, key)| key.clone())
            .expect("No key was made.")
    }

    /// What the last asking answered the key may do.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, the asking was refused, or nothing was answered.
    fn what_it_may_do(&self) -> WhatAKeyMayDo {
        match &self.tournaments.key_may_do {
            Lookup::NotLookedFor => panic!("It was not answered: {:?}", self.failure),
            Lookup::NothingFound => panic!("Nothing was answered."),
            Lookup::Found(may_do) => *may_do,
        }
    }
}

/// Makes the next key for the tournament called `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the key is for the tournament called {string}")]
fn for_the_tournament_called(world: &mut Accounts, name: String) {
    world.key_tournament = Some(world.tournament_named(&name).value().to_owned());
}

/// Asks what the key made last may do in the tournament called `name`.
///
/// # Panics
///
/// Where no key was made, no tournament called `name` was created, or asking panics, as
/// `Accounts::ask_what_it_may_do` says.
#[when(expr = "that key is asked what it may do in {string}")]
async fn that_key_asked(world: &mut Accounts, name: String) {
    let key = world.that_keys();
    let tournament = world.tournament_named(&name).value().to_owned();
    world.ask_what_it_may_do(key, tournament).await;
}

/// Asks what the key made last may do in a tournament there is not.
///
/// # Panics
///
/// Where no key was made, or asking panics, as `Accounts::ask_what_it_may_do` says.
#[when(expr = "that key is asked what it may do in a tournament there is not")]
async fn that_key_asked_about_none(world: &mut Accounts) {
    let key = world.that_keys();
    world
        .ask_what_it_may_do(key, TournamentId::mint().value().to_owned())
        .await;
}

/// Asks what the key made last may do in the tournament written as `written`.
///
/// # Panics
///
/// Where no key was made, or asking panics, as `Accounts::ask_what_it_may_do` says.
#[when(expr = "that key is asked what it may do in the tournament written as {string}")]
async fn that_key_asked_about_written_as(world: &mut Accounts, written: String) {
    let key = world.that_keys();
    world.ask_what_it_may_do(key, written).await;
}

/// About the tournament the scenario looks at.
///
/// # Panics
///
/// Where the scenario looks at no tournament, or asking panics, as
/// `Accounts::ask_what_it_may_do` says.
#[when(expr = "the key {string} is asked what it may do in the tournament")]
async fn the_key_asked(world: &mut Accounts, key: String) {
    let tournament = world.tournament_looked_at().value().to_owned();
    world.ask_what_it_may_do(key, tournament).await;
}

/// Asks what `key` may do in a tournament there is not.
///
/// # Panics
///
/// Where asking panics, as `Accounts::ask_what_it_may_do` says.
#[when(expr = "the key {string} is asked what it may do in a tournament there is not")]
async fn the_key_asked_about_none(world: &mut Accounts, key: String) {
    world
        .ask_what_it_may_do(key, TournamentId::mint().value().to_owned())
        .await;
}

/// Asks what the reader signed in to the account for `address` may do in the tournament called
/// `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created, or asking panics, as
/// `Accounts::ask_what_the_reader_may_do` says.
#[when(expr = "the reader signed in to the account for {string} asks what they may do in {string}")]
async fn the_reader_asked(world: &mut Accounts, address: String, name: String) {
    let tournament = world.tournament_named(&name).value().to_owned();
    world.ask_what_the_reader_may_do(&address, tournament).await;
}

/// Asks what the reader signed in to the account for `address` may do in a tournament there is
/// not.
///
/// # Panics
///
/// Where asking panics, as `Accounts::ask_what_the_reader_may_do` says.
#[when(
    expr = "the reader signed in to the account for {string} asks what they may do in a tournament there is not"
)]
async fn the_reader_asked_about_none(world: &mut Accounts, address: String) {
    world
        .ask_what_the_reader_may_do(&address, TournamentId::mint().value().to_owned())
        .await;
}

/// Checks the part of the reader's account in the tournament is `part`.
///
/// # Panics
///
/// Where another part is answered, or nothing was answered, as `Accounts::what_it_may_do` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the part of the reader's account is {string}")]
fn the_readers_part_is(world: &mut Accounts, part: String) {
    assert_eq!(world.what_it_may_do().part.code(), part);
}

/// Checks the reader may read the tournament.
///
/// # Panics
///
/// Where they may not, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the reader may read the tournament")]
fn the_reader_may_read(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_read, "They may not read.");
}

/// Checks the reader may write to the tournament.
///
/// # Panics
///
/// Where they may not, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the reader may write to the tournament")]
fn the_reader_may_write(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_write, "They may not write.");
}

/// Checks the reader may not write to the tournament.
///
/// # Panics
///
/// Where they may, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the reader may not write to the tournament")]
fn the_reader_may_not_write(world: &mut Accounts) {
    assert!(!world.what_it_may_do().may_write, "They may write.");
}

/// Checks the part of the key's account in the tournament is `part`.
///
/// # Panics
///
/// Where another part is answered, or nothing was answered, as `Accounts::what_it_may_do` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the part of the key's account is {string}")]
fn the_part_is(world: &mut Accounts, part: String) {
    assert_eq!(world.what_it_may_do().part.code(), part);
}

/// Checks the key may read the tournament.
///
/// # Panics
///
/// Where it may not, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the key may read the tournament")]
fn may_read(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_read, "It may not read.");
}

/// Checks the key may not read the tournament.
///
/// # Panics
///
/// Where it may, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the key may not read the tournament")]
fn may_not_read(world: &mut Accounts) {
    assert!(!world.what_it_may_do().may_read, "It may read.");
}

/// Checks the key may write to the tournament.
///
/// # Panics
///
/// Where it may not, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the key may write to the tournament")]
fn may_write(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_write, "It may not write.");
}

/// Checks the key may not write to the tournament.
///
/// # Panics
///
/// Where it may, or nothing was answered, as `Accounts::what_it_may_do` says.
#[then(expr = "the key may not write to the tournament")]
fn may_not_write(world: &mut Accounts) {
    assert!(!world.what_it_may_do().may_write, "It may write.");
}

/// Answered, and with nothing: a refusal is not nothing answered.
///
/// # Panics
///
/// Where the asking was refused, or something was answered.
#[then(expr = "nothing is answered")]
fn nothing_answered(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.tournaments.key_may_do, Lookup::NothingFound);
}
