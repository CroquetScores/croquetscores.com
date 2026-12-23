//! The steps of listing a tournament's managers, over the world of the application's features about
//! accounts and tournaments: listings asked through the mediator the application's tournaments are
//! stood up in, about the tournament the scenario looks at, and what they answered, each manager
//! found by its account's id. Included by the steps of listing the managers.
use croquetscores_application::operations::tournaments::its_people::managers_of_tournament::{
    ListedManager, ManagersListed, ManagersOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Lists the managers of the tournament asked about as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote the tournament asked about nor looks at one, no part of the
    /// application has been stood up, or the mediator panics on the listing.
    async fn list_the_managers(&mut self, account: &str) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        let outcome = self
            .mediator()
            .query(ManagersOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.managers_listed = self.answered_or_refused(outcome);
    }

    /// The managers answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn the_managers_listed(&self) -> &ManagersListed {
        self.tournaments
            .managers_listed
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }

    /// The manager answered for the account registered at `address`, or nothing.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, nothing has been listed yet, or listing was
    /// refused.
    fn the_manager_answered(&self, address: &str) -> Option<&ListedManager> {
        let id = self.account_id_for(address);
        self.the_managers_listed()
            .managers
            .iter()
            .find(|manager| manager.id == id.value())
    }

    /// The manager answered for the account registered for `address`.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, nothing has been listed yet, listing was
    /// refused, or that account is not answered as a manager.
    fn the_manager_answered_for(&self, address: &str) -> &ListedManager {
        self.the_manager_answered(address)
            .unwrap_or_else(|| panic!("The account for {address} is not answered."))
    }
}

/// Lists the managers of the tournament as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario neither wrote the tournament asked
/// about nor looks at one, no part of the application has been stood up, or the mediator panics on
/// the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the managers of the tournament"
)]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_managers(account.value()).await;
}

/// Lists the managers of the tournament as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario neither wrote the tournament asked about
/// nor looks at one, no part of the application has been stood up, or the mediator panics on the
/// listing.
#[when(expr = "the reader signed in to that account lists the managers of the tournament")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_managers(&account).await;
}

/// Lists the managers of the tournament as the account written as `written`.
///
/// # Panics
///
/// Where the scenario neither wrote the tournament asked about nor looks at one, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account written as {string} lists the managers of the tournament"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_managers(&written).await;
}

/// Checks the account for `address` is answered as a manager.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or that account is not answered as a manager.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is answered as a manager")]
fn answered(world: &mut Accounts, address: String) {
    world.the_manager_answered_for(&address);
}

/// Checks the account for `address` is not answered as a manager.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or that account is answered as a manager.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is not answered as a manager")]
fn not_answered(world: &mut Accounts, address: String) {
    assert_eq!(world.the_manager_answered(&address), None);
}

/// Checks the account for `address` is the first manager answered.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// or another manager, or none, is answered first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account for {string} is the first manager answered")]
fn answered_first(world: &mut Accounts, address: String) {
    let id = world.account_id_for(&address);
    assert_eq!(
        world
            .the_managers_listed()
            .managers
            .first()
            .map(|manager| manager.id.as_str()),
        Some(id.value())
    );
}

/// Checks how many managers are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} manager(s) is/are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_managers_listed().managers.len(), count);
}

/// Checks the manager answered for `address` is named `name`.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a manager, or it is answered with another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager answered for {string} is named {string}")]
fn answered_named(world: &mut Accounts, address: String, name: String) {
    assert_eq!(world.the_manager_answered_for(&address).name, name);
}

/// Checks the manager answered for `address` is said to be the reader.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a manager, or it is not said to be the reader.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager answered for {string} is said to be the reader")]
fn answered_as_the_reader(world: &mut Accounts, address: String) {
    assert!(world.the_manager_answered_for(&address).is_reader);
}

/// Checks the manager answered for `address` is not said to be the reader.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a manager, or it is said to be the reader.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager answered for {string} is not said to be the reader")]
fn not_answered_as_the_reader(world: &mut Accounts, address: String) {
    assert!(!world.the_manager_answered_for(&address).is_reader);
}

/// Checks the manager answered for `address` is answered with the email address `email_address`.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a manager, or it is answered with another email address, or
/// none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager answered for {string} is answered with the email address {string}")]
fn answered_with_the_address(world: &mut Accounts, address: String, email_address: String) {
    assert_eq!(
        world.the_manager_answered_for(&address).email_address,
        Some(email_address)
    );
}

/// Checks the manager answered for `address` is answered with no email address.
///
/// # Panics
///
/// Where no account was registered for `address`, nothing has been listed yet, listing was refused,
/// that account is not answered as a manager, or it is answered with an email address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager answered for {string} is answered with no email address")]
fn answered_with_no_address(world: &mut Accounts, address: String) {
    assert_eq!(world.the_manager_answered_for(&address).email_address, None);
}

/// Checks the managers are answered as ones the reader may change.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or they are answered as ones the reader
/// may not change.
#[then(expr = "the managers are answered as ones the reader may change")]
fn may_change(world: &mut Accounts) {
    assert!(world.the_managers_listed().may_change);
}

/// Checks the managers are answered as ones the reader may not change.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or they are answered as ones the reader
/// may change.
#[then(expr = "the managers are answered as ones the reader may not change")]
fn may_not_change(world: &mut Accounts) {
    assert!(!world.the_managers_listed().may_change);
}
