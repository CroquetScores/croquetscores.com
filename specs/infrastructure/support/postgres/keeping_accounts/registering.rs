//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, that register
//! accounts and do things to them: confirm, rename, move, link to Google, key and forget them.

use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_domain::accounts::account::{Account, AccountId, ApiKeyId};
use croquetscores_domain::accounts::value_objects::api_key_label::ApiKeyLabel;
use croquetscores_domain::accounts::value_objects::api_key_limits::ApiKeyLimits;
use croquetscores_domain::accounts::value_objects::api_key_scope::ApiKeyScope;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::accounts::value_objects::person_name::PersonName;
use cucumber::{given, when};

use super::{KeepingAccounts, code_of};

/// Registers an account at `address`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made, as
/// `KeepingAccounts::register` says.
#[given(expr = "an account is registered at {string}")]
#[when(expr = "an account is registered at {string}")]
#[given(expr = "another account is registered at {string}")]
#[when(expr = "another account is registered at {string}")]
#[given(expr = "an account for {string} is registered")]
#[when(expr = "an account for {string} is registered")]
#[given(expr = "another account for {string} is registered")]
#[when(expr = "another account for {string} is registered")]
async fn an_account_is_registered(world: &mut KeepingAccounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

/// Registers the account `id` at `address`, and keeps it.
///
/// # Panics
///
/// Where `id` is not an account's id, `address` is not an email address, or the scenario's database
/// cannot be made. Where `KeepingAccounts::register` does, as it says.
#[given(expr = "an account {string} is registered at {string}")]
#[when(expr = "an account {string} is registered at {string}")]
async fn an_account_with_its_id_is_registered(
    world: &mut KeepingAccounts,
    id: String,
    address: String,
) {
    world
        .register(&address, AccountId::from_str(&id).expect("an account's id"))
        .await;
}

/// Registers an account at `address`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made, as
/// `KeepingAccounts::register` says.
#[given(expr = "an account for {string}")]
async fn an_account_for(world: &mut KeepingAccounts, address: String) {
    world.register(&address, AccountId::mint()).await;
}

/// Brings an account at `address` over in the import, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, or the scenario's database cannot be made. Otherwise
/// never in practice: only where `Account::bring_over` does, and it says why it does not.
#[given(expr = "an account for {string} is brought over by the import")]
async fn brought_over(world: &mut KeepingAccounts, address: String) {
    world.ensure().await;
    let account = Account::bring_over(
        AccountId::mint(),
        &PersonName::new("Sam Someone").expect("a name"),
        &EmailAddress::new(&address).expect("an email address"),
        &world.hash(&address),
        "the imported hash",
        world.moment(),
    );
    world.keep(account, Some(&address)).await;
}

/// Appends a registration to a new account's stream, expecting the stream to be at version 1
/// already, and keeps the code of its refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made. Otherwise never in practice: only where
/// `Account::register` does, and it says why it does not.
#[when(expr = "an account is registered expecting its stream to have been added to")]
async fn registered_expecting_more(world: &mut KeepingAccounts) {
    world.ensure().await;
    let id = AccountId::mint();
    let address = EmailAddress::new("someone@example.com").expect("an email address");
    let account = Account::register(
        id.clone(),
        &address,
        &world.hash("someone@example.com"),
        world.moment(),
    );
    let events = account.recorded().to_vec();
    let projecting = Arc::clone(&world.keeping().projecting);
    let outcome = world
        .request(|| async { projecting.append_events(id.value(), 1, &events).await })
        .await;
    world.failure = outcome.err().map(|failure| code_of(&failure));
}

/// Confirms the account's email address, giving it the name `name`, and keeps it.
///
/// # Panics
///
/// Where `name` is not a person's name, no account has been registered, it cannot be read back, or
/// the account refuses to be confirmed. Otherwise never in practice: only where `Account::confirm`
/// does, and it says why it does not.
#[given(expr = "the account's email address is confirmed as {string}")]
#[when(expr = "the account's email address is confirmed as {string}")]
async fn confirmed_as(world: &mut KeepingAccounts, name: String) {
    let name = PersonName::new(&name).expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

/// Confirms the address of the account last registered at `address`, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, `address` is not an email address, the account
/// cannot be read back, or it refuses to be confirmed. Otherwise never in practice: only where
/// `Account::confirm` does, and it says why it does not.
#[given(expr = "the account for {string} confirms its address")]
#[when(expr = "the account for {string} confirms its address")]
async fn the_account_for_confirms(world: &mut KeepingAccounts, address: String) {
    world.the_account_for(&address).await;
    let name = PersonName::new("Sam Someone").expect("a name");
    world
        .change(|account, at| account.confirm(&name, None, at).expect("confirmed"))
        .await;
}

/// Changes the account's name to `name`, and keeps it.
///
/// # Panics
///
/// Where `name` is not a person's name, no account has been registered, it cannot be read back, or
/// the account refuses the name. Otherwise never in practice: only where `Account::change_name`
/// does, and it says why it does not.
#[given(expr = "the account's name is changed to {string}")]
#[when(expr = "the account's name is changed to {string}")]
async fn name_changed(world: &mut KeepingAccounts, name: String) {
    let name = PersonName::new(&name).expect("a name");
    world
        .change(|account, at| account.change_name(&name, at).expect("renamed"))
        .await;
}

/// Asks to move the account to `address`, as `reference`, and keeps it.
///
/// # Panics
///
/// Where `address` is not an email address, no account has been registered, it cannot be read back,
/// or the account refuses to be asked. Otherwise never in practice: only where
/// `Account::ask_to_change_email_address` does, and it says why it does not.
#[given(expr = "moving the account to {string} is asked for, as {string}")]
#[when(expr = "moving the account to {string} is asked for, as {string}")]
async fn moving_asked(world: &mut KeepingAccounts, address: String, reference: String) {
    let address = EmailAddress::new(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .ask_to_change_email_address(&address, &reference, at)
                .expect("asked");
        })
        .await;
}

/// Moves the account to `address`, keeping `hash` as its email address hash.
///
/// # Panics
///
/// Where `address` is not an email address, no account has been registered, it cannot be read back,
/// or the account refuses to be moved. Otherwise never in practice: only where
/// `Account::change_email_address` does, and it says why it does not.
#[given(expr = "the account is moved to {string} with the email address hash {string}")]
#[when(expr = "the account is moved to {string} with the email address hash {string}")]
async fn moved_with_hash(world: &mut KeepingAccounts, address: String, hash: String) {
    let address = EmailAddress::new(&address).expect("an email address");
    world
        .change(|account, at| {
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// Moves the account last registered at `from` to `to`, confirming it first where it is not.
///
/// # Panics
///
/// Where no account was registered at `from`, either is not an email address, the account cannot be
/// read back, or it refuses to be confirmed or moved. Otherwise never in practice: only where
/// `Account::change_email_address` or `Account::confirm` does, and each says why it does not.
#[given(expr = "the account for {string} is moved to {string}")]
#[when(expr = "the account for {string} is moved to {string}")]
async fn the_account_for_is_moved(world: &mut KeepingAccounts, from: String, to: String) {
    world.the_account_for(&from).await;
    let hash = world.hash(&to);
    let address = EmailAddress::new(&to).expect("an email address");
    let name = PersonName::new("Sam Someone").expect("a name");
    // Only a confirmed account is moved, so one that is not is confirmed first.
    world
        .change(|account, at| {
            if !account.confirmed() {
                account
                    .confirm(&name, Some("a password hash"), at)
                    .expect("confirmed");
            }
            account
                .change_email_address(&address, &hash, at)
                .expect("moved");
        })
        .await;
}

/// Links the Google account `subject` to the account, and keeps it.
///
/// # Panics
///
/// Where no account has been registered, it cannot be read back, or the account refuses the Google
/// account. Otherwise never in practice: only where `Account::link_google_account` does, and it
/// says why it does not.
#[given(expr = "the Google account {string} is linked to the account")]
#[when(expr = "the Google account {string} is linked to the account")]
async fn google_linked(world: &mut KeepingAccounts, subject: String) {
    world
        .change(|account, at| account.link_google_account(&subject, at).expect("linked"))
        .await;
}

/// Makes an API key labelled `label` for the account, and keeps it.
///
/// # Panics
///
/// Where `label` is not a key's label, no account has been registered, it cannot be read back, or
/// the account refuses to make the key. Otherwise never in practice: only where
/// `Account::create_api_key` does, and it says why it does not.
#[given(expr = "the account makes a key labelled {string}")]
async fn makes_a_key(world: &mut KeepingAccounts, label: String) {
    let label = ApiKeyLabel::new(&label).expect("a label");
    world
        .change(|account, at| {
            account
                .create_api_key(
                    &ApiKeyId::mint(),
                    "a hash of the key",
                    &label,
                    ApiKeyScope::Read,
                    None,
                    &ApiKeyLimits::usual(),
                    at,
                )
                .expect("made");
        })
        .await;
}

/// Forgets the account, and keeps it.
///
/// # Panics
///
/// Where no account has been registered, or it cannot be read back. Otherwise never in practice:
/// only where `Account::forget` does, and it says why it does not.
#[given(expr = "the account is forgotten")]
#[when(expr = "the account is forgotten")]
async fn the_account_is_forgotten(world: &mut KeepingAccounts) {
    world.change(Account::forget).await;
}

/// Forgets the first account kept, and keeps it.
///
/// # Panics
///
/// Where no account was kept, or it cannot be read back. Otherwise never in practice: only where
/// `Account::forget` does, and it says why it does not.
#[when(expr = "the first account is forgotten")]
async fn the_first_account_is_forgotten(world: &mut KeepingAccounts) {
    let first = world.kept_at(1);
    let account = world.read_back(&first).await.expect("read back");
    world.account = Some(account);
    world.change(Account::forget).await;
}

/// Forgets the account last registered at `address`, and keeps it.
///
/// # Panics
///
/// Where no account was registered at `address`, `address` is not an email address, or the account
/// cannot be read back. Otherwise never in practice: only where `Account::forget` does, and it says
/// why it does not.
#[given(expr = "the account for {string} is forgotten")]
#[when(expr = "the account for {string} is forgotten")]
async fn the_account_for_is_forgotten(world: &mut KeepingAccounts, address: String) {
    world.the_account_for(&address).await;
    world.change(Account::forget).await;
}
