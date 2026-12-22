//! What the site needs to know, on every page, of the account the reader is signed in to
//! (`signed_in_account.feature`). It is asked of a read model and not of the account, since an
//! account's events include every time its owner signed in, and nothing personal is read for it. What
//! the account is called and where it is reached is its profile's to say (`account_profile.rs`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::refused::Refused;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;
use crate::mediator::query_handler::QueryHandler;

/// What every page needs to know of `account`.
#[derive(Debug)]
pub struct SignedInAccount {
    /// The account the reader is signed in to, as its id is written.
    pub account: String,
}

/// Whether an account has a password (one made by signing in with Google has none, and nothing that
/// asks for the password it has now is offered to it), and whether it holds the Administrator role,
/// without which the administrator's pages are not found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountSignedInTo {
    /// Whether it has a password.
    pub has_password: bool,
    /// Whether it holds the Administrator role.
    pub is_administrator: bool,
}

impl Query for SignedInAccount {
    type Answer = Option<AccountSignedInTo>;
}

/// Where the accounts somebody has shown are theirs are found (`read_models/confirmed_accounts.feature`).
#[async_trait]
pub trait ConfirmedAccounts: Send + Sync + 'static {
    /// What is known of `account`, or nothing where it is not confirmed or is forgotten.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn of(&self, account: &AccountId) -> Result<Option<AccountSignedInTo>, Failure>;
}

/// What answers it.
pub struct SignedInAccountHandler {
    confirmed: Arc<dyn ConfirmedAccounts>,
}

impl std::fmt::Debug for SignedInAccountHandler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignedInAccountHandler")
            .finish_non_exhaustive()
    }
}

impl SignedInAccountHandler {
    /// Asking `confirmed` for the account.
    #[must_use]
    pub fn new(confirmed: Arc<dyn ConfirmedAccounts>) -> Self {
        Self { confirmed }
    }
}

/// An account that is forgotten, or was never confirmed, cannot be signed in to, so each is answered
/// with nothing, as an account the site has never heard of is.
#[async_trait]
impl QueryHandler for SignedInAccountHandler {
    type Query = SignedInAccount;

    async fn handle(&self, query: &SignedInAccount) -> Result<Option<AccountSignedInTo>, Failure> {
        let id = AccountId::from_str(&query.account).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The account asked about is not an account's id.",
            )
        })?;
        self.confirmed.of(&id).await
    }
}
