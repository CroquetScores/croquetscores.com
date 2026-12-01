//! The formats each site offers, each in the order a reader is offered them: Standard
//! first, since most tournaments are played in it, then Teams as the general format for
//! an event between teams, then the particular team events.

use super::tournament_format::TournamentFormat;
use crate::tournaments::value_objects::website::Site;

/// The formats Croquet Scores offers: every one there is.
pub const CROQUET_SCORES_FORMATS: [TournamentFormat; 5] = TournamentFormat::ALL;

/// The formats Gateball Scores offers: Standard alone, as no team format is a gateball
/// event.
pub const GATEBALL_SCORES_FORMATS: [TournamentFormat; 1] = [TournamentFormat::STANDARD];

/// The formats `site` offers.
#[must_use]
pub fn formats_offered(site: Site) -> &'static [TournamentFormat] {
    match site {
        Site::CroquetScores => &CROQUET_SCORES_FORMATS,
        Site::GateballScores => &GATEBALL_SCORES_FORMATS,
    }
}
