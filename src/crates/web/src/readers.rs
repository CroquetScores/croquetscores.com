//! What the site knows and keeps of a reader: who they are and whether they are a person, how they
//! stay signed in, their cookies, and what their device remembers of the lists and tournaments
//! they looked at.

pub(crate) mod cookies;
pub mod reader;
pub mod reader_check;
pub mod remembered_filter;
pub mod remembered_sorting;
pub mod session;
pub mod visited_tournaments;
