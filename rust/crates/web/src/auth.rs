//! The ways in that are not a page's own, as `src/web/auth` is for the TypeScript site: so far
//! the way to Google and back, which the register page and the sign in page each offer.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

pub mod google;
