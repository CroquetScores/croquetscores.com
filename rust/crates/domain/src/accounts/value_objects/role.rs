//! Something an account can be given to let it do what others cannot.
//!
//! Every role an account can hold, as it is kept in an event. Once kept, a role is
//! spelled this way for good, since a stream written years ago has to be read back as
//! it was written. The one exception is "world-ranking-officer", split into a role for
//! each sport before any site held it, and so not kept readable.

/// Something an account can be given to let it do what others cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// May do anything.
    Administrator,
    /// Looks after Association Croquet's world rankings.
    AcWorldRankingOfficer,
    /// Looks after Golf Croquet's world rankings.
    GcWorldRankingOfficer,
}

impl Role {
    /// Every role there is.
    pub const ALL: [Self; 3] = [
        Self::Administrator,
        Self::AcWorldRankingOfficer,
        Self::GcWorldRankingOfficer,
    ];

    /// The role as it is kept in an event.
    #[must_use]
    pub fn written(self) -> &'static str {
        match self {
            Self::Administrator => "administrator",
            Self::AcWorldRankingOfficer => "ac-world-ranking-officer",
            Self::GcWorldRankingOfficer => "gc-world-ranking-officer",
        }
    }

    /// The role `written` as one is kept, or nothing where it is not one: only as it is
    /// kept, in the same case and the same words.
    #[must_use]
    pub fn read(written: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.written() == written)
    }

    /// The code of the sport whose rankings a world ranking officer's role looks after.
    /// The roles are split by sport because the people who look after Association
    /// Croquet's rankings are not those who look after Golf Croquet's, and neither has
    /// any business with the other's tournaments.
    #[must_use]
    pub fn sport_of_world_ranking_officer(self) -> Option<&'static str> {
        match self {
            Self::Administrator => None,
            Self::AcWorldRankingOfficer => Some("ac"),
            Self::GcWorldRankingOfficer => Some("gc"),
        }
    }
}
