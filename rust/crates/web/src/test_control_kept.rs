//! What a tournament holds, said in plain data for the test control, as `testControlKept.ts` says
//! it for the TypeScript site: names and ids and the few facts about each that a scenario says
//! were kept. No domain type leaves the site, so the specs that ask need to know none. The fields
//! are named as the TypeScript control names them, since the same steps read both.

use croquetscores_domain::tournaments::competition::Competition;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCount;
use croquetscores_domain::tournaments::manager_note::ManagerNote;
use croquetscores_domain::tournaments::team::Team;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionShape, Tournament,
};
use croquetscores_domain::validation::Field;
use serde_json::{Value, json};

/// The tournament `tournament`, as plain data.
///
/// # Panics
///
/// Never in practice, as the tournament's own accessors say: what it recorded is what it can apply.
/// Nor where `Tournament::address`, `Tournament::country`, `Tournament::finishes`,
/// `Tournament::format`, `Tournament::international`, `Tournament::level_tests_drawn`,
/// `Tournament::name`, `Tournament::national`, `Tournament::region`, `Tournament::sport`,
/// `Tournament::starts` or `Tournament::subtitle` does, and each says why it does not.
#[must_use]
pub fn plain_tournament(tournament: &Tournament) -> Value {
    let players: Vec<Value> = tournament
        .players()
        .into_iter()
        .map(|player| {
            without_nothing(json!({
                "id": player.id().value(),
                "name": player.name().to_string(),
                "representing": player.representing(),
                "handicap": player.handicap(),
                "flag": player.flag().map(ToString::to_string),
                "worldRankingName": player.world_ranking_name().map(ToString::to_string),
                "slug": player.slug().to_string(),
                "order": player.order(),
                "archived": player.archived(),
            }))
        })
        .collect();
    let teams: Vec<Value> = tournament.teams().into_iter().map(plain_team).collect();
    let competitions: Vec<Value> = tournament
        .competitions()
        .into_iter()
        .map(plain_competition_in)
        .collect();
    without_nothing(json!({
        "id": tournament.id().value(),
        "address": tournament.address().to_string(),
        "name": tournament.name().to_string(),
        "archived": tournament.archived(),
        "format": tournament.format().name(),
        "sport": tournament.sport().code(),
        "country": tournament.country().code(),
        "region": tournament.region().map(croquetscores_domain::tournaments::value_objects::region::Region::code),
        "subtitle": tournament.subtitle().map(croquetscores_domain::tournaments::value_objects::tournament_subtitle::TournamentSubtitle::markdown),
        "starts": tournament.starts().to_iso_string(),
        "finishes": tournament.finishes().to_iso_string(),
        "national": tournament.national(),
        "international": tournament.international(),
        "levelTestsDrawn": tournament.level_tests_drawn(),
        "managers": tournament.managers().iter().map(croquetscores_domain::id::Id::value).collect::<Vec<_>>(),
        "scorers": tournament.scorers().iter().map(croquetscores_domain::id::Id::value).collect::<Vec<_>>(),
        "players": players,
        "teams": teams,
        "competitions": competitions,
    }))
}

// A team of the tournament, with its players, as plain data.
fn plain_team(team: &Team) -> Value {
    let players: Vec<Value> = team
        .players()
        .into_iter()
        .map(|player| {
            without_nothing(json!({
                "id": player.id().value(),
                "name": player.name().to_string(),
                "worldRankingName": player.world_ranking_name().map(ToString::to_string),
            }))
        })
        .collect();
    without_nothing(json!({
        "id": team.id().value(),
        "name": team.name().to_string(),
        "shortName": team.short_name().to_string(),
        "flag": team.flag().map(ToString::to_string),
        "slug": team.slug().to_string(),
        "order": team.order(),
        "archived": team.archived(),
        "players": players,
    }))
}

