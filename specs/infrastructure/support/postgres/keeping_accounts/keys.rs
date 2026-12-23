//! The steps of what keeps accounts, in `support/postgres/keeping_accounts.rs`, about the keys:
//! what is sealed with each account's key and how, and what is left once a key is gone.

use std::sync::Arc;

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_infrastructure::keys::account_event_sealing::PERSONAL;
use croquetscores_infrastructure::keys::account_keys::AccountKeys;
use cucumber::{given, then, when};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{KeepingAccounts, a_key};

impl KeepingAccounts {
    /// The account key kept of `id`, sealed as it is kept, or nothing where none is.
    ///
    /// # Panics
    ///
    /// Where nothing keeps accounts yet, or where the database cannot be reached or read.
    pub async fn kept_key_of(&self, id: &AccountId) -> Option<Vec<u8>> {
        let database = self.database();
        sqlx::query_scalar("select key from account_keys where account_id = $1")
            .bind(id.value())
            .fetch_optional(&mut database.connect().await)
            .await
            .expect("the account keys")
    }

    /// The account's own key, opened with the site's key as the store opens it: the nonce, the tag,
    /// then the key, bound to the account.
    ///
    /// # Panics
    ///
    /// Where the account has no key, where what is kept is shorter than a nonce and a tag or cannot
    /// be opened with the site's key, where nothing keeps accounts yet, or where the database
    /// cannot be reached or read.
    pub async fn key_of(&self, id: &AccountId) -> Vec<u8> {
        let sealed = self.kept_key_of(id).await.expect("The account has no key.");
        let site_key: [u8; 32] = Sha256::digest(self.keeping().site_key.as_bytes()).into();
        let (nonce, rest) = sealed.split_at(12);
        let (tag, text) = rest.split_at(16);
        let nonce: [u8; 12] = nonce.try_into().expect("a nonce");
        Aes256Gcm::new_from_slice(&site_key)
            .expect("a key")
            .decrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: &[text, tag].concat(),
                    aad: id.value().as_bytes(),
                },
            )
            .expect("the account's key, opened")
    }
}

/// Checks a key is kept for the account.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or no key is kept for it.
#[then(expr = "the account has a key")]
async fn the_account_has_a_key(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    assert!(world.kept_key_of(&id).await.is_some(), "It has no key.");
}

/// Checks the keys of the first two accounts kept differ.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no key or one that cannot be opened, as
/// `KeepingAccounts::key_of` says, or the two are the same.
#[then(expr = "the two accounts' keys differ")]
async fn the_two_keys_differ(world: &mut KeepingAccounts) {
    let (first, second) = (world.kept_at(1), world.kept_at(2));
    assert_ne!(world.key_of(&first).await, world.key_of(&second).await);
}

/// Checks no row of the key store holds the account's own key as it is.
///
/// # Panics
///
/// Where no account has been registered, its key cannot be opened, as `KeepingAccounts::key_of`
/// says, the database cannot be read, or a row holds the key.
#[then(expr = "no row of the account key store contains the account's key")]
async fn no_row_holds_the_key(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let key = world.key_of(&id).await;
    let database = world.database();
    let rows: Vec<Vec<u8>> = sqlx::query_scalar("select key from account_keys")
        .fetch_all(&mut database.connect().await)
        .await
        .expect("the keys");
    for row in rows {
        assert!(
            !row.windows(key.len())
                .any(|window| window == key.as_slice()),
            "A row holds the key."
        );
    }
}

/// Checks the key store holds no key.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or it holds a key.
#[then(expr = "no key was made")]
async fn no_key_was_made(world: &mut KeepingAccounts) {
    assert_eq!(
        world
            .rows("select account_id from account_keys")
            .await
            .len(),
        0
    );
}

/// Checks no event kept of the account holds `words`.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event holds them.
#[then(expr = "nothing kept of the account's events contains {string}")]
async fn nothing_kept_contains(world: &mut KeepingAccounts, words: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    for (_, _, data) in world.events_of(&id).await {
        assert!(
            !data.to_string().contains(&words),
            "An event holds it: {data}"
        );
    }
}

/// What the named event of the account at `position` keeps as its name.
///
/// # Panics
///
/// Where fewer than `position` accounts were kept, where the account has no confirming, or where
/// the database cannot be reached or read.
async fn kept_name_of(world: &KeepingAccounts, position: usize) -> Value {
    let id = world.kept_at(position);
    world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, name, _)| name == "account-email-address-confirmed")
        .map(|(_, _, data)| data["name"].clone())
        .expect("a confirming")
}

/// Checks what the confirmings of the first two accounts keep as their names differs.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no confirming, the database cannot be read,
/// or the two are the same.
#[then(expr = "what is kept of the two names differs")]
async fn the_two_names_differ(world: &mut KeepingAccounts) {
    assert_ne!(kept_name_of(world, 1).await, kept_name_of(world, 2).await);
}

/// Encrypts `text` for the account twice, keeping both.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the key store refuses to
/// encrypt.
#[when(expr = "{string} is encrypted for the account twice")]
async fn encrypted_twice(world: &mut KeepingAccounts, text: String) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let keys = Arc::clone(&world.keeping().keys);
    for _ in 0..2 {
        let encrypted = world
            .request(|| async { keys.encrypt(id.value(), &text).await })
            .await
            .expect("encrypted");
        world.encryptions.push(encrypted);
    }
}

/// Checks the two encryptions made differ.
///
/// # Panics
///
/// Where fewer than two encryptions were made, or the two are the same.
#[then(expr = "the two encryptions differ")]
fn the_two_encryptions_differ(world: &mut KeepingAccounts) {
    assert_ne!(world.encryptions[0], world.encryptions[1]);
}

