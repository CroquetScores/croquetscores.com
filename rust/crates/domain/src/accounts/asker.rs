//! An account as it asks for something: who it is, and what it may be known to hold.
//!
//! The old site makes it the same id, known to be an administrator's or a world ranking
//! officer's, by a class that extends the id, so that a tournament lets it through as it would
//! one of its managers without knowing anything of anybody's roles. An id rather than a flag
//! beside one, because who asks is already handed to everything that asks, and a flag would be a
//! second argument to every one of them, and one left off would refuse an administrator without
//! anything saying why. What is recorded of what it does names it by its id, as any account's
//! is, and the role goes no further than the request it asks in.
//!
//! Here it is a kind of its own, since a thing cannot extend an id: one of three, each of which
//! is an account's id, which is what is recorded.
//!
//! Made by the account that holds the roles (`Account::asker`). Anything else that makes one is
//! saying that the account holds them.

use super::account_id::AccountId;

/// Who asks, as the account asking says what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asker {
    /// An account that holds no role that matters to what it asks.
    Account(AccountId),
    /// An account that holds the Administrator role, which may do all a world ranking officer
    /// may.
    Administrator(AccountId),
    /// An account that holds a World Ranking Officer role, and so looks after the rankings of
    /// some sports.
    WorldRankingOfficer {
        /// The account.
        account: AccountId,
        /// The codes of the sports whose rankings it looks after.
        sports: Vec<String>,
    },
}

impl Asker {
    /// The account that asks, which is what is recorded as the cause of what it does.
    #[must_use]
    pub fn account(&self) -> &AccountId {
        match self {
            Self::Account(account)
            | Self::Administrator(account)
            | Self::WorldRankingOfficer { account, .. } => account,
        }
    }

    /// Whether it asks as an administrator.
    #[must_use]
    pub fn is_administrator(&self) -> bool {
        matches!(self, Self::Administrator(_))
    }

    /// Whether it asks as a world ranking officer, and looks after the rankings of the sport
    /// whose code this is. An administrator may do all a world ranking officer may, but it is
    /// not one, as it is not in the old site: whatever lets an officer through lets an
    /// administrator through by asking [`Asker::is_administrator`] as well.
    #[must_use]
    pub fn looks_after(&self, sport: &str) -> bool {
        match self {
            Self::WorldRankingOfficer { sports, .. } => sports.iter().any(|each| each == sport),
            _ => false,
        }
    }

    /// Whether it asks as a world ranking officer of any sport, which an administrator, who may
    /// do all an officer may, never does, even one who holds an officer's role too: an account is
    /// asked as an administrator first (`Account::asker`), so whatever asks must test
    /// `is_administrator` before it asks this.
    #[must_use]
    pub fn is_world_ranking_officer(&self) -> bool {
        matches!(self, Self::WorldRankingOfficer { .. })
    }
}
