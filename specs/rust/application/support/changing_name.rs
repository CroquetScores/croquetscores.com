//! The steps of changing what an account is called, over the world of the application's features
//! about accounts: changes sent through the mediator changing is stood up in. Included by the steps
//! of changing a name.
use std::str::FromStr;

use croquetscores_application::operations::accounts::change_name::ChangeName;
use croquetscores_application::validation_behaviour::broken_by;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

impl Accounts {
    /// Changes, as the reader signed in to `account`, what the account is called to the new name
    /// the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no new name has been given, no part of the application has been stood up, the
    /// account's events cannot be read, or sending the change panics, as `Mediator::send` says.
    async fn change_name(&mut self, account: String) {
        let name = self.new_name.clone().expect("No new name has been given.");
        let command = ChangeName::new(&account, &name, self.moment());
        // How many events the account had before, so that what the change recorded can be told
        // from what was there already.
        self.events_before = match AccountId::from_str(&account) {
            Ok(id) => self.events_of(&id).await.len(),
            Err(_) => 0,
        };
        let outcome = self.mediator().send(command).await;
        self.broken = Vec::new();
        self.rules_checked = 0;
        if let Err(failure) = &outcome
            && let Some(broken) = broken_by(failure)
        {
            self.broken = broken.to_vec();
        }
        self.signed_in(outcome.map_err(|failure| code_of(&failure).into()));
    }

    /// The names of the events the account recorded, all of them or only those since the change.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, or its events cannot be read.
    async fn events_recorded(&self, address: &str, since_the_change: bool) -> Vec<String> {
        let id = self.the_account_at(address).await.id().clone();
        let skipped = if since_the_change {
            self.events_before
        } else {
            0
        };
        self.events_of(&id)
            .await
            .into_iter()
            .skip(skipped)
            .map(|(name, _)| name)
            .collect()
    }
}

#[given(expr = "the new name is given as one {int} characters long")]
fn a_name_this_long(world: &mut Accounts, length: usize) {
    world.new_name = Some("a".repeat(length));
}

#[given(expr = "the new name is given as {string}")]
fn the_new_name(world: &mut Accounts, name: String) {
    world.new_name = Some(name);
}

// Not refused: a scenario that says it was done is not about whether it could be.
/// Changes what the account at `address` is called, as the reader signed in to it.
///
/// # Panics
///
/// Where the change is refused, there is no account at `address`, or changing panics, as
/// `Accounts::change_name` says.
#[given(expr = "the reader signed in to the account for {string} has changed its name")]
async fn has_changed_its_name(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.change_name(account).await;
    assert_eq!(world.failure, None, "Changing it was refused.");
}

/// Changes what the account at `address` is called, as the reader signed in to it.
///
/// # Panics
///
/// Where there is no account at `address`, or changing panics, as `Accounts::change_name` says.
#[when(expr = "the reader signed in to the account for {string} changes its name")]
async fn changes_its_name(world: &mut Accounts, address: String) {
    let account = world.the_account_at(&address).await.id().value().to_owned();
    world.change_name(account).await;
}

/// Changes what the account taken hold of is called, as the reader signed in to it.
///
/// # Panics
///
/// Where no account has been taken hold of, or changing panics, as `Accounts::change_name` says.
#[when(expr = "the reader signed in to that account changes its name")]
async fn changes_that_accounts_name(world: &mut Accounts) {
    let account = world
        .confirmations
        .held
        .clone()
        .expect("No account has been taken hold of.");
    world.change_name(account).await;
}

/// Changes what the account written as `account` is called, as the reader signed in to it.
///
/// # Panics
///
/// Where changing panics, as `Accounts::change_name` says.
#[when(expr = "the reader signed in to the account written as {string} changes its name")]
async fn changes_written_as(world: &mut Accounts, account: String) {
    world.change_name(account).await;
}

/// Changes what an account nobody has is called, as the reader signed in to it.
///
/// # Panics
///
/// Where changing panics, as `Accounts::change_name` says.
#[when(expr = "the reader signed in to an account nobody has changes its name")]
async fn changes_nobodys(world: &mut Accounts) {
    world
        .change_name(AccountId::mint().value().to_owned())
        .await;
}

/// Checks the last event the account at `address` recorded is its name being changed.
///
/// # Panics
///
/// Where it is another, or none, there is no account at `address`, or its events cannot be read.
#[then(expr = "the last thing the account for {string} recorded is its name being changed")]
async fn last_is_the_name(world: &mut Accounts, address: String) {
    let names = world.events_recorded(&address, false).await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("account-name-changed")
    );
}

/// Checks the account at `address` has recorded no change of its name since the change.
///
/// # Panics
///
/// Where it has recorded one, there is no account at `address`, or its events cannot be read.
#[then(expr = "the account for {string} has recorded no change of its name")]
async fn no_change_of_name(world: &mut Accounts, address: String) {
    let names = world.events_recorded(&address, true).await;
    assert!(
        !names.iter().any(|name| name == "account-name-changed"),
        "It recorded one: {names:?}"
    );
}