/// Altering what is kept of the confirming's name of the account at `position`, by writing `name`
/// over it, where the store cannot see.
///
/// # Panics
///
/// Where fewer than `position` accounts were kept, where the account has no confirming, or where
/// the database cannot be reached or does not take the change.
async fn write_name_over(world: &KeepingAccounts, position: usize, name: Value) {
    let id = world.kept_at(position);
    let (version, _, mut data) = world
        .events_of(&id)
        .await
        .into_iter()
        .find(|(_, kind, _)| kind == "account-email-address-confirmed")
        .expect("a confirming");
    data["name"] = name;
    let database = world.database();
    sqlx::query("update events set data = $3 where stream_id = $1 and version = $2")
        .bind(id.value())
        .bind(version)
        .bind(data)
        .execute(&mut database.connect().await)
        .await
        .expect("altered");
}

/// Alters one letter of what the first account's confirming keeps as its name, where the store
/// cannot see.
///
/// # Panics
///
/// Where no account was kept, it has no confirming, what it keeps as the name is not text of at
/// least five bytes, the letter changed is not one byte, or the database cannot be reached or does
/// not take the change.
#[given(expr = "what is kept of the account's name has been altered in the database")]
async fn the_name_is_altered(world: &mut KeepingAccounts) {
    let kept = kept_name_of(world, 1).await;
    let text = kept.as_str().expect("a name kept as text").to_owned();
    let at = text.len() - 5;
    let changed = if &text[at..=at] == "A" { "B" } else { "A" };
    let altered = format!("{}{changed}{}", &text[..at], &text[at + 1..]);
    write_name_over(world, 1, Value::String(altered)).await;
}

/// Copies what the first account's confirming keeps as its name over the second's, where the
/// store cannot see.
///
/// # Panics
///
/// Where fewer than two accounts were kept, either has no confirming, or the database cannot be
/// reached or does not take the change.
#[given(
    expr = "what is kept of the first account's name has been copied over the second account's in the database"
)]
async fn the_name_is_copied(world: &mut KeepingAccounts) {
    let first = kept_name_of(world, 1).await;
    write_name_over(world, 2, first).await;
}

/// Notes every event kept of the account, as it is kept.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, or the database cannot be
/// read.
#[given(expr = "every event is noted")]
async fn every_event_is_noted(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    world.noted = world.events_of(&id).await;
}

/// Checks every event noted of the account is still kept.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or an event noted is gone.
#[then(expr = "the account's events are all still kept")]
async fn all_still_kept(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let now: Vec<i32> = world
        .events_of(&id)
        .await
        .into_iter()
        .map(|(version, _, _)| version)
        .collect();
    for (version, _, _) in &world.noted {
        assert!(now.contains(version), "Event {version} is gone.");
    }
}

/// Checks every event noted that held something personal is kept differently now.
///
/// # Panics
///
/// Where no account has been registered, nothing keeps accounts yet, the database cannot be read,
/// or such an event is gone or is kept as it was.
#[then(expr = "every event that held something personal is kept differently")]
async fn personal_kept_differently(world: &mut KeepingAccounts) {
    let id = world.account.as_ref().expect("No account.").id().clone();
    let now = world.events_of(&id).await;
    for (version, name, data) in &world.noted {
        if !PERSONAL.iter().any(|(kind, _)| kind == name) {
            continue;
        }
        let later = now
            .iter()
            .find(|(at, _, _)| at == version)
            .expect("still kept");
        assert_ne!(&later.2, data, "{name} is kept as it was.");
    }
}

/// Makes an account key store with no site's key, keeping the code of its refusal.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `KeepingAccounts::ensure` says.
#[when(expr = "an account key store is made with no site's key")]
async fn made_with_no_site_key(world: &mut KeepingAccounts) {
    world.ensure().await;
    world.failure = AccountKeys::new(world.unit_of_work(), None)
        .err()
        .map(|refused| refused.code().to_owned());
}

/// Keeps accounts with a new site's key from now on.
///
/// # Panics
///
/// Where nothing keeps accounts yet, or the key store refuses the key, as
/// `KeepingAccounts::keep_with` says.
#[given(expr = "the account key store is made again with a different site's key")]
fn made_again_with_another_key(world: &mut KeepingAccounts) {
    world.keep_with(&a_key());
}

/// Changes the site's key to a new one, noting every event kept beforehand.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, the key store refuses to change
/// the key, or it refuses the new one.
#[when(expr = "the site's key is changed to a new one")]
async fn the_site_key_is_changed(world: &mut KeepingAccounts) {
    // What every event was before, to say afterwards that none was rewritten.
    let ids = world.kept.clone();
    world.noted.clear();
    for id in &ids {
        let events = world.events_of(id).await;
        world.noted.extend(events);
    }
    let new_key = a_key();
    let keys = Arc::clone(&world.keeping().keys);
    world
        .request(|| async { keys.change_site_key(&new_key).await })
        .await
        .expect("changed");
    world.keep_with(&new_key);
}

/// Checks every event of the accounts kept is kept exactly as it was noted.
///
/// # Panics
///
/// Where nothing keeps accounts yet, the database cannot be read, or an event is kept differently.
#[then(expr = "every event is kept exactly as it was before")]
async fn every_event_as_before(world: &mut KeepingAccounts) {
    let ids = world.kept.clone();
    let mut now = Vec::new();
    for id in &ids {
        now.extend(world.events_of(id).await);
    }
    assert_eq!(now, world.noted);
}
