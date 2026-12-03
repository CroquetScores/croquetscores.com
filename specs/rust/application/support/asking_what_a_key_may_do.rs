// The steps of asking what a key may do in a tournament, over the world of the application's
// features about accounts and tournaments and the steps of making keys: keys made through the
// application, asked about a tournament as an app asks, through the mediator the application's
// tournaments and keys are stood up in, and what that answered. Included by the steps of asking what
// a key may do in a tournament.
use croquetscores_application::operations::tournaments::what_a_key_may_do_in_tournament::{
    WhatAKeyMayDo, WhatAKeyMayDoInTournament,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_what_it_may_do(&mut self, key: String, tournament: String) {
        let outcome = self
            .mediator()
            .query(WhatAKeyMayDoInTournament { key, tournament })
            .await;
        self.tournaments.key_may_do = self.answered_or_refused(outcome);
    }

    fn that_keys(&self) -> String {
        self.keys_made
            .0
            .last()
            .map(|(_, key)| key.clone())
            .expect("No key was made.")
    }

    fn what_it_may_do(&self) -> WhatAKeyMayDo {
        self.tournaments
            .key_may_do
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
            .expect("Nothing was answered.")
    }
}

#[given(expr = "the key is for the tournament called {string}")]
fn for_the_tournament_called(world: &mut Accounts, name: String) {
    world.key_tournament = Some(world.tournament_named(&name).value().to_owned());
}

#[when(expr = "that key is asked what it may do in {string}")]
async fn that_key_asked(world: &mut Accounts, name: String) {
    let key = world.that_keys();
    let tournament = world.tournament_named(&name).value().to_owned();
    world.ask_what_it_may_do(key, tournament).await;
}

#[when(expr = "that key is asked what it may do in a tournament there is not")]
async fn that_key_asked_about_none(world: &mut Accounts) {
    let key = world.that_keys();
    world
        .ask_what_it_may_do(key, TournamentId::mint().value().to_owned())
        .await;
}

#[when(expr = "that key is asked what it may do in the tournament written as {string}")]
async fn that_key_asked_about_written_as(world: &mut Accounts, written: String) {
    let key = world.that_keys();
    world.ask_what_it_may_do(key, written).await;
}

// About the tournament the scenario looks at.
#[when(expr = "the key {string} is asked what it may do in the tournament")]
async fn the_key_asked(world: &mut Accounts, key: String) {
    let tournament = world.tournament_looked_at().value().to_owned();
    world.ask_what_it_may_do(key, tournament).await;
}

#[when(expr = "the key {string} is asked what it may do in a tournament there is not")]
async fn the_key_asked_about_none(world: &mut Accounts, key: String) {
    world
        .ask_what_it_may_do(key, TournamentId::mint().value().to_owned())
        .await;
}

#[then(expr = "the part of the key's account is {string}")]
fn the_part_is(world: &mut Accounts, part: String) {
    assert_eq!(world.what_it_may_do().part.code(), part);
}

#[then(expr = "the key may read the tournament")]
fn may_read(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_read, "It may not read.");
}

#[then(expr = "the key may not read the tournament")]
fn may_not_read(world: &mut Accounts) {
    assert!(!world.what_it_may_do().may_read, "It may read.");
}

#[then(expr = "the key may write to the tournament")]
fn may_write(world: &mut Accounts) {
    assert!(world.what_it_may_do().may_write, "It may not write.");
}

#[then(expr = "the key may not write to the tournament")]
fn may_not_write(world: &mut Accounts) {
    assert!(!world.what_it_may_do().may_write, "It may write.");
}

// Answered, and with nothing: a refusal is not nothing answered.
#[then(expr = "nothing is answered")]
fn nothing_answered(world: &mut Accounts) {
    assert_eq!(world.failure, None, "It was refused.");
    assert_eq!(world.tournaments.key_may_do, Some(None));
}
