//! The steps of giving, taking and listing roles, over the world of the application's features
//! about accounts: requests sent through the mediator the application's accounts are stood up in,
//! as an administrator sends them from the accounts page. Included by the steps of giving, of
//! taking and of listing a role.
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::accounts::roles::accounts_with_role::{
    AccountWithRole, AccountsWithRole,
};
use croquetscores_application::operations::accounts::roles::add_role::AddRole;
use croquetscores_application::operations::accounts::roles::remove_role::RemoveRole;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of, role_called, role_written};

impl Accounts {
    /// Sends a giving of the role the scenario gave to the address it gave, as `asking`, and keeps
    /// what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no role or no address has been given, no part of the application has been stood up, or
    /// the mediator panics, as `Mediator::send` says.
    async fn give_the_role(&mut self, asking: &str) {
        let command = AddRole::new(
            asking,
            role_written(self.role.as_deref().expect("No role has been given.")),
            self.role_to.as_deref().expect("No address has been given."),
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// A taking of the role the scenario gave from the account it gave, as `asking`.
    ///
    /// # Panics
    ///
    /// Where no role or no account to take it from has been given.
    fn taking(&self, asking: &str) -> RemoveRole {
        RemoveRole::new(
            asking,
            role_written(self.role.as_deref().expect("No role has been given.")),
            self.role_from
                .as_deref()
                .expect("No account to take it from has been given."),
            self.moment(),
        )
    }

    /// The id of the account at `address`, as it is written.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`.
    async fn asking_id(&self, address: &str) -> String {
        self.the_account_at(address).await.id().value().to_owned()
    }

    /// Who caused the last thing the account at `address` recorded, as its event was kept.
    ///
    /// # Panics
    ///
    /// Where there is no account at `address`, it has recorded nothing, or its last event does not
    /// say who caused it.
    async fn last_caused_by(&self, address: &str) -> String {
        let id = self.the_account_at(address).await.id().clone();
        let events = self.events_of(&id).await;
        let (_, data) = events.last().expect("The account has recorded nothing.");
        data.get("createdBy")
            .and_then(serde_json::Value::as_str)
            .expect("The event says who caused it.")
            .to_owned()
    }
}

#[given(expr = "the address to give the role to is given as {string}")]
fn the_address_to_give_it_to(world: &mut Accounts, address: String) {
    world.role_to = Some(address);
}

#[given(expr = "the role to give is given as {string}")]
fn the_role_to_give(world: &mut Accounts, role: String) {
    world.role = Some(role);
}

/// Gives the role, as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no role or no address to give it to has been given, or
/// the mediator panics on the giving.
#[when(expr = "the reader signed in to the account for {string} gives the role")]
async fn gives_the_role(world: &mut Accounts, address: String) {
    let asking = world.the_account_at(&address).await.id().value().to_owned();
    world.give_the_role(&asking).await;
}

/// Gives the role, as an account never registered.
///
/// # Panics
///
/// Where no role or no address to give it to has been given, or the mediator panics on the giving.
#[when(expr = "the reader signed in to an account nobody has gives the role")]
async fn nobody_gives_the_role(world: &mut Accounts) {
    world.give_the_role(AccountId::mint().value()).await;
}

/// Gives the role, as the account written as `asking`.
///
/// # Panics
///
/// Where no role or no address to give it to has been given, or the mediator panics on the giving.
#[when(expr = "the reader signed in to the account written as {string} gives the role")]
async fn written_as_gives_the_role(world: &mut Accounts, asking: String) {
    world.give_the_role(&asking).await;
}

/// Whether `account` holds `role`, as the account says: the Administrator role by being one, and a
/// world ranking officer's by looking after its sport's rankings.
pub fn holds(account: &Account, role: Role) -> bool {
    role.sport_of_world_ranking_officer().map_or_else(
        || account.is_administrator(),
        |sport| account.world_ranking_sports().contains(&sport),
    )
}

/// Checks the account at `address` holds the role `role`.
///
/// # Panics
///
/// Where it does not, there is no account at `address`, or there is no role called `role`.
#[then(expr = "the account for {string} holds the role {string}")]
async fn holds_the_role(world: &mut Accounts, address: String, role: String) {
    let account = world.the_account_at(&address).await;
    assert!(
        holds(&account, role_called(&role)),
        "It does not hold {role}."
    );
}

/// Checks the last thing the account at `address` recorded was caused by the account at `by`.
///
/// # Panics
///
/// Where it was caused by another, there is no account at `address` or at `by`, the account at
/// `address` has recorded nothing, or its last event does not say who caused it.
#[then(
    expr = "the last thing the account for {string} recorded was caused by the account for {string}"
)]
async fn caused_by(world: &mut Accounts, address: String, by: String) {
    let by = world.the_account_at(&by).await.id().to_string();
    assert_eq!(world.last_caused_by(&address).await, by);
}

