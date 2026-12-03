//! Where the players the world rankings know are kept, a sport's apart from the other's. Kept
//! rather than projected: they are the rankings' and not the site's, so nothing records them as
//! events.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::failure::Failure;
use crate::world_ranking_lists::ListedPlayer;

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
