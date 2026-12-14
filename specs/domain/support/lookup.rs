//! What a step that looks one thing up was answered, held until a later step checks it. Included
//! by the worlds whose steps look things up.

/// What a step that looks one thing up was answered: nothing yet, nothing found, or what was
/// found. A later step checks it, and tells the three apart.
#[derive(Debug, Default, Clone, PartialEq)]
pub enum Lookup<T> {
    /// Nothing has been looked for yet, or the looking was refused before anything could be
    /// found.
    #[default]
    NotLookedFor,
    /// It was looked for, and nothing was found.
    NothingFound,
    /// It was looked for, and this was found.
    Found(T),
}

impl<T> From<Option<T>> for Lookup<T> {
    /// What was found, where something was, or that nothing was.
    fn from(found: Option<T>) -> Self {
        found.map_or(Self::NothingFound, Self::Found)
    }
}

impl<T> Lookup<T> {
    /// What was found, where something was looked for and found.
    pub const fn as_found(&self) -> Option<&T> {
        match self {
            Self::Found(found) => Some(found),
            Self::NotLookedFor | Self::NothingFound => None,
        }
    }

    /// What was found, if anything, once it has been looked for.
    ///
    /// # Panics
    ///
    /// Where nothing has been looked for, saying `not_looked_for`.
    #[track_caller]
    pub fn expect_looked_for(&self, not_looked_for: &str) -> Option<&T> {
        match self {
            Self::NotLookedFor => panic!("{not_looked_for}"),
            Self::NothingFound => None,
            Self::Found(found) => Some(found),
        }
    }

    /// What was found.
    ///
    /// # Panics
    ///
    /// Where nothing has been looked for, saying `not_looked_for`, or nothing was found, saying
    /// `nothing_found`.
    #[track_caller]
    pub fn expect_found(&self, not_looked_for: &str, nothing_found: &str) -> &T {
        match self {
            Self::NotLookedFor => panic!("{not_looked_for}"),
            Self::NothingFound => panic!("{nothing_found}"),
            Self::Found(found) => found,
        }
    }
}
