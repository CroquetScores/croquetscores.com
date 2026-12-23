//! The steps of the accounts somebody has shown are theirs: the read model the world's accounts are
//! projected into, looked in, projected into again, rebuilt and made by its migration. Included by
//! the steps of the read model's feature.
use std::sync::Arc;

use croquetscores_application::operations::accounts::signing_in::signed_in_account::{
    AccountSignedInTo, ConfirmedAccounts as _,
};
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_infrastructure::read_models::confirmed_accounts::ConfirmedAccounts;
use cucumber::{given, then, when};

use crate::keeping_accounts::{KeepingAccounts, Lookup, code_of};

/// Stands for a password's hash, which the read model asks only whether there is one of.
const A_HASH: &str = "a password's hash";

impl KeepingAccounts {
    /// The read model of the accounts confirmed.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, as `KeepingAccounts::postgres` says.
    fn confirmed(&self) -> Arc<ConfirmedAccounts> {
        Arc::clone(&self.postgres().confirmed)
    }

    /// Every row of the read model, its account, whether it has a password and when it changed, in
    /// the order of the accounts.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or the read model cannot be read, as
    /// `KeepingAccounts::rows` says.
    async fn rows_of_confirmed(&self) -> Vec<String> {
        self.rows(
            "select account_id || ' ' || has_password::text || ' ' || changed_at::text
               from confirmed_accounts
              order by account_id",
        )
        .await
    }

    /// Confirms the address of the account last registered at `address`, with `password_hash`, and
    /// keeps it.
    ///
    /// # Panics
    ///
    /// Where no account was registered at `address`, `address` is not an email address, the account
    /// cannot be read back, or it refuses to be confirmed.
    async fn confirm_with(&mut self, address: &str, password_hash: Option<&str>) {
        self.the_account_for(address).await;
        let name = PersonName::new("Sam Someone").expect("a name");
        self.change(|account, at| {
            account
                .confirm(&name, password_hash, at)
                .expect("confirmed");
        })
        .await;
    }
}

/// Confirms the address of the account last registered at `address`, giving it a password, as
/// registering does.
///
/// # Panics
///
/// As `KeepingAccounts::confirm_with` does.
#[given(expr = "the account for {string} confirms its address with a password")]
async fn confirms_with_a_password(world: &mut KeepingAccounts, address: String) {
    world.confirm_with(&address, Some(A_HASH)).await;
}

/// Confirms the address of the account last registered at `address`, giving it no password, as
/// signing in with Google does.
///
/// # Panics
///
/// As `KeepingAccounts::confirm_with` does.
#[given(expr = "the account for {string} confirms its address with no password")]
async fn confirms_with_no_password(world: &mut KeepingAccounts, address: String) {
    world.confirm_with(&address, None).await;
}

/// Gives the account last registered at `address` a password, in place of any it has.
///
/// # Panics
///
/// Where no account was registered at `address`, `address` is not an email address, the account
/// cannot be read back, or it refuses the password.
#[given(expr = "the account for {string} is given a password")]
async fn given_a_password(world: &mut KeepingAccounts, address: String) {
    world.the_account_for(&address).await;
    world
        .change(|account, at| account.set_new_password(A_HASH, at).expect("set"))
        .await;
}

/// Looks for the account registered last for `address` among those confirmed.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet. Looking is never
/// in practice refused: the request holds its transaction until it is over.
#[when(expr = "the account for {string} is looked for among those confirmed")]
async fn looked_for(world: &mut KeepingAccounts, address: String) {
    let id = world.account_registered_for(&address);
    let confirmed = world.confirmed();
    world.confirmed_found = world
        .request(|| async { confirmed.of(&id).await })
        .await
        .expect("looked")
        .into();
}

/// The account's own events projected again, as appending them again would, from its first.
///
/// # Panics
///
/// Where no account is being changed, or nothing keeps accounts yet, or the account's events cannot
/// be read back or projected.
#[when(expr = "its events are projected into the table of confirmed accounts again")]
async fn projected_again(world: &mut KeepingAccounts) {
    let id = world
        .account
        .as_ref()
        .expect("No account is being changed.")
        .id()
        .clone();
    let store = Arc::clone(&world.keeping().store);
    let confirmed = world.confirmed();
    world
        .request(|| async {
            let events = store.events(id.value()).await?;
            confirmed.project(id.value(), 1, &events).await
        })
        .await
        .expect("projected");
}

