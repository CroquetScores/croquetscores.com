//! The steps of the accounts by the roles they hold: the read model the world's accounts are
//! projected into, looked in, held, projected into again and rebuilt. Included by the steps of the
//! read model's feature.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::accounts::roles::role_operations::AccountsByRole as _;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::read_models::accounts_by_role::AccountsByRole;
use cucumber::{given, then, when};

use crate::keeping_accounts::{KeepingAccounts, code_of};

/// The role called `name`, as a feature writes it.
///
/// # Panics
///
/// Where there is no role called `name`.
fn role_called(name: &str) -> Role {
    Role::from_str(&name.to_lowercase().replace(' ', "-"))
        .unwrap_or_else(|_| panic!("There is no role called {name}."))
}

impl KeepingAccounts {
    /// The read model of the accounts by the roles they hold.
    ///
    /// # Panics
    ///
    /// As `KeepingAccounts::postgres` does: where nothing keeps accounts yet.
    fn by_role(&self) -> Arc<AccountsByRole> {
        Arc::clone(&self.postgres().by_role)
    }

    /// The accounts found holding a role.
    ///
    /// # Panics
    ///
    /// Where nothing has been looked for yet.
    fn the_held(&self) -> &[AccountId] {
        self.held_by_role
            .as_deref()
            .expect("Nothing has been looked for.")
    }
}

// Given by the account itself: who gives a role is for giving one to say.
/// Gives the account the scenario is doing things to the role `role`, and keeps it.
///
/// # Panics
///
/// Where there is no role called `role`, where no account has been registered or nothing keeps
/// accounts yet, or where the account cannot be read back, or where the account refuses the role.
/// Otherwise never in practice: only where `Account::add_role` does, and it says why it does not.
#[given(expr = "the account is given the role {string}")]
async fn given_the_role(world: &mut KeepingAccounts, role: String) {
    let role = role_called(&role);
    world
        .change(|account, at| {
            let by = account.id().clone();
            account.add_role(role, &by, at).expect("given");
        })
        .await;
}

/// Takes the role `role` from the account the scenario is doing things to, and keeps it.
///
/// # Panics
///
/// Where there is no role called `role`, where no account has been registered or nothing keeps
/// accounts yet, or where the account cannot be read back, or where the account refuses to give the
/// role up. Otherwise never in practice: only where `Account::remove_role` does, and it says why it
/// does not.
#[given(expr = "the role {string} is taken from the account")]
async fn taken_from_the_account(world: &mut KeepingAccounts, role: String) {
    let role = role_called(&role);
    world
        .change(|account, at| {
            let by = account.id().clone();
            account.remove_role(role, &by, at).expect("taken");
        })
        .await;
}

/// Looks in the read model for the accounts holding the role `role`.
///
/// # Panics
///
/// Where there is no role called `role`, where nothing keeps accounts yet, or where the read model
/// cannot be read.
#[when(expr = "the accounts holding the role {string} are looked for")]
async fn looked_for(world: &mut KeepingAccounts, role: String) {
    let role = role_called(&role);
    let by_role = world.by_role();
    world.held_by_role = Some(
        world
            .request(|| async { by_role.holding(role).await })
            .await
            .expect("looked"),
    );
}

/// Holds the accounts holding the role `role`, in a request of its own.
///
/// # Panics
///
/// Where there is no role called `role`, where nothing keeps accounts yet, or where the read model
/// cannot be read.
#[when(expr = "the accounts holding the role {string} are held")]
async fn held(world: &mut KeepingAccounts, role: String) {
    let role = role_called(&role);
    let by_role = world.by_role();
    world.held_by_role = Some(
        world
            .request(|| async { by_role.hold_every(role).await })
            .await
            .expect("held"),
    );
}

/// Projects the first account's events that add a role into the read model again, as its third
/// event onwards.
///
/// # Panics
///
/// Where no account was kept, where nothing keeps accounts yet, or where its events cannot be read
/// or projected.
#[when(expr = "its roles are projected again")]
async fn projected_again(world: &mut KeepingAccounts) {
    let first = world.kept_at(1);
    let store = Arc::clone(&world.keeping().store);
    let by_role = world.by_role();
    world
        .request(|| async {
            let given: Vec<Event> = store
                .events(first.value())
                .await?
                .into_iter()
                .filter(|event| event.name() == "account-role-added")
                .collect();
            by_role.project(first.value(), 3, &given).await
        })
        .await
        .expect("projected");
}

/// Rebuilds the read model from the stream of every account kept.
///
/// # Panics
///
/// As `rebuild` does: where nothing keeps accounts yet, or where the rebuild fails.
#[when(expr = "the role read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from no stream at all.
///
/// # Panics
///
/// As `rebuild` does: where nothing keeps accounts yet, or where the rebuild fails.
#[when(expr = "the role read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut KeepingAccounts) {
    rebuild(world, Vec::new()).await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the rebuild fails.
async fn rebuild(world: &mut KeepingAccounts, streams: Vec<AccountId>) {
    let store = Arc::clone(&world.keeping().store);
    let by_role = world.by_role();
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            by_role.clear().await?;
            for (stream, events) in &read {
                by_role.rebuild_from_stream(stream.value(), events).await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
    assert_eq!(world.failure, None, "The rebuild failed.");
}

/// Checks the first account kept is among the accounts found.
///
/// # Panics
///
/// Where no account was kept, where nothing has been looked for yet, or where the account is not
/// among those found.
#[then(expr = "the account is among them")]
fn among_them(world: &mut KeepingAccounts) {
    let id = world.kept_at(1);
    assert!(world.the_held().contains(&id), "It is not among them.");
}

/// Checks the first account kept is among the accounts found, and only once.
///
/// # Panics
///
/// Where no account was kept, where nothing has been looked for yet, or where the account is not
/// found exactly once.
#[then(expr = "the account is among them, once")]
fn among_them_once(world: &mut KeepingAccounts) {
    let id = world.kept_at(1);
    assert_eq!(
        world.the_held().iter().filter(|held| **held == id).count(),
        1
    );
}

/// Checks no account was found.
///
/// # Panics
///
/// Where nothing has been looked for yet, or where an account was found.
#[then(expr = "none is found")]
fn none_is_found(world: &mut KeepingAccounts) {
    assert!(
        world.the_held().is_empty(),
        "{:?} were found.",
        world.the_held()
    );
}
