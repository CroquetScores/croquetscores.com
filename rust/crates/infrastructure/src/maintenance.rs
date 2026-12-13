//! What the scripts an administrator runs share.

/// How a script ends, which is what whatever started it is told: a scheduler shows it, whatever
/// else the script said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// It did what it was run for.
    Success,
    /// It did not.
    Failure,
}
