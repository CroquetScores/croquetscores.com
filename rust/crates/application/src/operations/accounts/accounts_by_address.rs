//! What the operations on accounts ask of the accounts found by their email address.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;

use crate::failure::Failure;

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