// A competition of the tournament, its rules and what its kind holds, as plain data.
fn plain_competition_in(competition: &CompetitionInTournament) -> Value {
    let reference = &competition.reference;
    let rules = &competition.rules;
    let mut plain = json!({
        "id": reference.id().value(),
        "name": reference.name().to_string(),
        "slug": reference.slug().to_string(),
        "order": reference.order(),
        "archived": reference.archived(),
        "rules": {
            "handicap": rules.handicap,
            "drawsAllowed": rules.draws_allowed,
            "worldRankings": rules.world_rankings,
            "maximumHoops": rules.maximum_hoops,
            "advantage": rules.advantage,
        },
    });
    let shaped = match &competition.shape {
        CompetitionShape::Block {
            best_of,
            rounds,
            tie_break,
        } => json!({
            "kind": "block",
            "bestOf": best_of.count(),
            "rounds": rounds.count(),
            "tieBreak": tie_break.code(),
        }),
        CompetitionShape::Knockout { draw, losers_of } => json!({
            "kind": "knockout",
            "places": draw.places(),
            "drawRounds": draw.rounds().iter().map(|round| round.count()).collect::<Vec<_>>(),
            "losersOf": losers_of.as_ref().map(|losers_of| json!({
                "competitionId": losers_of.competition_id.value(),
                "round": losers_of.round,
            })),
        }),
        CompetitionShape::Swiss { best_of } => json!({
            "kind": "swiss",
            "bestOf": best_of.count(),
        }),
        CompetitionShape::Test {
            first_team,
            second_team,
            starts,
            finishes,
            expected_matches,
            best_of,
            group,
        } => json!({
            "kind": "test",
            "firstTeam": first_team.value(),
            "secondTeam": second_team.value(),
            "expectedMatches": expected_matches.count(),
            "bestOf": best_of.count(),
            "group": group.as_ref().map(croquetscores_domain::tournaments::value_objects::test_group::TestGroup::as_str),
            "starts": starts.to_iso_string(),
            "finishes": finishes.to_iso_string(),
        }),
    };
    if let (Value::Object(plain), Value::Object(shaped)) = (&mut plain, shaped) {
        plain.extend(shaped);
    }
    without_nothing(plain)
}

/// What the competition `competition` holds, as plain data: its players, byes among them, and its
/// games by the ids of those who played them, as `plainCompetition` says it.
///
/// # Panics
///
/// Never in practice: only where `Competition::all_players` or `CompetitionPlayer::is_bye` does,
/// and each says why it does not.
#[must_use]
pub fn plain_competition(competition: &Competition) -> Value {
    let players: Vec<Value> = competition
        .all_players()
        .iter()
        .map(|player| {
            // Only the counts carried, by the names the dialog gives them.
            let carried: serde_json::Map<String, Value> = CarryForwardCount::ALL
                .into_iter()
                .filter_map(|count| {
                    player
                        .carry_forward()
                        .of(count)
                        .map(|value| (count.name().to_owned(), Value::from(value)))
                })
                .collect();
            json!({
                "id": player.id().value(),
                "tournamentPlayer": player.tournament_player().value(),
                "order": player.order(),
                "withdrawn": player.withdrawn(),
                "bye": player.is_bye(),
                "carryForward": carried,
            })
        })
        .collect();
    let games: Vec<Value> = competition
        .games()
        .iter()
        .map(|game| {
            json!({
                "winner": game.winner().value(),
                "loser": game.loser().value(),
                "winnerScore": game.winner_score().points(),
                "loserScore": game.loser_score().points(),
                "winnerWritten": game.winner_score().to_string(),
                "loserWritten": game.loser_score().to_string(),
                "marked": game.winner_score().marked(),
                "archived": game.archived(),
                "withdrawn": game.withdrawn(),
            })
        })
        .collect();
    json!({ "players": players, "games": games })
}

/// The note `note`, as plain data, as the TypeScript control's `notesOf` says each.
///
/// # Panics
///
/// Never in practice, as `ManagerNote::title` says: what it recorded is what it can apply.
#[must_use]
pub fn plain_note(note: &ManagerNote) -> Value {
    without_nothing(json!({
        "title": note.title().to_string(),
        "description": note.description().map(ToString::to_string),
        "deleted": note.deleted(),
    }))
}

// `plain` without the fields it has nothing for, as the TypeScript control leaves out what is
// undefined, rather than saying they are nothing. A most of hoops that is nothing is said, since
// the TypeScript control says it as null, and it is in the rules, which this does not reach into.
fn without_nothing(mut plain: Value) -> Value {
    if let Value::Object(fields) = &mut plain {
        fields.retain(|_, value| !value.is_null());
    }
    plain
}
