//! An account, in `accounts/account.rs`: an account made, brought over, or read from its stream.

use super::super::value_objects::email_address::EmailAddress;
use super::super::value_objects::person_name::PersonName;
use crate::accounts::account::AccountId;
use crate::events::{AccountBroughtOver, AccountRegistered, Event};
use crate::read_only_date::ReadOnlyDate;

use super::{Account, AccountError, AccountState};

impl Account {
    /// A new account at `email_address`, and nothing else: no name and no password, because
    /// whoever registers has not yet shown the address is theirs. `email_address_hash` is made
    /// by whatever registers it, since the key it is made with is the site's and not the
    /// domain's.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[must_use]
    pub fn register(
        id: AccountId,
        email_address: &EmailAddress,
        email_address_hash: &str,
        at: ReadOnlyDate,
    ) -> Self {
        let mut account = Self::new(id, AccountState::default());
        let by = account.id().to_string();
        account.record(Event::AccountRegistered(AccountRegistered {
            created_by: by,
            occurred_at: at.to_iso_string(),
            email_address: email_address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
        }));
        account
    }

    /// An account brought over by the import, begun as it was before: called `name`, confirmed,
    /// and with `password_hash` as it was imported, so that its owner gets in with the password
    /// they already have.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[must_use]
    pub fn bring_over(
        id: AccountId,
        name: &PersonName,
        email_address: &EmailAddress,
        email_address_hash: &str,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Self {
        let mut account = Self::new(id, AccountState::default());
        let by = account.id().to_string();
        account.record(Event::AccountBroughtOver(AccountBroughtOver {
            created_by: by,
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
            email_address: email_address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
            password_hash: password_hash.to_owned(),
        }));
        account
    }

    /// The account `id` names, as `events`, its stream, leave it.
    ///
    /// # Errors
    ///
    /// `Account.Unreadable` where an event says something an account cannot be made from, and
    /// `Account.NotRegistered` where the stream did not begin by registering the account or
    /// bringing it over. A stream like either is refused whole, and not made into half of an
    /// account.
    pub fn from_stream(id: AccountId, events: &[Event]) -> Result<Self, AccountError> {
        let account = Self::rebuilt_from(id, AccountState::default(), events)?;
        if account.state().email_address.is_none() {
            return Err(AccountError::NotRegistered);
        }
        Ok(account)
    }
}
