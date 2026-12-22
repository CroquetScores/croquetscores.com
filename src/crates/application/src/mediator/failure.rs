//! What a request that is not answered comes back with: a refusal by the mediator or a validator,
//! or the handler's own failure, handed back unchanged.

use croquetscores_domain::accounts::account::AccountError;
use croquetscores_domain::id::IdError;
use croquetscores_domain::read_only_date::ReadOnlyDateError;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::text::SlugError;
use croquetscores_domain::tournaments::commentary::CommentaryError;
use croquetscores_domain::tournaments::competition::CompetitionError;
use croquetscores_domain::tournaments::manager_note::ManagerNoteError;
use croquetscores_domain::tournaments::team::TeamError;
use croquetscores_domain::tournaments::team_player::TeamPlayerError;
use croquetscores_domain::tournaments::tournament::TournamentError;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerError;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDrawError;
use croquetscores_domain::tournaments::value_objects::tournament_filter::TournamentFilterError;
use croquetscores_domain::tournaments::value_objects::website::WebsiteError;
use croquetscores_domain::validation::{Code, ValidationError};

/// The failure of a request. Boxed, since the requests of the application fail in more ways than
/// one, and whoever sent a request is handed the failure that was actually made. It can be sent
/// between threads, since the web layer will hold requests across waits that may move them.
pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// Something that will not be done and says why by a code alone: the domain's refusals, and a code
/// written where it is decided.
///
/// A coded thing is made into a `Refused` before it is handed back as a failure, rather than boxed
/// as it is, because `Refused` is the one type whoever reads a failure asks for its code. A code
/// boxed as text would be found only by reading the text back and guessing that it was a code.
pub trait Coded {
    /// The code, such as `Tournament.Archived`.
    fn code(&self) -> &'static str;
}

/// The refusal `coded` names, with its code for a message too, since it says nothing more.
///
/// Taken by value, so that it can be handed to `map_err` as it is.
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that it can be handed to `map_err` as it is"
)]
pub fn as_refusal(coded: impl Coded) -> Refused {
    let code = coded.code();
    Refused::new(code, code)
}

impl Coded for &'static str {
    fn code(&self) -> &'static str {
        self
    }
}

impl<C: Code> Coded for ValidationError<C> {
    fn code(&self) -> &'static str {
        ValidationError::code(self).as_str()
    }
}

// The domain's refusals each say their code by a method of their own, taken by reference by the
// larger and by value by the small, so each is named here rather than in a blanket over a trait
// they would have to share.
macro_rules! coded_by_reference {
    ($($refusal:ty),* $(,)?) => {
        $(
            impl Coded for $refusal {
                fn code(&self) -> &'static str {
                    <$refusal>::code(self)
                }
            }
        )*
    };
}

macro_rules! coded_by_value {
    ($($refusal:ty),* $(,)?) => {
        $(
            impl Coded for $refusal {
                fn code(&self) -> &'static str {
                    <$refusal>::code(*self)
                }
            }
        )*
    };
}

coded_by_reference!(
    AccountError,
    CommentaryError,
    CompetitionError,
    KnockoutDrawError,
    ManagerNoteError,
    TeamError,
    TeamPlayerError,
    TournamentError,
    TournamentFilterError,
    TournamentPlayerError,
);

coded_by_value!(IdError, ReadOnlyDateError, SlugError, WebsiteError);
