//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, that find
//! accounts by their address, and project and rebuild what finds them.

use std::sync::Arc;

use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use cucumber::{given, then, when};
use sha2::{Digest, Sha256};

use super::{KeepingAccounts, Lookup, code_of};

/// Looks for the account for `address` in the read model, keeping what is found.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `address` is not an email address, or the read
/// model fails to look.
#[when(expr = "the account for {string} is looked for")]
async fn looked_for(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let by_address = world.by_address();
    let address = EmailAddress::new(&address).expect("an email address");
    world.found = world
        .request(|| async { by_address.find(&address).await })
        .await
        .expect("looked")
        .into();
}

/// Looks for the confirmed account for `address` in the read model, keeping what is found.
///
/// # Panics
///
/// Where nothing keeps accounts yet, `address` is not an email address, or the read model fails to
/// look.
#[when(expr = "the confirmed account for {string} is looked for")]
async fn confirmed_looked_for(world: &mut KeepingAccounts, address: String) {
    let by_address = world.by_address();
    let address = EmailAddress::new(&address).expect("an email address");
    world.found = world
        .request(|| async { by_address.find_confirmed(&address).await })
        .await
        .expect("looked")
        .into();
}

/// Checks something was looked for, and nothing was found.
///
/// # Panics
///
/// Where nothing was looked for, or something was found.
#[then(expr = "nothing is found")]
fn nothing_is_found(world: &mut KeepingAccounts) {
    assert_eq!(
        world.found,
        Lookup::NothingFound,
        "Something was found, or nothing was looked for."
    );
}

/// Checks the first account registered is what was found.
///
/// # Panics
///
/// Where something else, or nothing, was found.
#[then(expr = "it is found")]
fn it_is_found(world: &mut KeepingAccounts) {
    let first = world
        .first_registered_at
        .as_ref()
        .and_then(|address| world.registered_at.get(address))
        .and_then(|ids| ids.first())
        .cloned();
    assert_eq!(world.found.as_found().cloned(), first);
}

/// Checks the second account registered at the first address is what was found.
///
/// # Panics
///
/// Where something else, or nothing, was found.
#[then(expr = "the other account is found")]
fn the_other_is_found(world: &mut KeepingAccounts) {
    let other = world
        .first_registered_at
        .as_ref()
        .and_then(|address| world.registered_at.get(address))
        .and_then(|ids| ids.get(1))
        .cloned();
    assert_eq!(world.found.as_found().cloned(), other);
}

/// Checks the read model of accounts by email address holds `count` rows.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or it holds another number.
#[then(expr = "the read model holds {int} row(s)")]
async fn the_read_model_holds(world: &mut KeepingAccounts, count: usize) {
    assert_eq!(
        world
            .rows("select account_id from accounts_by_email_address")
            .await
            .len(),
        count
    );
}

/// Checks no row of the read model of accounts by email address holds an address hash.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds one.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the read model holds no address hash")]
async fn holds_no_hash(world: &mut KeepingAccounts) {
    let held = world
        .rows(
            "select account_id from accounts_by_email_address where email_address_hash is not null",
        )
        .await;
    assert!(held.is_empty());
}

/// Every row of the read model of accounts by email address, as JSON.
///
/// # Panics
///
/// As `KeepingAccounts::rows` does: where nothing keeps accounts yet, or where the database cannot
/// be reached or read.
async fn rows_as_text(world: &KeepingAccounts) -> Vec<String> {
    world
        .rows("select row_to_json(accounts_by_email_address)::text from accounts_by_email_address")
        .await
}

/// Checks no row of the read model of accounts by email address holds `words`.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds them.
#[then(expr = "no row of the read model contains {string}")]
async fn no_row_contains(world: &mut KeepingAccounts, words: String) {
    for row in rows_as_text(world).await {
        assert!(!row.contains(&words), "A row holds it: {row}");
    }
}

/// Checks no row of the read model of accounts by email address holds the SHA-256 of `words`, in
/// hex.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or a row holds it.
#[then(expr = "no row of the read model contains the SHA-256 of {string}")]
async fn no_row_contains_the_sha256(world: &mut KeepingAccounts, words: String) {
    let plain = hex::encode(Sha256::digest(words.as_bytes()));
    for row in rows_as_text(world).await {
        assert!(!row.contains(&plain), "A row holds it: {row}");
    }
}

/// The first event of `kind` of the first account kept, projected again by itself.
///
/// # Panics
///
/// Where no account was kept, where the first has no event of `kind`, where nothing keeps accounts
/// yet, or where its events cannot be read or the read model does not take the event.
async fn projected_again(world: &mut KeepingAccounts, kind: &str) {
    let first = world.kept_at(1);
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.events(first.value()).await })
        .await
        .expect("read");
    let event = events
        .into_iter()
        .find(|event| event.name() == kind)
        .expect("the event");
    let by_address = world.by_address();
    world
        .request(|| async {
            by_address
                .project(first.value(), 1, std::slice::from_ref(&event))
                .await
        })
        .await
        .expect("projected");
}

/// Projects the first account's registering again, by itself.
///
/// # Panics
///
/// Where no account was kept, or as `projected_again` does: the event cannot be read or is not
/// taken.
#[when(expr = "its registering is projected again")]
async fn registering_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-registered").await;
}

/// Projects the first account's confirming again, by itself.
///
/// # Panics
///
/// Where no account was kept, it has no confirming, or as `projected_again` does: the event cannot
/// be read or is not taken.
#[when(expr = "its confirming is projected again")]
async fn confirming_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-email-address-confirmed").await;
}

/// Projects the first account's forgetting again, by itself.
///
/// # Panics
///
/// Where no account was kept, it has no forgetting, or as `projected_again` does: the event cannot
/// be read or is not taken.
#[when(expr = "its forgetting is projected again")]
async fn forgetting_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-forgotten").await;
}

/// Projects the first account's move to another address again, by itself.
///
/// # Panics
///
/// Where no account was kept, it was never moved, or as `projected_again` does: the event cannot be
/// read or is not taken.
#[when(expr = "its move is projected again")]
async fn move_again(world: &mut KeepingAccounts) {
    projected_again(world, "account-email-address-changed").await;
}

/// Deletes every account's key, straight from the key store's table.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the database cannot be reached or does not take the
/// deletion.
#[given(expr = "every account's key is deleted")]
async fn every_key_is_deleted(world: &mut KeepingAccounts) {
    let database = world.database();
    sqlx::query("delete from account_keys")
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

/// Rebuilt as rebuilding the read models does: emptied, then each account's stream in turn, in the
/// order given.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `KeepingAccounts::postgres` says.
async fn rebuild(world: &mut KeepingAccounts, streams: Vec<AccountId>) {
    let by_address = world.by_address();
    let store = Arc::clone(&world.keeping().store);
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            by_address.clear().await?;
            for (stream, events) in &read {
                by_address
                    .rebuild_from_stream(stream.value(), events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Rebuilds the read model from the accounts kept, in the order they were kept.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from the accounts kept, the newest first.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `rebuild` says.
#[when(expr = "the read model is rebuilt from the events, the newest account first")]
async fn rebuilt_newest_first(world: &mut KeepingAccounts) {
    let streams = world.kept.iter().rev().cloned().collect();
    rebuild(world, streams).await;
}

/// Checks the rebuild did not fail.
///
/// # Panics
///
/// Where it failed.
#[then(expr = "it is rebuilt without failing")]
fn rebuilt_without_failing(world: &mut KeepingAccounts) {
    assert_eq!(world.failure, None, "It failed.");
}
