//! The site's API, which answers JSON: `/api/site`, for the website's own pages, as
//! `src/web/api/site` is for the TypeScript site, and `/api/v1`, the public API for apps, as
//! `src/web/api/v1` is, whose routes come with the features that ask them. `/api/v0`, where the
//! public API was, sends an app on to where it is now.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

pub mod moved_from_v0;
pub mod site;
pub mod v1;
