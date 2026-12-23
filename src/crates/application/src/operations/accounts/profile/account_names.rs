//! What accounts are called, as a page that names who wrote something asks it. The application
//! names what it asks; the infrastructure keeps the answer (`read_models/account_names.feature`).

use std::collections::HashMap;

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// Where what each account is called is found.
#[async_trait]
pub trait AccountNames: Send + Sync + 'static {
    /// What each of `accounts` is called, by the account's id. An account with no name to be read
    /// is left out: one not yet confirmed has none, and one forgotten has had its name taken away.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn of(&self, accounts: &[String]) -> Result<HashMap<String, String>, Failure>;
}
