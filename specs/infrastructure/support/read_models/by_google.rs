//! The steps of the accounts by their Google account: the read model the world's accounts are
//! projected into, looked in, projected into again and rebuilt; and, for how a Google account is
//! kept, a read model of its own over the scenario's database, with the key the scenario names,
//! handed the linking event as the projecting store would hand it. Included by the steps of the
//! read model's feature.
use std::sync::Arc;

use croquetscores_application::operations::accounts::signing_in::sign_in_with_google::AccountsByGoogleAccount as _;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::{Event, GoogleAccountLinked};
use croquetscores_infrastructure::read_models::accounts_by_google_account::AccountsByGoogleAccount;
use cucumber::{given, then, when};

use crate::keeping_accounts::{KeepingAccounts, Opaque, code_of};

impl KeepingAccounts {
    /// The read model of the accounts by their Google account, over the scenario's database.
    ///
    /// # Panics
    ///
    /// As `postgres` does: where nothing keeps accounts yet.
    fn by_google(&self) -> Arc<AccountsByGoogleAccount> {
        Arc::clone(&self.postgres().by_google)
    }
}

/// Stands up what keeps accounts, and a read model of the accounts by their Google account over it,
/// keeping them with `key`.
///
/// # Panics
///
/// As `KeepingAccounts::ensure` does: where the scenario's database cannot be made.
#[given(expr = "the accounts by Google account read model, with the key {string}")]
async fn the_read_model(world: &mut KeepingAccounts, key: String) {
    world.ensure().await;
    world.keyed_google = Some(Opaque(Arc::new(AccountsByGoogleAccount::new(
        world.unit_of_work(),
        &key,
    ))));
}

/// Projects an account being linked to the Google account `subject` into the keyed read model.
///
/// # Panics
///
/// Where the keyed read model has not been made, or does not take the linking event.
#[when(expr = "an account is linked to the Google account {string}")]
async fn linked(world: &mut KeepingAccounts, subject: String) {
    let read_model = Arc::clone(
        &world
            .keyed_google
            .as_ref()
            .expect("There is no read model.")
            .0,
    );
    let id = AccountId::mint();
    let event = Event::GoogleAccountLinked(GoogleAccountLinked {
        created_by: id.to_string(),
        occurred_at: world.moment().to_iso_string(),
        subject,
    });
    world
        .request(|| async { read_model.project(id.value(), 2, &[event]).await })
        .await
        .expect("projected");
}

/// Checks the read model keeps the one Google account it holds as `hash`.
///
/// # Panics
///
/// Where the read model keeps another hash, or more or fewer than one, or where nothing keeps
/// accounts yet or the database cannot be read.
#[then(expr = "the Google account is kept as {string}")]
async fn kept_as(world: &mut KeepingAccounts, hash: String) {
    assert_eq!(
        world
            .rows("select subject_hash from accounts_by_google_account")
            .await,
        [hash]
    );
}

/// Checks no row of the read model holds `text`.
///
/// # Panics
///
/// Where a row of the read model holds `text`, or where nothing keeps accounts yet or the database
/// cannot be read.
#[then(expr = "nothing the read model keeps contains {string}")]
async fn nothing_contains(world: &mut KeepingAccounts, text: String) {
    for row in world
        .rows("select r::text from accounts_by_google_account r")
        .await
    {
        assert!(!row.contains(&text), "A row holds it: {row}");
    }
}

/// Looks for the account linked to the Google account `subject`, and keeps what was found.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or where looking fails.
#[when(expr = "the Google account {string} is looked for")]
async fn looked_for(world: &mut KeepingAccounts, subject: String) {
    let by_google = world.by_google();
    world.found = world
        .request(|| async { by_google.find(&subject).await })
        .await
        .expect("looked")
        .into();
}

/// Projects the linking of the first account kept into the read model again.
///
/// # Panics
///
/// Where no account was kept, where nothing keeps accounts yet, or where its events cannot be read
/// or the read model does not take them.
#[when(expr = "its linking is projected again")]
async fn linking_again(world: &mut KeepingAccounts) {
    let first = world.kept_at(1);
    let store = Arc::clone(&world.keeping().store);
    let by_google = world.by_google();
    world
        .request(|| async {
            let linking: Vec<Event> = store
                .events(first.value())
                .await?
                .into_iter()
                .filter(|event| event.name() == "account-google-account-linked")
                .collect();
            by_google.project(first.value(), 3, &linking).await
        })
        .await
        .expect("projected");
}

/// Rebuilds the read model from the events of every account kept.
///
/// # Panics
///
/// As `rebuild` does: where nothing keeps accounts yet, or where the rebuild fails.
#[when(expr = "the Google read model is rebuilt from the events")]
async fn rebuilt(world: &mut KeepingAccounts) {
    let streams = world.kept.clone();
    rebuild(world, streams).await;
}

/// Rebuilds the read model from no events.
///
/// # Panics
///
/// As `rebuild` does: where nothing keeps accounts yet, or where the rebuild fails.
#[when(expr = "the Google read model is rebuilt from no events")]
async fn rebuilt_from_none(world: &mut KeepingAccounts) {
    rebuild(world, Vec::new()).await;
}

/// Rebuilt as rebuilding the read models does: emptied, then each of `streams` in turn.
///
/// # Panics
///
/// Where nothing keeps accounts yet, as `postgres` does, or the rebuild fails.
async fn rebuild(world: &mut KeepingAccounts, streams: Vec<AccountId>) {
    let store = Arc::clone(&world.keeping().store);
    let by_google = world.by_google();
    let outcome = world
        .rebuilding(|| async {
            // Read before anything is written, as the rebuild reads a stream before handing it
            // over, since a read on the connection is refused while writes are kept back.
            let mut read = Vec::new();
            for stream in &streams {
                read.push((stream, store.events(stream.value()).await?));
            }
            by_google.clear().await?;
            for (stream, events) in &read {
                by_google
                    .rebuild_from_stream(stream.value(), events)
                    .await?;
            }
            Ok(())
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
    assert_eq!(world.failure, None, "The rebuild failed.");
}
