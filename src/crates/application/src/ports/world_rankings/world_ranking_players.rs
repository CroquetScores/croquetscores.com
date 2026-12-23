//! Where the players the world rankings know are kept, a sport's apart from the other's. Kept
//! rather than projected: they are the rankings' and not the site's, so nothing records them as
//! events.

use async_trait::async_trait;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::mediator::failure::Failure;
use crate::ports::world_rankings::world_ranking_lists::{ListedPlayer, WorldRankingSport};

/// A world ranking player a list kept gave another name: by the site's own identifier for them,
/// which a renaming keeps, with the name they now have, the name they had, and the players of
/// tournaments the rankings knew by name as them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenamedWorldRankingPlayer {
    /// The site's own identifier for them, which the players tied to them are tied by.
    pub id: String,
    /// The name the rankings now give them.
    pub name: String,
    /// The name the rankings gave them before.
    pub was: String,
    /// The players of tournaments, and of their teams, kept with their id before the list was
    /// kept, tied or not: those the rankings knew by name as them, who follow the rename too,
    /// though the old name finds nobody once it is kept.
    pub known_by_name: Vec<KnownByName>,
}

/// A player of a tournament, or of one of its teams, the rankings knew by name as a world ranking
/// player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownByName {
    /// The tournament they are a player of.
    pub tournament_id: String,
    /// Their own id, a tournament player's or a team player's.
    pub player_id: String,
}

/// The tournaments that have a player, or a player in a team, tied to a world ranking player, as
/// the read models hold them.
#[async_trait]
pub trait TournamentsTiedTo: Send + Sync + 'static {
    /// The ids of the tournaments with a player tied to the world ranking player whose site's own
    /// identifier is `id`, archived or not, each once.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn tournaments_tied_to(&self, id: &str) -> Result<Vec<String>, Failure>;
}

/// Where the tournaments follow the rankings' renames (`follow_world_ranking_rename.feature`).
#[async_trait]
pub trait RenamesFollowed: Send + Sync + 'static {
    /// Has every tournament with a player tied to one of `renamed`, or known by name as them,
    /// follow the rename, at `at`, in the transaction underway.
    ///
    /// # Errors
    ///
    /// Where the tournaments tied to a player cannot be found. A tournament that cannot follow,
    /// as one whose events cannot be read, is said as an error and passed over.
    async fn follow(
        &self,
        renamed: &[RenamedWorldRankingPlayer],
        at: ReadOnlyDate,
    ) -> Result<(), Failure>;
}

/// The players kept.
#[async_trait]
pub trait WorldRankingPlayers: Send + Sync + 'static {
    /// Keeps `players` as association croquet's list now has them, at `at`: one not kept before is
    /// added, one whose name has changed is renamed, one archived and listed again is no longer
    /// archived, and one kept and no longer listed is archived, unless it already was. Nobody is
    /// let go of, since the site has met them. Done in the transaction underway, and after any
    /// other keeping rather than alongside it. Says each player renamed, so that the tournaments
    /// whose players are tied to them can follow.
    ///
    /// # Errors
    ///
    /// `ListRefused` where a name on the list is kept for another player, and the store's own
    /// failure.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn keep_association_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure>;

    /// Keeps `players` as golf croquet's list now has them, at `at`, as association croquet's are
    /// kept.
    ///
    /// # Errors
    ///
    /// As `keep_association_croquet`.
    ///
    /// # Panics
    ///
    /// An implementation may, and says when.
    async fn keep_golf_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure>;
}

/// Where the players the world rankings know are found by their names, as the player dialogs ask
/// for them (`world_ranking_players_matching.feature`).
#[async_trait]
pub trait WorldRankingPlayerNames: Send + Sync + 'static {
    /// `sport`'s players in whose names `typed` begins a word, whatever its case, in alphabetical
    /// order of their names and then of their countries, no more than `most` of them. A space or a
    /// hyphen begins a word, and no character in `typed` stands for another.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn beginning(
        &self,
        sport: WorldRankingSport,
        typed: &str,
        most: usize,
    ) -> Result<Vec<WorldRankingPlayerOffered>, Failure>;

    /// Whether `name` is one of `sport`'s players, spelled exactly so.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn has(&self, sport: WorldRankingSport, name: &str) -> Result<bool, Failure>;
}

