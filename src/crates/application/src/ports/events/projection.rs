//! What keeps one read model: given events as they are appended, it writes what they mean for its
//! table.
//!
//! It is told the stream, and the number of the first event within it, counting from 1, as well as
//! the events, so that it can tell a stream it has seen from one it has not, and so that projecting
//! the same events a second time, as rebuilding a read model from the beginning does, changes
//! nothing. Every projection is required to be safe to run twice.
//!
//! It runs inside the append, in the same transaction, and whatever it writes it writes on the
//! connection of the request being served. A projection that fails fails the append, and everything
//! is taken back with it.

use async_trait::async_trait;

use crate::mediator::failure::Failure;

/// The projection of one read model.
#[async_trait]
pub trait Projection<E: Send + Sync + 'static>: Send + Sync + 'static {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Errors
    ///
    /// Its own failure, which fails the append.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn project(&self, stream: &str, first_event: u64, events: &[E]) -> Result<(), Failure>;
}
