//! Whether a website offers Advantage Golf Croquet (`advantage_golf_croquet.feature`).
//!
//! Only the one answer is here. Giving a manager the choice of it, and refusing a request that
//! would make a competition Advantage where it is not offered, as `advantageOffered.ts` does for
//! the TypeScript site, wait for the pages and the requests they are written for.

use croquetscores_domain::tournaments::value_objects::website::{Site, Website};

/// Whether `website` offers Advantage Golf Croquet: a manager is given the choice of it, and a
/// request that says a competition is Advantage is answered.
///
/// It is a major change to how a competition is scored and ranked, so it is first offered where
/// anything entered may be removed, on a try website, and where somebody is working on the
/// site, and is released to croquetscores.com by `setting`. It is a rule of golf croquet, so
/// Gateball Scores never offers it, whatever the setting says.
#[must_use]
pub fn advantage_golf_croquet_is_offered(website: Website, setting: bool) -> bool {
    if website.site() != Site::CroquetScores {
        return false;
    }
    // Development is where the site is worked on, and offers what is being worked on. It is
    // told apart from croquetscores.com, whose tournaments it keeps and reads, by being the
    // website it is and not by where it is served.
    website.is_try() || website == Website::Development || setting
}
