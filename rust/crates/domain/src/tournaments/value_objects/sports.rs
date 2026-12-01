//! The sports each site offers, each in the order a reader is offered them: Association
//! Croquet and Golf Croquet first, then American 6 Wicket and Ricochet.

use super::sport::Sport;
use crate::tournaments::value_objects::website::Site;

/// The sports Croquet Scores offers: the four croquet sports.
pub const CROQUET_SCORES_SPORTS: [Sport; 4] = [
    Sport::ASSOCIATION_CROQUET,
    Sport::GOLF_CROQUET,
    Sport::AMERICAN_6_WICKET,
    Sport::RICOCHET,
];

/// The sports Gateball Scores offers: Gateball alone.
pub const GATEBALL_SCORES_SPORTS: [Sport; 1] = [Sport::GATEBALL];

/// The sports `site` offers.
#[must_use]
pub fn sports_offered(site: Site) -> &'static [Sport] {
    match site {
        Site::CroquetScores => &CROQUET_SCORES_SPORTS,
        Site::GateballScores => &GATEBALL_SCORES_SPORTS,
    }
}
