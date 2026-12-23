//! Every anonymising kept, found among the events and not in a read model
//! (`anonymisings_done.feature`, in the application's specs).
//!
//! Nothing but an administrator reading them back asks which there are, and nothing about an
//! anonymising changes once it is kept, so a read model would be a second copy to keep true for
//! one page an administrator opens now and then. Each anonymising's stream begins with its first
//! event, so the first event of each stream named for an anonymising is one of them.
//!
//! A `like` on a prefix is served by the key of the events only under the C collation, and the
//! database's may be another, so every stream between `anonymising` and `anonymisinh` is asked for
//! as well, which the key serves under any collation that orders letters as the alphabet does, and
//! the `like` decides which of them are an anonymising's.

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::anonymising::anonymisings_done::FindsAnonymisings;
use croquetscores_domain::anonymisings::anonymising::AnonymisingId;

use crate::database::unit_of_work::UnitOfWork;

/// The anonymisings kept.
pub struct PostgresAnonymisings {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for PostgresAnonymisings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PostgresAnonymisings")
            .finish_non_exhaustive()
    }
}

impl PostgresAnonymisings {
    /// The anonymisings kept over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl FindsAnonymisings for PostgresAnonymisings {
    async fn all(&self) -> Result<Vec<AnonymisingId>, Failure> {
        let streams: Vec<String> = sqlx::query_scalar(
            "select stream_id from events
              where stream_id >= 'anonymising' and stream_id < 'anonymisinh'
                and stream_id like 'anonymising/%' and version = 1",
        )
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        // A stream named for an anonymising whose name is not an anonymising's id is none of them,
        // and is passed over rather than keeping every other from being read.
        Ok(streams
            .iter()
            .filter_map(|stream| AnonymisingId::from_str(stream).ok())
            .collect())
    }
}