/// Checks the last thing the account at `address` recorded was not caused by the account at `by`.
///
/// # Panics
///
/// Where it was, there is no account at `address` or at `by`, the account at `address` has recorded
/// nothing, or its last event does not say who caused it.
#[then(
    expr = "the last thing the account for {string} recorded was not caused by the account for {string}"
)]
async fn not_caused_by(world: &mut Accounts, address: String, by: String) {
    let by = world.the_account_at(&by).await.id().to_string();
    assert_ne!(world.last_caused_by(&address).await, by);
}

// Taking ---------------------------------------------------------------------------------------

#[given(expr = "the role to take is given as {string}")]
fn the_role_to_take(world: &mut Accounts, role: String) {
    world.role = Some(role);
}

/// Gives the account at `address` as the one to take the role from.
///
/// # Panics
///
/// Where there is no account at `address`.
#[given(expr = "the account to take it from is the account for {string}")]
async fn to_take_it_from(world: &mut Accounts, address: String) {
    world.role_from = Some(world.asking_id(&address).await);
}

#[given(expr = "the account to take it from is one there is not")]
fn to_take_it_from_nobody(world: &mut Accounts) {
    world.role_from = Some(AccountId::mint().value().to_owned());
}

#[given(expr = "the account to take it from is written as {string}")]
fn to_take_it_from_written_as(world: &mut Accounts, written: String) {
    world.role_from = Some(written);
}

/// Takes the role, as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no role or no account to take it from has been given, no
/// part of the application has been stood up, or the mediator panics on the taking.
#[when(expr = "the reader signed in to the account for {string} takes the role")]
async fn takes_the_role(world: &mut Accounts, address: String) {
    let command = world.taking(&world.asking_id(&address).await);
    let outcome = world.mediator().send(command).await;
    world.answered_or_refused(outcome);
}

/// Made now, with the role and the account the scenario has said so far, and sent with the others
/// waiting when the scenario says.
///
/// # Panics
///
/// Where there is no account at `address`, or no role or no account to take it from has been given.
#[given(expr = "the reader signed in to the account for {string} is to take the role")]
async fn is_to_take_the_role(world: &mut Accounts, address: String) {
    let command = world.taking(&world.asking_id(&address).await);
    world.takings.0.push(command);
}

/// Each in a request of its own, all underway at once.
///
/// # Panics
///
/// Where other than two takings are waiting, no part of the application has been stood up, or the
/// mediator panics on either.
#[when(expr = "both are asked for at once")]
async fn both_at_once(world: &mut Accounts) {
    let takings = std::mem::take(&mut world.takings.0);
    assert_eq!(takings.len(), 2, "{} takings are waiting.", takings.len());
    let mediator = world.mediator();
    let outcomes: Vec<Result<(), Failure>> =
        futures::future::join_all(takings.into_iter().map(|command| mediator.send(command))).await;
    world.outcomes = outcomes
        .iter()
        .map(|outcome| outcome.as_ref().err().map(code_of))
        .collect();
}

