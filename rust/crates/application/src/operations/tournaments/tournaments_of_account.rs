//! The part each account has in each tournament, as a read model keeps it, so that nothing asked on
//! every request replays a tournament's events to find out (#699). The application names what it
//! asks; the infrastructure keeps the answer.

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountId;

use crate::failure::Failure;

/// The part an account has in one tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartInTournament {
    /// It manages the tournament.
    Manager,
    /// It scores the tournament.
    Scorer,
    /// It has no part in the tournament. An administrator with none is neither: what is asked is
    /// the part the account plays in the tournament, and not what it may do at the site.
    Neither,
}

impl PartInTournament {
    /// The part as the API writes it, and as the TypeScript site names it.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Manager => "manager",
            Self::Scorer => "scorer",
            Self::Neither => "neither",
        }
    }
}

/// The part an account has in one tournament, and whether the tournament is archived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartInTournamentOfAccount {
    /// The part it has, which says whether a key of the account may write at all.
    pub part: PartInTournament,
    /// Whether the tournament is archived, found with the part so that asking what a key may do
    /// is one question of the read model and not two.
    pub archived: bool,
}

/// The tournaments each account manages or scores.
#[async_trait]
pub trait TournamentsByAccount: Send + Sync + 'static {
    /// The part `account` has in the tournament `tournament`, as its id is written, and whether it
    /// is archived; nothing where there is no such tournament, which is what an id that is no
    /// tournament's is too.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn part_in(
        &self,
        tournament: &str,
        account: &AccountId,
    ) -> Result<Option<PartInTournamentOfAccount>, Failure>;
}
