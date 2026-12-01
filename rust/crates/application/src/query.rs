//! Something the application is asked to read.

/// Something the application is asked to read, and answers.
pub trait Query: 'static {
    /// What answering the query gives back.
    type Answer: 'static;
}
