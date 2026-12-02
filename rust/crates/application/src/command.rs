//! What every command says about itself: when it was asked for, and who asked if anybody did.
//!
//! Both are decided once, at the edge, and handed down with the command. Nothing below the web
//! layer reads a clock or wonders who is signed in, and a command cannot say when it was asked for
//! unless it was given a moment. The stamp holds the two where nothing outside can reach them, so
//! a behaviour that moved either between a command being checked and its events being stamped
//! would leave one request recorded as two.

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

/// Something the application is asked to change.
pub trait Command: Send + Sync + 'static {
    /// What handling the command answers.
    type Answer: Send + 'static;

    /// What the command says about itself.
    fn stamp(&self) -> &Stamp;

    /// Whether the command runs its own transactions, and is to be given none around the whole of
    /// it: one that has to let go of its connection part way, to ask another site something, say.
    /// Nearly none does.
    fn runs_its_own_transactions(&self) -> bool {
        false
    }
}

/// When a command was asked for, and who asked for it if anybody signed in did.
#[derive(Debug, PartialEq, Eq)]
pub struct Stamp {
    requested_at: ReadOnlyDate,
    requested_by: Option<AccountId>,
}

impl Stamp {
    /// The stamp of a command asked for at `requested_at` by `requested_by`, or by nobody signed
    /// in when there is none.
    ///
    /// # Errors
    ///
    /// `Command.RequestedAtMissing` when there is no moment to say when it was asked for: a command
    /// that cannot say that is a mistake in the code making it, and is refused where it is made.
    pub fn new(
        requested_at: Option<ReadOnlyDate>,
        requested_by: Option<AccountId>,
    ) -> Result<Self, Refused> {
        let requested_at = requested_at.ok_or_else(|| {
            Refused::new(
                "Command.RequestedAtMissing",
                "A command has to say when it was asked for.",
            )
        })?;
        Ok(Self {
            requested_at,
            requested_by,
        })
    }

    /// When it was asked for.
    #[must_use]
    pub fn requested_at(&self) -> ReadOnlyDate {
        self.requested_at
    }

    /// Who asked for it, or nothing when nobody signed in did.
    #[must_use]
    pub fn requested_by(&self) -> Option<&AccountId> {
        self.requested_by.as_ref()
    }
}
