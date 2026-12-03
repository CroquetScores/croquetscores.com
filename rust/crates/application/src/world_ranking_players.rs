//! Where the players the world rankings know are kept, a sport's apart from the other's. Kept
//! rather than projected: they are the rankings' and not the site's, so nothing records them as
//! events.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::Failure;
use crate::world_ranking_lists::{ListedPlayer, WorldRankingSport};

/// The players kept.
#[async_trait]
pub trait WorldRankingPlayers: Send + Sync + 'static {
    /// Keeps `players` as association croquet's list now has them, at `at`: one not kept before is
    /// added, one whose name has changed is renamed, one archived and listed again is no longer
    /// archived, and one kept and no longer listed is archived, unless it already was. Nobody is
    /// let go of, since the site has met them. Done in the transaction underway, and after any
    /// other keeping rather than alongside it.
    ///
    /// # Errors
    ///
    /// `ListRefused` where a name on the list is kept for another player, and the store's own
    /// failure.
    async fn keep_association_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;

    /// Keeps `players` as golf croquet's list now has them, at `at`, as association croquet's are
    /// kept.
    ///
    /// # Errors
    ///
    /// As `keep_association_croquet`.
    async fn keep_golf_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;
}

/// Where the players the world rankings know are found by their names, as the player dialogs ask
/// for them (`world_ranking_players_matching.feature`).
#[async_trait]
pub trait WorldRankingPlayerNames: Send + Sync + 'static {
    /// The names of `sport`'s players in which `typed` begins a word, whatever its case, in
    /// alphabetical order, no more than `most` of them. A space or a hyphen begins a word, and no
    /// character in `typed` stands for another.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn beginning(
        &self,
        sport: WorldRankingSport,
        typed: &str,
        most: usize,
    ) -> Result<Vec<String>, Failure>;

    /// Whether `name` is one of `sport`'s players, spelled exactly so.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has(&self, sport: WorldRankingSport, name: &str) -> Result<bool, Failure>;
}
