//! Which countries the world rankings' lists of events name, for each sport that has one
//! (`world_rankings/file_countries.feature`). A country is named by the list of a sport and by none
//! of the others: a tournament played in a country only another sport's list names is one this
//! sport's list does not know.

use std::collections::HashSet;

use crate::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// The code a list that could not be read is refused with, naming the file and the line of the
/// row.
pub const UNREADABLE_ROW: &str = "WorldRankingCountries.UnreadableRow";

/// The countries the world rankings' lists name.
pub trait WorldRankingCountries: Send + Sync + 'static {
    /// The codes of the site's countries the list of `sport` names.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    fn countries_of(&self, sport: WorldRankingSport) -> HashSet<String>;
}
