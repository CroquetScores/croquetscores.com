//! The one thing that answers a kind of query.
//!
//! A handler names the query it answers by its associated type, so it is registered by what it
//! says and cannot be registered under a query it was not written for.

use async_trait::async_trait;

use crate::mediator::failure::Failure;
use crate::mediator::query::Query;

/// The handler of one kind of query.
#[async_trait]
pub trait QueryHandler: Send + Sync + 'static {
    /// The kind of query this answers.
    type Query: Query;

    /// Answers `query`, or fails.
    ///
    /// # Errors
    ///
    /// The handler's own failure, which the asker is handed unchanged.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn handle(&self, query: &Self::Query) -> Result<<Self::Query as Query>::Answer, Failure>;
}
