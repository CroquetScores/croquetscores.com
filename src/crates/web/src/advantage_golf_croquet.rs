//! Whether a website offers Advantage Golf Croquet (`advantage_golf_croquet.feature`), and whether
//! a request would make a competition Advantage where it does not, which is refused
//! (advantage.feature). Held once for `/api/site` and `/api/v1`, so that a route moved from the
//! one to the other is refused as it was. How the refusal is said is each API's own.

use axum::http::Extensions;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::competitions_of_tournament::CompetitionsOfTournament;
use croquetscores_domain::tournaments::value_objects::website::{Site, Website};
use serde_json::Value;

use crate::request_body::yes_or_no_of;
use crate::site::served_as_of;

/// Where `/api/site` answers whether the website offers Advantage Golf Croquet, which the admin
/// asks before it offers the choice.
pub const ADVANTAGE_OFFERED_API_PATH: &str = "/api/site/advantage-golf-croquet";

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

/// What the site was told of Advantage Golf Croquet, given to the routes that answer whether it is
/// offered and that refuse a competition made Advantage where it is not.
#[derive(Clone, Copy, Debug)]
pub struct AdvantageOffered {
    setting: bool,
}

impl AdvantageOffered {
    /// As the site is told by its `ADVANTAGE_GOLF_CROQUET` setting.
    #[must_use]
    pub const fn new(setting: bool) -> Self {
        Self { setting }
    }

    /// Whether Advantage Golf Croquet is offered to the request whose `extensions` these are: by
    /// the address it was served as and not the website it is for, since development is for
    /// croquetscores.com and is told apart from it here, as it offers what is being worked on.
    ///
    /// # Panics
    ///
    /// Where the request was never placed on a website, as `served_as_of` says.
    #[must_use]
    pub fn to(self, extensions: &Extensions) -> bool {
        advantage_golf_croquet_is_offered(served_as_of(extensions), self.setting)
    }
}

/// Whether a request that said `said`, to a website that offers Advantage where `offered`, would
/// make `competition` of `tournament` Advantage, as `reader` asks, where it is not offered: added,
/// where `competition` is `None`, or changed.
///
/// Leaving a competition as it is, or switching Advantage off, is not refused: a site that offered
/// Advantage and no longer does still has its Advantage competitions, and the dialog that changes
/// one says what it is as it says its other rules, so refusing that would leave a manager unable to
/// rename a competition they had already made. A competition being added is not Advantage yet.
///
/// # Errors
///
/// What the tournament refused when asked for its competitions, as the reader may not have them.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn makes_advantage_not_offered(
    mediator: &Mediator,
    offered: bool,
    said: &Value,
    reader: &str,
    tournament: &str,
    competition: Option<&str>,
) -> Result<bool, Failure> {
    if yes_or_no_of(said, "advantage") != Some(true) || offered {
        return Ok(false);
    }
    let Some(competition) = competition else {
        return Ok(true);
    };
    let listed = mediator
        .query(CompetitionsOfTournament {
            account: reader.to_owned(),
            tournament: tournament.to_owned(),
        })
        .await?;
    Ok(!listed
        .iter()
        .any(|each| each.id == competition && each.advantage))
}
