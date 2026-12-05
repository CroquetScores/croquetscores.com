//! What the site a website serves is called.
//!
//! It is the site's own name rather than a word of anybody's language: it is in no catalogue,
//! and the site's pages and its emails (email_writer.rs) both call it this. A catalogue that
//! spelled it out would be a second place the site is called something, and the two would come
//! to disagree.
//!
//! Only the naming is here. Placing a request on the website its host names, which `site.ts`
//! does for the TypeScript site, waits for the site itself to be put together, since it is
//! written for whatever serves it.

use croquetscores_domain::tournaments::value_objects::website::{Site, Website};

/// What the site `website` serves is called.
#[must_use]
pub fn site_name_for(website: Website) -> &'static str {
    match website.site() {
        Site::CroquetScores => "Croquet Scores",
        Site::GateballScores => "Gateball Scores",
    }
}
