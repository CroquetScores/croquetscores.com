//! An account, in `accounts/account.rs`: what is done to what it may do: its roles and its keys for
//! apps, and an account forgotten.

use super::super::value_objects::api_key_label::ApiKeyLabel;
use super::super::value_objects::api_key_limits::ApiKeyLimits;
use super::super::value_objects::api_key_scope::ApiKeyScope;
use super::super::value_objects::role::Role;
use crate::accounts::account::AccountId;
use crate::accounts::account::ApiKeyId;
use crate::events::{
    AccountForgotten, ApiKeyCreated, ApiKeyLimitsChanged, ApiKeyRevoked, Event, RoleAdded,
    RoleRemoved,
};
use crate::read_only_date::ReadOnlyDate;

use super::{Account, AccountError, number_of};

impl Account {
    /// That `by` gave the account `role`. Only an account somebody has shown is theirs is given
    /// one, since a role given to any other would be given to whoever turns out to own the
    /// address. Whether `by` may give it is not the account's to know. A role already held is not
    /// given again, so a request sent twice records one event.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn add_role(
        &mut self,
        role: Role,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        if self.state().roles.contains(&role) {
            return Ok(());
        }
        self.record(Event::RoleAdded(RoleAdded {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            role: role.written().to_owned(),
        }));
        Ok(())
    }

    /// That `by` took `role` away from the account. One it does not hold is not taken away, and
    /// not refused either: there is nothing to lose, and a request sent twice records one event.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn remove_role(
        &mut self,
        role: Role,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if !self.state().roles.contains(&role) {
            return Ok(());
        }
        self.record(Event::RoleRemoved(RoleRemoved {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            role: role.written().to_owned(),
        }));
        Ok(())
    }

    /// That the account made the key `id`, whose hash is `key_hash`, which the account's maker
    /// alone has seen. Only an account somebody has shown is theirs makes one, since a key is a
    /// way in and one made for any other would be a way in for whoever turns out to own the
    /// address.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NotConfirmed` until it is
    /// confirmed.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    #[expect(
        clippy::too_many_arguments,
        reason = "each is a thing the change is told"
    )]
    pub fn create_api_key(
        &mut self,
        id: &ApiKeyId,
        key_hash: &str,
        label: &ApiKeyLabel,
        scope: ApiKeyScope,
        tournament: Option<&str>,
        limits: &ApiKeyLimits,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_unless_in_use()?;
        self.record(Event::ApiKeyCreated(ApiKeyCreated {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
            key_hash: key_hash.to_owned(),
            label: label.to_string(),
            scope: scope.code().to_owned(),
            tournament: tournament.map(str::to_owned),
            per_minute: number_of(limits.per_minute()),
            per_day: number_of(limits.per_day()),
        }));
        Ok(())
    }

    /// That the account revoked its key `id`. One already revoked records nothing, so a request
    /// sent twice records one event. A key the account never made is refused as not found, the
    /// same whoever made it.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NoSuchApiKey` where it made no such
    /// key.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn revoke_api_key(&mut self, id: &ApiKeyId, at: ReadOnlyDate) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        let key = self.key(id)?;
        if key.revoked {
            return Ok(());
        }
        self.record(Event::ApiKeyRevoked(ApiKeyRevoked {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
        }));
        Ok(())
    }

    /// That `by`, an administrator, changed what its key `id` may do to `limits`. The limits it
    /// has already record nothing. Whether `by` may is not the account's to know.
    ///
    /// # Errors
    ///
    /// `Account.Forgotten` once it is forgotten, and `Account.NoSuchApiKey` where it made no such
    /// key.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn change_api_key_limits(
        &mut self,
        id: &ApiKeyId,
        limits: &ApiKeyLimits,
        by: &AccountId,
        at: ReadOnlyDate,
    ) -> Result<(), AccountError> {
        self.refuse_once_forgotten()?;
        if self.key(id)?.limits == *limits {
            return Ok(());
        }
        self.record(Event::ApiKeyLimitsChanged(ApiKeyLimitsChanged {
            created_by: by.to_string(),
            occurred_at: at.to_iso_string(),
            key_id: id.to_string(),
            per_minute: number_of(limits.per_minute()),
            per_day: number_of(limits.per_day()),
        }));
        Ok(())
    }

    /// That the account is forgotten, for good. Only the first forgetting is recorded, so that
    /// whatever acts on it acts once.
    ///
    /// # Panics
    ///
    /// Never in practice: what is recorded is what an account can apply.
    pub fn forget(&mut self, at: ReadOnlyDate) {
        if self.forgotten() {
            return;
        }
        self.record(Event::AccountForgotten(AccountForgotten {
            created_by: self.own_id(),
            occurred_at: at.to_iso_string(),
        }));
    }
}
