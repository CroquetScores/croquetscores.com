//! The steps of creating a tournament, over the world of the application's features about accounts
//! and tournaments: creations sent through the mediator the application's tournaments are stood up
//! in, and what they were answered with and what they kept read back. Included by the steps of
//! creating a tournament.
use croquetscores_application::operations::tournaments::itself::create_tournament::{
    CreateTournament, CreatedTournament,
};
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends the tournament the scenario describes to be created, as the reader signed in to the
    /// account written as `account`, and looks at it where it was.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or sending the creation panics, as
    /// `Mediator::send` says.
    async fn create_the_tournament(&mut self, account: &str) {
        let command = CreateTournament::new(
            account,
            self.website_asked_from(),
            self.tournament_to_create(true),
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        let answer = self.answered_or_refused(outcome);
        if let Some(created) = &answer {
            let name = self.tournament_to_create(true).name;
            self.created_tournament(created.id.clone(), &name);
        }
        self.tournaments.answer = answer;
    }

    /// What the last creation was answered with.
    ///
    /// # Panics
    ///
    /// Where nothing has been created yet, or the last creation was refused.
    fn the_answer(&self) -> &CreatedTournament {
        self.tournaments
            .answer
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }

    /// The first event of the tournament the request created, as it was kept.
    ///
    /// # Panics
    ///
    /// Where nothing has been created yet, the last creation was refused, the application's
    /// tournaments are not stood up or cannot be read, or the tournament recorded nothing.
    /// Otherwise never in practice: only where `Event::data` does, and it says why it does not.
    async fn the_creation(&self) -> serde_json::Value {
        let id = self.the_answer().id.clone();
        self.tournaments_keeping()
            .tournament_events(&id)
            .await
            .first()
            .expect("The tournament recorded nothing.")
            .data()
    }
}

/// Creates the tournament, as the reader signed in to the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or creating panics,
/// as `Accounts::create_the_tournament` says.
#[when(expr = "the reader signed in to the account for {string} creates the tournament")]
async fn creates(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.create_the_tournament(account.value()).await;
}

/// Creates the tournament, as the reader signed in to the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or creating panics, as
/// `Accounts::create_the_tournament` says.
#[when(expr = "the reader signed in to that account creates the tournament")]
async fn that_account_creates(world: &mut Accounts) {
    let account = world.account_held();
    world.create_the_tournament(&account).await;
}

/// Creates the tournament, as the reader signed in to the account written as `written`.
///
/// # Panics
///
/// Where creating panics, as `Accounts::create_the_tournament` says.
#[when(expr = "the reader signed in to the account written as {string} creates the tournament")]
async fn the_account_written_as_creates(world: &mut Accounts, written: String) {
    world.create_the_tournament(&written).await;
}

/// Checks the creation was answered with the address `address`.
///
/// # Panics
///
/// Where it was answered with another, nothing has been created yet, or it was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is answered with the address {string}")]
fn answered_with_the_address(world: &mut Accounts, address: String) {
    assert_eq!(world.the_answer().address.to_string(), address);
}

/// Checks the tournament the creation answered with is kept.
///
/// # Panics
///
/// Where it is not, nothing has been created yet, the creation was refused, or the application's
/// tournaments are not stood up or cannot be read.
#[then(expr = "the tournament it answered with is kept")]
async fn answered_with_is_kept(world: &mut Accounts) {
    let id = world.the_answer().id.clone();
    assert!(world.tournaments_keeping().tournament(&id).await.is_some());
}

/// Checks the tournament's creation was caused by the account at `address`.
///
/// # Panics
///
/// Where another account caused it, `address` is not an email address or no account was registered
/// at it, or the creation cannot be read back, as `Accounts::the_creation` says.
#[then(expr = "the tournament's creation was caused by the account for {string}")]
async fn creation_caused_by(world: &mut Accounts, address: String) {
    let account: AccountId = world.account_id_for(&address);
    assert_eq!(
        world.the_creation().await["createdBy"].as_str(),
        Some(account.value())
    );
}

/// Checks the tournament's creation happened at `moment`.
///
/// # Panics
///
/// Where it happened at another moment, or the creation cannot be read back, as
/// `Accounts::the_creation` says.
#[then(expr = "the tournament's creation happened at {string}")]
async fn creation_happened_at(world: &mut Accounts, moment: String) {
    assert_eq!(
        world.the_creation().await["occurredAt"].as_str(),
        Some(moment.as_str())
    );
}

/// Checks the two tournaments created have different ids.
///
/// # Panics
///
/// Where they have the same id, or other than two were created.
#[then(expr = "the two tournaments have different ids")]
fn different_ids(world: &mut Accounts) {
    let [first, second] = world.tournaments.created.as_slice() else {
        panic!("Two were not created: {:?}", world.tournaments.created);
    };
    assert_ne!(first, second);
}
