//! An account, in `accounts/account.rs`: what is done to who it is: confirmed, renamed, moved to
//! another address, signed in to, its password set, and its Google account linked.

use super::super::value_objects::email_address::EmailAddress;
use super::super::value_objects::person_name::PersonName;
use crate::events::{
    ApiKeyRevoked, EmailAddressChangeAsked, EmailAddressChanged, EmailAddressConfirmed, Event,
    GoogleAccountLinked, NameChanged, PasswordHashedAgain, PasswordSet, SignedIn,
};
use crate::read_only_date::ReadOnlyDate;

use super::{Account, AccountError};

impl Account {
    /// That the address is somebody's, who is called `name` and signs in with a password hashing
    /// to `password_hash`, or with none, having shown it by signing in with Google. Only the
    /// first confirming counts: a link followed twice records one event, and a link left in an
    /// inbox cannot rename an account or change its password once it is somebody's.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn confirm(
        &mut self,
        name: &PersonName,
        password_hash: Option<&str>,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if self.confirmed() {
            return Ok(());
        }
        self.record(Event::EmailAddressConfirmed(EmailAddressConfirmed {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
            password_hash: password_hash.map(str::to_owned),
        }));
        Ok(())
    }

    /// That the account is now called `name`. The name it has already records nothing, because
    /// nothing happened. An account not yet confirmed has no name to change: it is given its first
    /// by confirming.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn change_name(&mut self, name: &PersonName, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if self.name() == Some(name) {
            return Ok(());
        }
        self.record(Event::NameChanged(NameChanged {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            name: name.to_string(),
        }));
        Ok(())
    }

    /// That moving the account to `address` was asked for, as `reference`, which the link sent
    /// there carries. It moves nothing. An account not yet confirmed has an address nobody has
    /// shown is theirs, and is not moved from it before they have.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn ask_to_change_email_address(
        &mut self,
        address: &EmailAddress,
        reference: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::EmailAddressChangeAsked(EmailAddressChangeAsked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            email_address: address.to_string(),
            reference: reference.to_owned(),
        }));
        Ok(())
    }

    /// That the account is now at `address`, whose keyed hash is `email_address_hash`. Every move
    /// asked for before it is spent by it. The address it has already, however it is written,
    /// records nothing, and spends nothing either: a link asked for before is as good after.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: an account is registered or brought over or rebuilt from a stream that
    /// did, and what is recorded is what an account can apply.
    pub fn change_email_address(
        &mut self,
        address: &EmailAddress,
        email_address_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if address == self.email_address() {
            return Ok(());
        }
        self.record(Event::EmailAddressChanged(EmailAddressChanged {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            email_address: address.to_string(),
            email_address_hash: email_address_hash.to_owned(),
        }));
        Ok(())
    }

    /// That somebody signed in to the account. Whether their password was right is decided before
    /// the account is asked; what the account decides is whether it is one that can be signed in
    /// to at all.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn sign_in(&mut self, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::SignedIn(SignedIn {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
        }));
        Ok(())
    }

    /// That somebody chose a new password, hashing to `password_hash`. An account not yet
    /// confirmed is refused: it has no password to replace, and giving it one would hand an
    /// account to somebody who never showed they read mail at its address.
    ///
    /// A password chosen in place of one the account had revokes every key the account has, each
    /// recorded after the password: the owner is making sure only the new password signs in, and
    /// a key made before stood behind the old one. A first password, on an account confirmed with
    /// none, replaces nothing and leaves the keys as they are.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn set_new_password(
        &mut self,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        // Asked before the password is recorded, which gives every account one.
        let replacing = self.password_hash().is_some();
        self.record(Event::PasswordSet(PasswordSet {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            password_hash: password_hash.to_owned(),
        }));
        if replacing {
            let unrevoked: Vec<String> = self
                .api_keys()
                .iter()
                .filter(|key| !key.revoked)
                .map(|key| key.id.clone())
                .collect();
            for key_id in unrevoked {
                self.record(Event::ApiKeyRevoked(ApiKeyRevoked {
                    created_by: self.own_id(),
                    occurred_at: at.to_iso_string(),
                    key_id,
                }));
            }
        }
        Ok(())
    }

    /// That the same password is now hashed a better way, as `password_hash`. Refused once the
    /// account is forgotten, since a new hash would be something new kept of the person after
    /// forgetting was to keep nothing more.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn hash_password_again(
        &mut self,
        password_hash: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        self.record(Event::PasswordHashedAgain(PasswordHashedAgain {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            password_hash: password_hash.to_owned(),
        }));
        Ok(())
    }

    /// That the Google account Google knows as `subject` signs in to this one. Whether it should
    /// is decided before the account is asked. An account is linked to one Google account: the
    /// same one again records nothing, so a request sent twice records one event, and another is
    /// refused, so that whoever holds the account's email address for a while cannot add a way in
    /// of their own. Only an account somebody has shown is theirs is linked.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, `Account.NotConfirmed` until it is confirmed,
    /// and `Account.GoogleAccountAlreadyLinked` where another Google account is linked.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn link_google_account(
        &mut self,
        subject: &str,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        match self.state().google_subject.as_deref() {
            Some(linked) if linked == subject => return Ok(()),
            Some(_) => return Err(AccountError::GoogleAccountAlreadyLinked),
            None => {}
        }
        self.record(Event::GoogleAccountLinked(GoogleAccountLinked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            subject: subject.to_owned(),
        }));
        Ok(())
    }
}
