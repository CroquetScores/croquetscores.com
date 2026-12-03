//! What the operations on a tournament's commentaries ask of the read model of them. Named for
//! what is asked, so that the operations name nothing of how it is kept.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::failure::Failure;

/// A commentary of a tournament as a list of them shows it.
#[derive(Debug, Clone)]
pub struct CommentaryListed {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Where it is found among the tournament's commentaries.
    pub slug: String,
    /// The account that writes it, as its id is written.
    pub writer: String,
    /// When it was started, or a comment was last added to it or edited in it.
    pub changed_at: ReadOnlyDate,
}

/// A tournament's commentaries, kept in step with every append.
#[async_trait]
pub trait TournamentCommentaries: Send + Sync + 'static {
    /// The titles and slugs the tournament's commentaries have taken, those of a forgotten
    /// writer's among them, so that a link kept to one never leads to somebody else's words.
    ///
    /// Held by a lock of the tournament's own for the rest of the request asking, taken before
    /// anything is read: of two asking at once, the second waits for the first's work to be kept
    /// and then reads what it took, so that it is refused as the commentary refuses a title taken
    /// and not by a table as a fault. A lock of the request rather than of rows, since what it
    /// guards is a title nobody has yet, which no row holds.
    ///
    /// Those of the commentary `except` are left out, where there is one, so that a commentary
    /// changing its title is not told that its own is taken.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn taken(
        &self,
        tournament: &TournamentId,
        except: Option<&CommentaryId>,
    ) -> Result<CommentariesTaken, Failure>;

    /// The tournament's commentaries, the most recently started first.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn listed(&self, tournament: &TournamentId) -> Result<Vec<CommentaryListed>, Failure>;
}