/// Rebuilds the read model from every account's events, in the order they were kept.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model of confirmed accounts is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from no events at all.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model of confirmed accounts is rebuilt from no events")]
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
    let confirmed = world.confirmed();
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            confirmed.clear().await?;
            for (stream, events) in &read {
                confirmed
                    .rebuild_from_stream(stream.value(), events)
                    .await?;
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
#[given(expr = "the rows of the table of confirmed accounts are noted")]
async fn noted(world: &mut KeepingAccounts) {
    world.confirmed_noted = world.rows_of_confirmed().await;
}

/// Checks the read model's rows are the ones noted.
///
/// # Panics
///
/// Where no rows were noted, or the rows are not the ones noted, or nothing keeps accounts yet, or
/// the read model cannot be read.
#[then(expr = "the rows of the table of confirmed accounts are as they were noted")]
async fn as_noted(world: &mut KeepingAccounts) {
    assert!(!world.confirmed_noted.is_empty(), "No rows were noted.");
    assert_eq!(world.rows_of_confirmed().await, world.confirmed_noted);
}

/// Makes the table again by its migration, over the events the scenario has kept since its database
/// was made, as it is made on a site that has events already.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the migration cannot be found or read, or the database cannot
/// be reached or does not take it.
#[when(expr = "the table of confirmed accounts is made again by its migration")]
async fn made_by_its_migration(world: &mut KeepingAccounts) {
    let sql = migration_ending("-confirmed-accounts.sql");
    let mut connection = world.database().connect().await;
    sqlx::query("drop table confirmed_accounts")
        .execute(&mut connection)
        .await
        .expect("dropped");
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&mut connection)
        .await
        .expect("applied");
}

/// The migration whose name ends with `ending`, found by the end of its name so that it is still
/// found when it is numbered again to follow a migration that landed first.
///
/// # Panics
///
/// Where no migration's name ends with `ending`, or it cannot be read.
fn migration_ending(ending: &str) -> String {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/crates/infrastructure/migrations");
    let file = std::fs::read_dir(&directory)
        .expect("the migrations")
        .map(|entry| entry.expect("a migration").path())
        .find(|path| path.to_string_lossy().ends_with(ending))
        .unwrap_or_else(|| panic!("No migration's name ends with {ending}."));
    std::fs::read_to_string(&file).expect("the migration")
}

/// Checks the last look found the account, with a password.
///
/// # Panics
///
/// Where no account was looked for, none was found, or it was found with no password.
#[then(expr = "it is found with a password")]
fn found_with_a_password(world: &mut KeepingAccounts) {
    assert_eq!(world.confirmed_found, found(true));
}

/// Checks the last look found the account, with no password.
///
/// # Panics
///
/// Where no account was looked for, none was found, or it was found with a password.
#[then(expr = "it is found with no password")]
fn found_with_no_password(world: &mut KeepingAccounts) {
    assert_eq!(world.confirmed_found, found(false));
}

/// What a look finds of an account given no role, as none here is.
fn found(has_password: bool) -> Lookup<AccountSignedInTo> {
    Lookup::Found(AccountSignedInTo {
        has_password,
        is_administrator: false,
    })
}

/// Checks the last look found no account.
///
/// # Panics
///
/// Where no account was looked for, or one was found.
#[then(expr = "it is not found among those confirmed")]
fn not_found(world: &mut KeepingAccounts) {
    assert_eq!(world.confirmed_found, Lookup::NothingFound);
}

/// Checks the confirmed row of the account for `address` was last changed at `at`.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet, or the database
/// cannot be reached, or the row was last changed at some other moment, or is not there.
#[then(expr = "the confirmed row of the account for {string} was last changed at {string}")]
async fn last_changed_at(world: &mut KeepingAccounts, address: String, at: String) {
    let id = world.account_registered_for(&address);
    let changed: Vec<String> = sqlx::query_scalar(
        "select to_char(changed_at at time zone 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
           from confirmed_accounts where account_id = $1",
    )
    .bind(id.value())
    .fetch_all(&mut world.postgres().database.connect().await)
    .await
    .expect("the row");
    assert_eq!(changed, vec![at]);
}

// Not the moment the event says, which can be any, so no later than the database's now.
/// Checks the confirmed row of the account for `address` was last changed no later than the
/// database's now.
///
/// # Panics
///
/// Where no account was registered for `address`, or nothing keeps accounts yet, or the database
/// cannot be reached, or the row was changed later than now, or is not there.
#[then(expr = "the confirmed row of the account for {string} was last changed no later than now")]
async fn last_changed_by_now(world: &mut KeepingAccounts, address: String) {
    let id = world.account_registered_for(&address);
    let by_now: Vec<bool> = sqlx::query_scalar(
        "select changed_at <= now() from confirmed_accounts where account_id = $1",
    )
    .bind(id.value())
    .fetch_all(&mut world.postgres().database.connect().await)
    .await
    .expect("the row");
    assert_eq!(by_now, vec![true]);
}
