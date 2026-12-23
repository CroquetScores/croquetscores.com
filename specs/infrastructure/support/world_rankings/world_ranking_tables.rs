//! Where the world ranking lists' players are kept, for each sport. Written out rather than made
//! from the sport, as the store writes them, so that nothing a scenario says is part of a statement
//! and the specs do not lean on the code they hold to account. Included by the support of the world
//! ranking lists' players and by what stands them up beside the accounts.
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// The table the players of `sport` are kept in.
pub const fn table_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_players",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_players",
    }
}

/// The column of `table_of(sport)` that holds a player's world ranking id.
pub const fn identifier_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_id",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_id",
    }
}
