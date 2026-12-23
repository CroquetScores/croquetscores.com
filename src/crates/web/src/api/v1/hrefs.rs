//! Where the API tells of a thing, which is the `href` every answer of it gives, and where the
//! public site shows it, which is its `uri`. Held here so that a list and the thing it lists say
//! the same of it.

use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;

/// Where the public site shows a thing, as the path a link to it is made from: the address the
/// application keeps, which has no slash before it, with one.
#[must_use]
pub fn uri_of(address: &str) -> String {
    format!("/{address}")
}

/// An id is its kind, a slash, and the rest; an address of the API names a thing by the rest, so
/// that the id is one segment of it. An id with no slash is named whole.
#[must_use]
pub fn bare(id: &str) -> &str {
    id.split_once('/').map_or(id, |(_, rest)| rest)
}

/// Where the API tells of the tournament with the id `tournament`.
#[must_use]
pub fn tournament_href(tournament: &str) -> String {
    format!("/api/v1/tournaments/{}", bare(tournament))
}

/// Where the API tells of the competition with the id `competition` of the tournament with the id
/// `tournament`.
#[must_use]
pub fn competition_href(tournament: &str, competition: &str) -> String {
    format!(
        "{}/competitions/{}",
        tournament_href(tournament),
        bare(competition)
    )
}

/// Where the API tells of the games of the competition with the id `competition` of the tournament
/// with the id `tournament`, which every competition has.
#[must_use]
pub fn games_href(tournament: &str, competition: &str) -> String {
    format!("{}/games", competition_href(tournament, competition))
}

/// Where the API tells of the players and byes of the competition with the id `competition` of the
/// tournament with the id `tournament`, which a block, a Swiss and a knockout have.
#[must_use]
pub fn players_href(tournament: &str, competition: &str) -> String {
    format!("{}/players", competition_href(tournament, competition))
}

/// Where the API tells of the standings of the competition with the id `competition` of the
/// tournament with the id `tournament`, which only a block and a Swiss have.
#[must_use]
pub fn standings_href(tournament: &str, competition: &str) -> String {
    format!("{}/standings", competition_href(tournament, competition))
}

/// Where the API tells of the games of the world ranking player of `sport` with the id `player`.
#[must_use]
pub fn world_ranking_player_games_href(sport: WorldRankingSport, player: &str) -> String {
    format!(
        "/api/v1/{}/world-ranking-players/{}/games",
        sport.code(),
        bare(player)
    )
}
