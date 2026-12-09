//! What is done to one of a tournament's players, one of its teams, or one of a team's players, by
//! asking with no more said than which: moved a place up or down, set aside or brought back, each
//! at the address whose last segment names it, as the TypeScript routes are made by going through
//! the four.

/// What is done, by the last segment of its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Moved a place up.
    Up,
    /// Moved a place down.
    Down,
    /// Set aside.
    Archive,
    /// Brought back.
    Restore,
}

impl Action {
    /// Every action, each with the last segment of its address.
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Up, "up"),
        (Self::Down, "down"),
        (Self::Archive, "archive"),
        (Self::Restore, "restore"),
    ];
}
