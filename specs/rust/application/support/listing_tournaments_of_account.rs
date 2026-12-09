// The steps of asking for the tournaments of the account the reader is signed in to, over the
// world of the application's features about accounts and tournaments: askings sent through the
// mediator the application's tournaments are stood up in, and what they answered. Included by the
// steps of asking for an account's tournaments.
use croquetscores_application::operations::tournaments::tournaments_of_account::{
    TournamentOfAccount, TournamentsOfAccount,
};
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_the_tournaments_of(&mut self, account: String, website: &str, year: i32) {
        let outcome = self
            .mediator()
            .query(TournamentsOfAccount {
                account,
                website: website.to_owned(),
                year,
            })
            .await;
        self.tournaments.of_account = self.answered_or_refused(outcome);
    }

    // The tournaments answered, once asking was not refused: a step reading them from a refused
    // request would say there are none when the truth is that nobody was told.
    fn the_tournaments_of_account_answered(&self) -> &[TournamentOfAccount] {
        self.tournaments
            .of_account
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    fn the_tournament_of_account_called(&self, name: &str) -> &TournamentOfAccount {
        let answered = self.the_tournaments_of_account_answered();
        answered
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} is not among {answered:?}."))
    }
}

#[when(expr = "the tournaments of the account for {string} in {int} are asked for")]
async fn asked_for(world: &mut Accounts, address: String, year: i32) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

#[when(expr = "the tournaments of the account for {string} on {string} in {int} are asked for")]
async fn asked_for_on(world: &mut Accounts, address: String, website: String, year: i32) {
    let account = world.account_id_for(&address).value().to_owned();
    world
        .ask_for_the_tournaments_of(account, &website, year)
        .await;
}

// A forgotten account is no longer found by its address, so it is named by the id taken hold of
// before it was forgotten.
#[when(expr = "the tournaments of the account taken hold of in {int} are asked for")]
async fn asked_for_the_one_held(world: &mut Accounts, year: i32) {
    let account = world.account_held();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

#[when(expr = "the tournaments of the account written as {string} in {int} are asked for")]
async fn asked_for_written_as(world: &mut Accounts, written: String, year: i32) {
    world
        .ask_for_the_tournaments_of(written, "croquetscores.com", year)
        .await;
}

#[when(expr = "the tournaments of an account there is not in {int} are asked for")]
async fn asked_for_nobody(world: &mut Accounts, year: i32) {
    let account = AccountId::mint().value().to_owned();
    world
        .ask_for_the_tournaments_of(account, "croquetscores.com", year)
        .await;
}

#[then(expr = "the account's tournament {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.the_tournament_of_account_called(&name);
}

#[then(expr = "the account's tournament {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    let answered = world.the_tournaments_of_account_answered();
    assert!(
        !answered.iter().any(|each| each.name == name),
        "{name} is among {answered:?}."
    );
}

#[then(expr = "no tournament of the account is answered")]
fn none_answered(world: &mut Accounts) {
    let answered = world.the_tournaments_of_account_answered();
    assert!(answered.is_empty(), "Answered: {answered:?}.");
}

#[then(expr = "the account's part in the tournament {string} is {string}")]
fn part_is(world: &mut Accounts, name: String, part: String) {
    assert_eq!(
        world.the_tournament_of_account_called(&name).part.code(),
        part
    );
}
