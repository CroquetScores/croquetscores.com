//! Where what players represent is found as it is typed, for the player dialog
//! (`representing_matching.feature`).

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// What players represent, found by the start of a word of it.
#[async_trait]
pub trait PlayersRepresenting: Send + Sync + 'static {
    /// What players who are not archived represent in which `typed` begins a word, whatever its
    /// case, in alphabetical order, no more than `most` of them. A space or a hyphen begins a
    /// word, and no character in `typed` stands for another. What differs only in case is found
    /// once, as the player kept first spells it.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn beginning(&self, typed: &str, most: usize) -> Result<Vec<String>, Failure>;
}