/// Checks the account at `address` does not hold the role `role`.
///
/// # Panics
///
/// Where it does, there is no account at `address`, or there is no role called `role`.
#[then(expr = "the account for {string} does not hold the role {string}")]
async fn does_not_hold_the_role(world: &mut Accounts, address: String, role: String) {
    let account = world.the_account_at(&address).await;
    assert!(
        !holds(&account, role_called(&role)),
        "It still holds {role}."
    );
}

/// Checks how many of the accounts at `first` and `second` hold the role `role`.
///
/// # Panics
///
/// Where another number do, there is no account at either, or there is no role called `role`.
#[then(expr = "{int} of {string} and {string} holds the role {string}")]
async fn so_many_hold(
    world: &mut Accounts,
    many: usize,
    first: String,
    second: String,
    role: String,
) {
    let role = role_called(&role);
    let mut holding = 0;
    for address in [first, second] {
        if holds(&world.the_account_at(&address).await, role) {
            holding += 1;
        }
    }
    assert_eq!(holding, many);
}

// Listing ---------------------------------------------------------------------------------------

impl Accounts {
    /// The accounts the last listing answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed, or the listing was refused.
    fn listed(&self) -> &[AccountWithRole] {
        self.listed.as_deref().expect("Nothing has been listed.")
    }

    /// The account called `name` among those the last listing answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed, or the listing was refused.
    fn listed_called(&self, name: &str) -> Option<&AccountWithRole> {
        self.listed().iter().find(|listed| listed.name == name)
    }
}

#[given(expr = "the role to list is given as {string}")]
fn the_role_to_list(world: &mut Accounts, role: String) {
    world.role = Some(role);
}

/// Lists the accounts with the role the scenario gave, as the account at `address`.
///
/// # Panics
///
/// Where there is no account at `address`, no role has been given, or the mediator panics on the
/// listing.
#[when(expr = "the reader signed in to the account for {string} lists the accounts with the role")]
async fn lists_the_accounts(world: &mut Accounts, address: String) {
    let query = AccountsWithRole {
        account: world.asking_id(&address).await,
        role: role_written(world.role.as_deref().expect("No role has been given.")),
    };
    let outcome = world.mediator().query(query).await;
    world.listed = world.answered_or_refused(outcome);
}

/// Checks the account called `name` is among those answered.
///
/// # Panics
///
/// Where it is not, nothing has been listed, or the listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    assert!(
        world.listed_called(&name).is_some(),
        "It is not among {:?}.",
        world.listed()
    );
}

/// Checks the account called `name` is answered with the id of the account at `address`.
///
/// # Panics
///
/// Where it is answered with another or not at all, there is no account at `address`, nothing has
/// been listed, or the listing was refused.
#[then(expr = "the account {string} is answered with the id of the account for {string}")]
async fn is_answered_with_the_id(world: &mut Accounts, name: String, address: String) {
    let id = world.asking_id(&address).await;
    assert_eq!(
        world.listed_called(&name).map(|listed| listed.id.as_str()),
        Some(id.as_str())
    );
}

/// Checks the account called `name` is not among those answered.
///
/// # Panics
///
/// Where it is, nothing has been listed, or the listing was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the account {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(world.listed_called(&name).is_none(), "It was answered.");
}

/// Checks the first account answered is called `name`.
///
/// # Panics
///
/// Where it is called something else or none is answered, nothing has been listed, or the listing
/// was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first account answered is {string}")]
fn the_first_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world.listed().first().map(|listed| listed.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the second account answered is called `name`.
///
/// # Panics
///
/// Where it is called something else or fewer are answered, nothing has been listed, or the listing
/// was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second account answered is {string}")]
fn the_second_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world.listed().get(1).map(|listed| listed.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks no account is answered.
///
/// # Panics
///
/// Where some are, nothing has been listed, or the listing was refused.
#[then(expr = "no account is answered")]
fn none_answered(world: &mut Accounts) {
    assert!(
        world.listed().is_empty(),
        "{:?} were answered.",
        world.listed()
    );
}
