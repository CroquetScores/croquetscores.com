//! The steps of the commentary's five features, start, change the title, add, edit and delete a
//! comment, carried out against `src/crates/domain/src/tournaments/commentary.rs`. Not a harness
//! of cargo's: cucumber reads the features and calls these, and there are no tests besides (`AI.md`
//! section 1).

// The steps, a module for each part.
#[path = "support/commentary/the_stream.rs"]
mod the_stream;
#[path = "support/commentary/what_is_given.rs"]
mod what_is_given;
#[path = "support/commentary/what_it_is_asked.rs"]
mod what_it_is_asked;
#[path = "support/commentary/what_it_recorded.rs"]
mod what_it_recorded;
#[path = "support/commentary/what_was_kept.rs"]
mod what_was_kept;

pub use what_it_recorded::carried_out;

use crate::support::aggregate_steps;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{
    Comment, CommentId, CommentariesTaken, Commentary, CommentaryId, CommentaryState,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_domain::tournaments::value_objects::comment_text::CommentText;
use croquetscores_domain::tournaments::value_objects::commentary_title::CommentaryTitle;
use croquetscores_domain::validation::Code;
use cucumber::World;

use aggregate_steps::{Rebuildable, Scenario};

impl Rebuildable for CommentaryState {
    const CALLED: &'static str = "commentary";

    /// The commentary `stream` makes, or the code of what refused it.
    ///
    /// # Errors
    ///
    /// The code of what refused it, where the stream does not make a commentary.
    ///
    /// # Panics
    ///
    /// Where the domain panics on rebuilding it, which `Commentary::from_stream` says never happens
    /// in practice.
    fn from_stream(id: CommentaryId, stream: &[Event]) -> Result<Commentary, String> {
        Commentary::from_stream(id, stream).map_err(|refusal| refusal.code().to_owned())
    }
}

/// What a scenario says of a commentary and its stream, and the commentary it makes.
#[derive(Debug, Default, World)]
struct Commentaries {
    /// Who asks and when, the id the commentary is started as, its stream, the commentary, and
    /// what refused it.
    scenario: Scenario<CommentaryState>,
    // The tournament the scenario says the commentary is started on, or one made where it says
    // none: the same one every time it is asked.
    tournament: Option<TournamentId>,
    /// The id the scenario says the next comment added is added as, taken by it, so that an id said
    /// once is not said again by whatever comes after.
    comment_id: Option<CommentId>,
    /// What the scenario says the tournament's other commentaries have taken.
    taken: CommentariesTaken,
}

impl Commentaries {
    fn tournament(&mut self) -> TournamentId {
        self.tournament
            .get_or_insert_with(TournamentId::mint)
            .clone()
    }

    /// The commentary the scenario started or rebuilt.
    ///
    /// # Panics
    ///
    /// Where there is no commentary: none was started or rebuilt, or making it was refused.
    fn commentary(&self) -> &Commentary {
        self.scenario.made()
    }

    // Made inside what is asked, so that a title that could not be a commentary's is
    // refused as starting it would be.
    /// The commentary called `title` started by `by`, or the code of what refused it.
    ///
    /// # Panics
    ///
    /// Where the scenario named no moment; or where the domain panics on making the title or
    /// starting the commentary, which `CommentaryTitle::new` and `Commentary::start` say never
    /// happens in practice.
    fn started(&mut self, title: &str, by: &AccountId) -> Result<Commentary, String> {
        let title = title_from(title)?;
        let (id, tournament) = (self.scenario.id(), self.tournament());
        Commentary::start(id, &tournament, &title, &self.taken, by, self.scenario.at())
            .map_err(|refusal| refusal.code().to_owned())
    }

    /// The comment the commentary has that says `text`, by what it says, which is how a scenario
    /// names it, where it has one.
    ///
    /// # Panics
    ///
    /// Where there is no commentary.
    fn comment_found_saying(&self, text: &str) -> Option<&Comment> {
        self.commentary()
            .comments()
            .iter()
            .find(|comment| comment.text.as_str() == text)
    }

    /// The comment the commentary has that says `text`.
    ///
    /// # Panics
    ///
    /// Where there is no commentary, or it has no comment that says `text`.
    fn comment_saying(&self, text: &str) -> &Comment {
        self.comment_found_saying(text)
            .unwrap_or_else(|| panic!("no comment says {text:?}"))
    }
}

/// The commentary title `title` makes, or the code of the rule it breaks.
///
/// # Panics
///
/// Where the domain panics on making it, which `CommentaryTitle::new` says never happens in
/// practice.
fn title_from(title: &str) -> Result<CommentaryTitle, String> {
    CommentaryTitle::new(title).map_err(|refusal| refusal.code().as_str().to_owned())
}

fn text_from(text: &str) -> Result<CommentText, String> {
    CommentText::new(text).map_err(|refusal| refusal.code().as_str().to_owned())
}

// The stream ----------------------------------------------------------------

aggregate_steps::asking_steps!(Commentaries);

// What it is asked ------------------------------------------------------------

// What it recorded, and what it is ---------------------------------------------
