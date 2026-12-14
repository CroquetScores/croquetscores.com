//! The site's API, which answers JSON: `/api/site`, for the website's own pages, as
//! `src/web/api/site` is for the TypeScript site, and `/api/v1`, the public API for apps, as
//! `src/web/api/v1` is, whose routes come with the features that ask them. `/api/v0`, where the
//! public API was, sends an app on to where it is now.

pub mod moved_from_v0;
pub mod site;
pub mod v1;
