// The steps of the accounts by the roles they hold: the read model the world's accounts are
// projected into, looked in, held, projected into again and rebuilt. Included by the steps of the
// read model's feature.
use std::sync::Arc;

use croquetscores_application::event_store::EventStore;
use croquetscores_application::operations::accounts::role_operations::AccountsByRole as _;
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::role::Role;
use croquetscores_domain::events::Event;
use croquetscores_infrastructure::accounts_by_role::AccountsByRole;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, code_of};

/// The role called `name`, as a feature writes it.
///
/// # Panics
///
/// Where there is no role called `name`.
fn role_called(name: &str) -> Role {
    Role::read(&name.to_lowercase().replace(' ', "-"))
        .unwrap_or_else(|| panic!("There is no role called {name}."))
}

impl Accounts {
    /// The read model of the accounts by the roles they hold.
    ///
    /// # Panics
    ///
    /// As `Accounts::postgres` does: where nothing keeps accounts yet.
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
#[given(expr = "the account is given the role {string}")]
async fn given_the_role(world: &mut Accounts, role: String) {
    let role = role_called(&role);
    world
        .change(|account, at| {
            let by = account.id().clone();
            account.add_role(role, &by, at).expect("given");
        })
        .await;
}

#[given(expr = "the role {string} is taken from the account")]
async fn taken_from_the_account(world: &mut Accounts, role: String) {
    let role = role_called(&role);
    world
        .change(|account, at| {
            let by = account.id().clone();
            account.remove_role(role, &by, at).expect("taken");
        })
        .await;
}

#[when(expr = "the accounts holding the role {string} are looked for")]
async fn looked_for(world: &mut Accounts, role: String) {
    let role = role_called(&role);
    let by_role = world.by_role();
    world.held_by_role = Some(
        world
            .request(|| async { by_role.holding(role).await })
            .await
            .expect("looked"),
    );
}

#[when(expr = "the accounts holding the role {string} are held")]
async fn held(world: &mut Accounts, role: String) {
    let role = role_called(&role);
    let by_role = world.by_role();
    world.held_by_role = Some(
        world
            .request(|| async { by_role.hold_every(role).await })
            .await
            .expect("held"),
    );
}

#[when(expr = "its roles are projected again")]
async fn projected_again(world: &mut Accounts) {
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

#[when(expr = "the role read model is rebuilt from the events")]
async fn rebuilt(world: &mut Accounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

#[when(expr = "the role read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut Accounts) {
    rebuild(world, Vec::new()).await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the rebuild fails.
async fn rebuild(world: &mut Accounts, streams: Vec<AccountId>) {
    let store = Arc::clone(&world.keeping().store);
    let by_role = world.by_role();
    let outcome = world
        .request(|| async {
            by_role.clear().await?;
            for stream in &streams {
                let events = store.events(stream.value()).await?;
                by_role.rebuild_from_stream(stream.value(), &events).await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
    assert_eq!(world.failure, None, "The rebuild failed.");
}

#[then(expr = "the account is among them")]
fn among_them(world: &mut Accounts) {
    let id = world.kept_at(1);
    assert!(world.the_held().contains(&id), "It is not among them.");
}

#[then(expr = "the account is among them, once")]
fn among_them_once(world: &mut Accounts) {
    let id = world.kept_at(1);
    assert_eq!(
        world.the_held().iter().filter(|held| **held == id).count(),
        1
    );
}

#[then(expr = "none is found")]
fn none_is_found(world: &mut Accounts) {
    assert!(
        world.the_held().is_empty(),
        "{:?} were found.",
        world.the_held()
    );
}
