//! What the pages of a tournament a reader follows share, whichever section of it they show: what
//! its section bar leads to, and what a reader has yet to read of its notes and commentaries; and
//! what the operations on a tournament's commentaries ask of the read model of them. Named for what
//! is asked, so that the operations name nothing of how it is kept.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;

use crate::failure::Failure;

/// A competition as a tournament's pages lead to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompetitionOfTournament {
    /// What the competition is kept by, which never changes.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Where it is found, as "2026/ac/spring-open/competitions/block-a".
    pub address: String,
    /// A test's two teams, by their short names as they are now; nothing for any other
    /// competition.
    pub teams: Option<TeamsOfTest>,
    /// The group a test is in; nothing for a test in none, for one whose group makes no slug,
    /// which has no page to be found at, and for any other competition.
    pub group: Option<GroupOfTest>,
}

/// A test's two teams, by their short names as they are now, the first team's first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamsOfTest {
    /// The first team's short name.
    pub first: String,
    /// The second team's short name.
    pub second: String,
}

/// The group a test is in, by its name as it was typed and the slug its page is found at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupOfTest {
    /// Its name, as it was typed.
    pub name: String,
    /// Where its page is found.
    pub slug: String,
}

/// One of a tournament's notes as every page of the tournament knows it: enough to tell whether a
/// reader has read it as it is now, so that the page can mark the Notes section while one is still
/// to be read (`notes.feature` of the TypeScript site).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerNoteChanged {
    /// The note's id, as "manager-note/0d1e2f3a-…".
    pub id: String,
    /// When it was last edited, or when it was written if it never has been.
    pub changed_at: ReadOnlyDate,
}

/// One of a tournament's commentaries as every page of the tournament knows it: enough to tell
/// whether a reader has read it as it is now, so that the page can mark the Commentary section
/// while one is still to be read (`commentaries.feature` of the TypeScript site).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentaryChanged {
    /// The commentary's id, as "commentary/0d1e2f3a-…".
    pub id: String,
    /// When it was started, or when a comment was last added to it or edited in it.
    pub changed_at: ReadOnlyDate,
}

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

/// A comment as a commentary's own page reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentRead {
    /// Its id, as the commentary's stream names it.
    pub id: String,
    /// What it says, in Markdown, as it was typed or last edited to.
    pub text: String,
    /// When it was written.
    pub written_at: ReadOnlyDate,
    /// When it was last edited, or nothing where it never has been.
    pub last_edited_at: Option<ReadOnlyDate>,
}

/// A commentary as its own page reads it: what heads it, and its comments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentaryRead {
    /// Its id, as it is written.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Where it is found among the tournament's commentaries.
    pub slug: String,
    /// The account that writes it, as its id is written.
    pub writer: String,
    /// In the order they were written, those deleted left out.
    pub comments: Vec<CommentRead>,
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

    /// Each commentary of `tournament` with when it last changed, the most recently started
    /// first, its writer not forgotten: a reader is shown nothing of a forgotten writer's.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<CommentaryChanged>, Failure>;

    /// The tournament's commentaries, the most recently started first.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn listed(&self, tournament: &TournamentId) -> Result<Vec<CommentaryListed>, Failure>;

    /// The commentary of `tournament` found at `slug`, with its comments, or nothing where no
    /// commentary of it has the slug. The one thing asked of it that reads a comment, since only a
    /// commentary's own page shows them.
    ///
    /// # Errors
    ///
    /// The read model's own failure.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<CommentaryRead>, Failure>;
}
