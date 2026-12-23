//! What a tournament is, as `tournament/state.rs` applies what has happened to it: how a name is
//! compared, and the name a player is known by in the world rankings.

use unicode_normalization::UnicodeNormalization;

use crate::accounts::value_objects::person_name::PersonName;
use crate::text::trim;
use crate::text::unicode::case::lowercase;
use crate::tournaments::team_player::{TeamPlayer, TeamPlayerDetails};
use crate::tournaments::tournament_player::{TournamentPlayer, TournamentPlayerDetails};
use crate::tournaments::value_objects::world_ranking_name::WorldRankingName;

// A name is the same name however it is capitalised and however its accents were typed, as a
// reader takes it.
pub(in crate::tournaments::tournament) fn same_name(one: &str, other: &str) -> bool {
    lowercase(one).nfc().eq(lowercase(other).nfc())
}

// The name the rankings know a player by: their world ranking name, or their name where they have
// none, as `known_in_the_rankings` gives every player added or updated now one. Only a player kept
// before that has none.
pub(super) fn known_by(world_ranking_name: Option<&WorldRankingName>, name: &PersonName) -> String {
    world_ranking_name.map_or_else(|| name.to_string(), ToString::to_string)
}

// Whatever a player is added with or updated to, they have a world ranking name, since it is
// what the public site knows a player by from one tournament to the next: the one given, or
// their name where none was, in every sport.
pub(in crate::tournaments::tournament) fn known_in_the_rankings<'a>(
    details: &TournamentPlayerDetails<'a>,
) -> TournamentPlayerDetails<'a> {
    let blank = trim(details.world_ranking_name.unwrap_or("")).is_empty();
    TournamentPlayerDetails {
        world_ranking_name: if blank {
            Some(details.name)
        } else {
            details.world_ranking_name
        },
        ..*details
    }
}

// A team player's world ranking name, as `known_in_the_rankings` gives a tournament's player's.
pub(in crate::tournaments::tournament) fn known_in_the_rankings_of_team<'a>(
    details: &TeamPlayerDetails<'a>,
) -> TeamPlayerDetails<'a> {
    let blank = trim(details.world_ranking_name.unwrap_or("")).is_empty();
    TeamPlayerDetails {
        world_ranking_name: if blank {
            Some(details.name)
        } else {
            details.world_ranking_name
        },
        ..*details
    }
}

// Whether two players of a team are known in the rankings the same way: by one world ranking name,
// tied to one world ranking player.
pub(in crate::tournaments::tournament) fn same_in_the_rankings(
    one: &TeamPlayer,
    other: &TeamPlayer,
) -> bool {
    one.world_ranking_name().map(ToString::to_string)
        == other.world_ranking_name().map(ToString::to_string)
        && one.world_ranking_player_id() == other.world_ranking_player_id()
}

// What a player is, as an event of them writes it, so that two players are the same when
// every one of these is, and an update that changes nothing records nothing.
pub(in crate::tournaments::tournament) fn same_player(
    one: &TournamentPlayer,
    other: &TournamentPlayer,
) -> bool {
    one.name() == other.name()
        && one.representing() == other.representing()
        && one.handicap() == other.handicap()
        && one.flag().map(ToString::to_string) == other.flag().map(ToString::to_string)
        && one.world_ranking_name() == other.world_ranking_name()
        && one.world_ranking_player_id() == other.world_ranking_player_id()
}
