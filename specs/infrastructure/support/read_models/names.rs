//! The steps of what the accounts are called: the read model the world's accounts are projected
//! into, looked in, projected into again and rebuilt. Included by the steps of the read model's
//! feature.
use std::sync::Arc;

use croquetscores_application::operations::accounts::profile::account_names::AccountNames as _;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_infrastructure::read_models::account_names::AccountNames;
use cucumber::{given, then, when};

use crate::keeping_accounts::{KeepingAccounts, Lookup, code_of};

impl KeepingAccounts {
    /// The read model of what the accounts are called.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `KeepingAccounts::postgres` says.
    fn names(&self) -> Arc<AccountNames> {
        Arc::clone(&self.postgres().names)
    }

    /// The account registered last for `address`.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address, or no account was registered for it.
    pub fn account_registered_for(&self, address: &str) -> AccountId {
        self.registered_for(address)
            .last()
            .cloned()
            .unwrap_or_else(|| panic!("No account was registered for {address}."))
    }

    /// Every row of the read model, its account, its name and when it changed, in the order of the
    /// accounts.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or the read model cannot be read, as
    /// `KeepingAccounts::rows` says.
    async fn rows_of_names(&self) -> Vec<String> {
        self.rows(
            "select account_id || ' ' || name || ' ' || changed_at::text from account_names
              order by account_id",
        )
        .await
    }
}

/// Looks for the name of the account registered last for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet. Looking is never
/// in practice refused: the request holds its transaction until it is over.
#[when(expr = "the name of the account for {string} is looked for")]
async fn looked_for(world: &mut KeepingAccounts, address: String) {
    let id = world.account_registered_for(&address);
    let names = world.names();
    let found = world
        .request(|| async { names.of(&[id.value().to_owned()]).await })
        .await
        .expect("looked");
    world.name_found = found.get(id.value()).cloned().into();
    world.names_found = found.len();
}

/// The account's own events projected again, as appending them again would, from its first.
///
/// # Panics
///
/// Where no account is being changed, or nothing keeps accounts yet, or the account's events cannot
/// be read back or projected.
#[when(expr = "its names are projected again")]
async fn projected_again(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account is being changed.")
        .id()
        .clone();
    let store = Arc::clone(&world.keeping().store);
    let names = world.names();
    world
        .request(|| async {
            let events = store.events(id.value()).await?;
            names.project(id.value(), 1, &events).await
        })
        .await
        .expect("projected");
}

/// Rebuilds the read model from every account's events, in the order they were kept.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the name read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from every account's events, the newest account first.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the name read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut KeepingAccounts) {
    let streams = world.kept.iter().rev().cloned().collect();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from no events at all.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the name read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut KeepingAccounts) {
    rebuild(world, Vec::new()).await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::keeping` says.
async fn rebuild(world: &mut KeepingAccounts, streams: Vec<AccountId>) {
    let store = Arc::clone(&world.keeping().store);
    let names = world.names();
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            names.clear().await?;
            for (stream, events) in &read {
                names.rebuild_from_stream(stream.value(), events).await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Notes every row of the read model, to be compared with later.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the read model cannot be read.
#[given(expr = "the rows of the table of names are noted")]
async fn noted(world: &mut KeepingAccounts) {
    world.names_noted = world.rows_of_names().await;
}

/// Checks the read model's rows are the ones noted.
///
/// # Panics
///
/// Where no rows were noted, or the rows are not the ones noted, or nothing keeps accounts yet, or
/// the read model cannot be read.
#[then(expr = "the rows of the table of names are as they were noted")]
async fn as_noted(world: &mut KeepingAccounts) {
    assert!(!world.names_noted.is_empty(), "No rows were noted.");
    assert_eq!(world.rows_of_names().await, world.names_noted);
}

/// Checks the name found is `name`.
///
/// # Panics
///
/// Where no name was looked for, or the one found is not `name`.
#[then(expr = "the name found is {string}")]
fn name_found(world: &mut KeepingAccounts, name: String) {
    assert_eq!(world.name_found, Lookup::Found(name));
}

/// Checks how many names the last look found.
///
/// # Panics
///
/// Where it found some other number than `count`.
#[then(expr = "{int} name(s) is/are found")]
fn so_many_found(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(world.names_found, count);
}

/// Checks the last look found no name.
///
/// # Panics
///
/// Where no name was looked for, or one was found.
#[then(expr = "no name is found")]
fn no_name_found(world: &mut KeepingAccounts) {
    assert_eq!(world.name_found, Lookup::NothingFound);
}

/// Checks the row of the name of the account for `address` was last changed at `at`.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet, or the database
/// cannot be reached, or the row was last changed at some other moment, or is not there.
#[then(expr = "the row of the name of the account for {string} was last changed at {string}")]
async fn last_changed_at(world: &mut KeepingAccounts, address: String, at: String) {
    let id = world.account_registered_for(&address);
    let changed: Vec<String> = sqlx::query_scalar(
        "select to_char(changed_at at time zone 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
           from account_names where account_id = $1",
    )
    .bind(id.value())
    .fetch_all(&mut world.postgres().database.connect().await)
    .await
    .expect("the row");
    assert_eq!(changed, vec![at]);
}

// Not the moment the event says, which can be any, so no later than the database's now.
/// Checks the row of the name of the account for `address` was last changed no later than the
/// database's now.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet, or the database
/// cannot be reached, or the row was changed later than now, or is not there.
#[then(expr = "the row of the name of the account for {string} was last changed no later than now")]
async fn last_changed_by_now(world: &mut KeepingAccounts, address: String) {
    let id = world.account_registered_for(&address);
    let by_now: Vec<bool> =
        sqlx::query_scalar("select changed_at <= now() from account_names where account_id = $1")
            .bind(id.value())
            .fetch_all(&mut world.postgres().database.connect().await)
            .await
            .expect("the row");
    assert_eq!(by_now, vec![true]);
}
