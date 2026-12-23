//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: building it, and its
//! accounts and readers.

use crate::application;
use application::Built;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::given;
use std::str::FromStr;

use super::Maintained;

/// Builds the application as the site runs it, over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, or the
/// application cannot be built over it as the site.
#[given(expr = "the application is built with the site's own events and read models")]
async fn the_application_is_built(world: &mut Maintained) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

/// Sets the server's clock to read `moment`.
///
/// # Panics
///
/// Where the scenario has not built the application, or `moment` cannot be read as a moment, as
/// `ScenarioClock::reads` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the server's clock reads {string}")]
fn the_servers_clock_reads(world: &mut Maintained, moment: String) {
    world.built().clock().reads(&moment);
}

/// Registers and confirms an account for `address` at the moment the server's clock reads, and
/// keeps it.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, `address` is not an email address, or the account cannot be confirmed or kept.
/// Otherwise never in practice: only where `Account::confirm` or `Account::register` does, and each
/// says why it does not.
#[given(expr = "{string} has an account, confirmed")]
async fn has_an_account_confirmed(world: &mut Maintained, address: String) {
    let at = world.now();
    let id = AccountId::mint();
    let mut account = Account::register(
        id.clone(),
        &EmailAddress::new(&address).expect("an email address"),
        &format!("a hash of {address}"),
        at,
    );
    account
        .confirm(
            &PersonName::new("Sam Someone").expect("a name"),
            Some("a password hash"),
            at,
        )
        .expect("confirmed");
    world.keep(&mut account).await;
    world.accounts.insert(address, id);
}

/// Gives the account for `address` the role called `role`, and keeps it.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, there is no role called `role`, the scenario made no account for `address`, or the
/// account cannot be read, given the role or kept. Otherwise never in practice: only where
/// `Account::add_role` does, and it says why it does not.
#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Maintained, address: String, role: String) {
    let at = world.now();
    let role = Role::from_str(&role.to_lowercase().replace(' ', "-"))
        .unwrap_or_else(|_| panic!("There is no role called {role}."));
    let mut account = world.account_at(&address).await;
    account
        .add_role(role, &AccountId::mint(), at)
        .expect("given");
    world.keep(&mut account).await;
}

/// Has every request from now on come from the reader signed in to the account for `address`.
///
/// # Panics
///
/// Where the scenario made no account for `address`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the reader is signed in as {string}")]
fn the_reader_is_signed_in_as(world: &mut Maintained, address: String) {
    let id = world
        .accounts
        .get(&address)
        .unwrap_or_else(|| panic!("{address} has no account."))
        .clone();
    world.signed_in_as = Some(id);
}
