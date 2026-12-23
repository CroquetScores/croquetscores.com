//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, that the later
//! scenarios ask: appends at once, forgetting, and what is kept after.

use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::accounts::account::{Account, AccountId};
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use croquetscores_domain::events::Event;
use cucumber::{given, then, when};

use super::{KeepingAccounts, code_of};

/// Appends the same account's registering twice, each as the first event of its stream, in a
/// request of its own, both underway at once, and keeps how each was answered.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says. Otherwise never
/// in practice: only where `Account::register` does, and it says why it does not.
#[when(expr = "two appends each register the same account at once")]
async fn two_appends_register_at_once(world: &mut KeepingAccounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::new("someone@example.com").expect("an email address");
    let events = Account::register(
        id.clone(),
        &address,
        &world.hash("someone@example.com"),
        world.moment(),
    )
    .recorded()
    .to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let unit_of_work = world.unit_of_work();
    let append = || async {
        unit_of_work
            .in_transaction(|| async { projecting.append_events(id.value(), 0, &events).await })
            .await
    };
    let (first, second) = tokio::join!(append(), append());
    world.outcomes = vec![
        first.err().map(|failure| code_of(&failure)),
        second.err().map(|failure| code_of(&failure)),
    ];
}

/// Checks exactly one of the two appends was refused, with `code`.
///
/// # Panics
///
/// Where neither or both were refused, or one was refused with another code.
#[then(expr = "one of them is refused with {string}")]
fn one_is_refused_with(world: &mut KeepingAccounts, code: String) {
    let refused: Vec<&Option<String>> = world
        .outcomes
        .iter()
        .filter(|outcome| outcome.is_some())
        .collect();
    assert_eq!(
        refused,
        [&Some(code)],
        "They were answered {:?}.",
        world.outcomes
    );
}

/// Checks exactly one of the two appends was kept.
///
/// # Panics
///
/// Where neither or both were kept.
#[then(expr = "the other is kept")]
fn the_other_is_kept(world: &mut KeepingAccounts) {
    assert_eq!(
        world
            .outcomes
            .iter()
            .filter(|outcome| outcome.is_none())
            .count(),
        1,
        "They were answered {:?}.",
        world.outcomes
    );
}

/// Forgets the account, appending its forgetting expecting its stream to be one event further on
/// than it is, and keeps the code of its refusal.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the account cannot be read
/// back. Otherwise never in practice: only where `Account::forget` does, and it says why it does
/// not.
#[when(expr = "the account is forgotten expecting its stream to have been added to")]
async fn forgotten_expecting_more(world: &mut KeepingAccounts) {
    let mut account = world.the_account().await;
    account.forget(world.moment());
    let id = account.id().clone();
    let expected = account.expected_version() + 1;
    let events = account.recorded().to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let outcome = world
        .request(|| async {
            projecting
                .append_events(id.value(), expected, &events)
                .await
        })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Checks every event kept of the account is kept exactly as it was noted.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event is kept differently.
#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert_eq!(world.events_of(&id).await, world.noted);
}

