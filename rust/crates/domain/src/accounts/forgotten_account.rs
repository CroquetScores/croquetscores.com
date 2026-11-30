//! What a forgotten account is called, reached at and linked to, from its id alone, so that it
//! reads back the same every time. Said once, for the sealing that rewrites an account's events
//! when it is forgotten and for the importer that brings a forgotten account over, so that the
//! two cannot drift apart.

use super::account_id::AccountId;

/// The name a forgotten account is called.
#[must_use]
pub fn forgotten_name_of(account: &AccountId) -> String {
    format!("Forgotten Account {}", account.uuid())
}

/// The email address a forgotten account is reached at, which is at example.com so that it belongs
/// to nobody and nothing sent to it reaches anyone.
#[must_use]
pub fn forgotten_email_address_of(account: &AccountId) -> String {
    format!(
        "forgotten-account-{}@example.com",
        account.uuid().replace('-', "")
    )
}

/// The Google account a forgotten account is linked to, which none is known by.
#[must_use]
pub fn forgotten_google_subject_of(account: &AccountId) -> String {
    format!("google-account-forgotten-{}", account.uuid())
}

/// What a forgotten account's key is labelled, which its maker typed.
#[must_use]
pub fn forgotten_api_key_label_of(account: &AccountId) -> String {
    format!("Forgotten key {}", account.uuid())
}