/// A world ranking player as they are offered to a manager typing a name: two of one name are two
/// players, told apart by their country, so the name alone would fold them into one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldRankingPlayerOffered {
    /// The site's own, which tells apart two players whose name and country a reader cannot.
    pub id: String,
    /// Their name, as the rankings spell it.
    pub name: String,
    /// Where they are from, as the site's own code for it, where the site knows.
    pub country: Option<String>,
}

/// One game of a world ranking player, told from their side.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a game as the store keeps it, a field to a column"
)]
pub struct KeptWorldRankingPlayerGame {
    /// The game's id.
    pub id: String,
    /// The tournament it was played in, by its id.
    pub tournament_id: String,
    /// The competition it was played in, by its id.
    pub competition_id: String,
    /// Nobody won a drawn game, whichever of the two was typed as the winner.
    pub won: bool,
    /// The player's score, as it is kept.
    pub score: String,
    /// The opponent's score, as it is kept.
    pub opponent_score: String,
    /// Empty where the opponent is not a world ranking player.
    pub opponent_id: Option<String>,
    /// As the rankings name the opponent where they know them, else as the tournament does.
    pub opponent_name: String,
    /// Whether it was drawn.
    pub drawn: bool,
    /// Whether it is archived.
    pub archived: bool,
    /// Whether it was withdrawn.
    pub withdrawn: bool,
    /// Empty for a game kept before the moment it was added was.
    pub added_at: Option<ReadOnlyDate>,
    /// When it last changed.
    pub changed_at: ReadOnlyDate,
}

/// Where a world ranking player's games are read, for an app that lists them. Read from the read
/// models and never from the events.
#[async_trait]
pub trait WorldRankingPlayerGamesKept: Send + Sync + 'static {
    /// The games of the player of `sport` the site gave `player_id`, archived and withdrawn ones
    /// too, in the order they were added in, and only those that changed after `changed_since`
    /// where one is given. Only games of a tournament of that sport. Nothing where the site has no
    /// such player, which is not the same as a player with no games.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn changed_after(
        &self,
        sport: WorldRankingSport,
        player_id: &str,
        changed_since: Option<ReadOnlyDate>,
    ) -> Result<Option<Vec<KeptWorldRankingPlayerGame>>, Failure>;
}

/// A world ranking player as the site keeps them, archived or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptWorldRankingPlayer {
    /// The site's own, which stays the player's when the rankings change the number.
    pub id: String,
    /// The number the rankings give them, which can change.
    pub world_ranking_id: i64,
    /// Their name, as the rankings spell it.
    pub name: String,
    /// Where they are from, as the site's own code for it. Golf croquet's players always have one,
    /// since it tells them apart; association croquet's have one once the rankings' list has been
    /// read since it was added.
    pub country: Option<String>,
    /// When they last changed.
    pub changed_at: ReadOnlyDate,
    /// Nothing for a player the rankings still list.
    pub archived_at: Option<ReadOnlyDate>,
}

/// Where a sport's players are read whole, for an app that lists them
/// (`world_ranking_players_for_apps.feature`).
#[async_trait]
pub trait WorldRankingPlayersKept: Send + Sync + 'static {
    /// Every player kept for `sport`, archived or not, in the order of their names and then of
    /// their numbers, and only those that changed after `changed_since` where one is given.
    ///
    /// # Errors
    ///
    /// The store's own failure.
    async fn changed_after(
        &self,
        sport: WorldRankingSport,
        changed_since: Option<ReadOnlyDate>,
    ) -> Result<Vec<KeptWorldRankingPlayer>, Failure>;
}