/// Checks the account's key is not marked as forgotten.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// the account has no key, or it is marked as forgotten.
#[then(expr = "the account's key is not marked as forgotten")]
async fn key_not_forgotten(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    let forgotten: bool =
        sqlx::query_scalar("select forgotten from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_one(&mut database.connect().await)
            .await
            .expect("the key");
    assert!(!forgotten, "The account's key is marked as forgotten.");
}

// Recorded and held, so that what is recorded next is kept in the same append.
impl KeepingAccounts {
    /// The account being recorded on and held, or the account read back afresh where none is held.
    ///
    /// # Panics
    ///
    /// Where none is held, as `the_account` does: where no account has been registered, where
    /// nothing keeps accounts yet, or where the account cannot be read back.
    async fn holding(&mut self) -> Account {
        match self.holding.take() {
            Some(account) => account,
            None => self.the_account().await,
        }
    }
}

/// Changes the account's name to `name`, holding the change to be kept with what follows.
///
/// # Panics
///
/// Where `name` is not a person's name, the account refuses it, or, where no account is held, no
/// account has been registered, nothing keeps accounts yet, or the account cannot be read back.
/// Otherwise never in practice: only where `Account::change_name` does, and it says why it does
/// not.
#[given(expr = "the account's name is changed to {string}, not yet kept")]
async fn renamed_not_kept(world: &mut KeepingAccounts, name: String) {
    let mut account = world.holding().await;
    let name = PersonName::new(&name).expect("a name");
    account.change_name(&name, world.moment()).expect("renamed");
    world.holding = Some(account);
}

/// Forgets the account, holding the forgetting to be kept with what follows.
///
/// # Panics
///
/// Where no account is held and none can be read back: no account has been registered, nothing
/// keeps accounts yet, or the account cannot be read back. Otherwise never in practice: only where
/// `Account::forget` does, and it says why it does not.
#[given(expr = "the account is forgotten, not yet kept")]
async fn forgotten_not_kept(world: &mut KeepingAccounts) {
    let mut account = world.holding().await;
    account.forget(world.moment());
    world.holding = Some(account);
}

/// Keeps everything the account held recorded, in one append.
///
/// # Panics
///
/// Where the account has recorded nothing to keep, or nothing keeps accounts yet.
#[when(expr = "what the account recorded is kept")]
async fn what_was_recorded_is_kept(world: &mut KeepingAccounts) {
    let account = world
        .holding
        .take()
        .expect("The account has recorded nothing to keep.");
    world.keep(account, None).await;
}

/// Deletes the account's key, straight from the key store's table.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// reached or does not take the deletion.
#[given(expr = "the account's key is deleted")]
async fn the_key_is_deleted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    sqlx::query("delete from account_keys where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("deleted");
}

// Marked forgotten where nothing else is done, as no forgetting the site does leaves it: what is
// asked is what sending does with an email whose account can no longer be written to.
/// Marks the account's key as forgotten, straight in the key store's table.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// reached or does not take the change.
#[given(expr = "the account's key is marked as forgotten, its emails left in the queue")]
async fn key_marked_forgotten(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let database = world.database();
    sqlx::query("update account_keys set forgotten = true where account_id = $1")
        .bind(id.value())
        .execute(&mut database.connect().await)
        .await
        .expect("marked");
}

/// Reserves `address` for a new account, of which nothing is kept yet.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `address` is not an email address, or the read
/// model refuses to reserve it.
#[given(expr = "the address {string} is reserved for a new account")]
async fn reserved_for_a_new_account(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let id = AccountId::mint();
    let by_address = world.by_address();
    let reserved = EmailAddress::new(&address).expect("an email address");
    world
        .request(|| async { by_address.reserve(&reserved, &id).await })
        .await
        .expect("reserved");
    world.reserved = Some(id);
}

/// Brings the account `address` was reserved for over in the import, and keeps it.
///
/// # Panics
///
/// Where no address was reserved, `address` is not an email address, or nothing keeps accounts yet.
/// Otherwise never in practice: only where `Account::bring_over` does, and it says why it does not.
#[given(expr = "that account is brought over by the import at {string}")]
async fn that_account_brought_over(world: &mut KeepingAccounts, address: String) {
    let id = world.reserved.clone().expect("No address was reserved.");
    let account = Account::bring_over(
        id,
        &PersonName::new("Sam Someone").expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        "the imported hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

// What the account's change of name says, read back with its key: what was kept, and not what was
// asked for, since the two differ only where the change was kept as forgotten.
/// Checks the account's change of name reads back as `name`.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, its events cannot be read
/// back, it has no change of name, or the change reads back as another name.
#[then(expr = "the change of name reads back as {string}")]
async fn the_change_of_name_reads_back_as(world: &mut KeepingAccounts, name: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let store = Arc::clone(&world.keeping().store);
    let events = world
        .request(|| async { store.events(id.value()).await })
        .await
        .expect("read back");
    let changed = events
        .iter()
        .find_map(|event| match event {
            Event::NameChanged(changed) => Some(changed.name.clone()),
            _ => None,
        })
        .expect("a change of name");
    assert_eq!(changed, name);
}

// A key made for the account and nothing else: what something gone wrong would leave.
/// Makes a key for the account `id`, of which nothing else is kept, and notes it.
///
/// # Panics
///
/// Where the scenario's database cannot be made, `id` is not an account's id, the key store
/// refuses to make the key, or it cannot then be read.
#[given(expr = "a key was made for the account {string}")]
async fn a_key_left_behind(world: &mut KeepingAccounts, id: String) {
    world.ensure().await;
    let id = AccountId::from_str(&id).expect("an account's id");
    let keys = Arc::clone(&world.keeping().keys);
    world
        .request(|| async { keys.make_for(id.value()).await })
        .await
        .expect("made");
    let kept = world.kept_key_of(&id).await.expect("the key made");
    world.key_made_before = Some((id, kept));
}

/// Checks the key kept for the account is the one made before.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or
/// another key or none is kept.
#[then(expr = "the account's key is the one made before")]
async fn the_key_made_before(world: &mut KeepingAccounts) {
    let (id, before) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert_eq!(world.kept_key_of(&id).await, Some(before));
}

/// Checks nothing is kept of the events of the account a key was made for.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or its
/// events are kept.
#[then(expr = "nothing is kept of the account's events")]
async fn nothing_kept_of_its_events(world: &mut KeepingAccounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made before.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

/// Checks nothing is kept of the events of the account a key was made for.
///
/// # Panics
///
/// Where no key was made before, nothing keeps accounts yet, the database cannot be read, or its
/// events are kept.
#[given(expr = "nothing is kept of the account")]
async fn nothing_kept_of_the_account(world: &mut KeepingAccounts) {
    let (id, _) = world
        .key_made_before
        .clone()
        .expect("No key was made for an account.");
    assert!(
        world.events_of(&id).await.is_empty(),
        "Its events are kept."
    );
}

/// Checks the last refusal was `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "sending is refused with {string}")]
fn sending_is_refused_with(world: &mut KeepingAccounts, code: String) {
    assert_eq!(
        world.failure.as_deref(),
        Some(code.as_str()),
        "Sending was not refused with it."
    );
}
