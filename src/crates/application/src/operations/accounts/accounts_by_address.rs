//! What the operations on accounts ask of the accounts found by their email address.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;

use crate::mediator::failure::Failure;

/// Reserves an email address for an account.
#[async_trait]
pub trait ReservesAddress: Send + Sync + 'static {
    /// Reserves `address` for `account` unless another account holds it, and says which account
    /// does: `account`, where it was free. One step, so that two reservations of one address at once
    /// give it to one of them.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn reserve(
        &self,
        address: &EmailAddress,
        account: &AccountId,
    ) -> Result<AccountId, Failure>;
}

/// Finds the account an email address belongs to.
#[async_trait]
pub trait FindsAccountByAddress: Send + Sync + 'static {
    /// The account `address` belongs to, where it has one: an account forgotten has none.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure>;
}

/// Finds the account an email address belongs to, where it can be given something: a role, or a part
/// in a tournament.
#[async_trait]
pub trait FindsConfirmedAccountByAddress: Send + Sync + 'static {
    /// The account `address` belongs to, where it is confirmed and not forgotten. Nothing where
    /// there is no such account, whatever the reason: none found, one not yet confirmed, or one
    /// forgotten, so that whoever asks learns no more about somebody else's address than that it
    /// cannot be given what they asked.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn find_confirmed(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure>;
}

/// Holds an account for the rest of the request.
#[async_trait]
pub trait HoldsAccount: Send + Sync + 'static {
    /// Holds `account` until the request is kept, so that whatever else is done to it at once
    /// waits its turn.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn hold(&self, account: &AccountId) -> Result<(), Failure>;
}
