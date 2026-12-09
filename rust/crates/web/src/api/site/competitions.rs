//! A tournament's competitions, as its managers and scorers list them, each with its shape so that
//! a change to it can start from what it is. Ported from `GET /tournaments/:id/competitions` of
//! `src/web/api/site/index.ts`.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::competitions_of_tournament::{
    CompetitionsOfTournament, ListedCompetition, ListedKind,
};

use super::{listed_as, signed_in_or_refused};
use crate::api::v1::conditional::{object, or_null, text};
use crate::errors::{Failed, not_there};

/// The router given, with the list of a tournament's competitions on it.
pub fn register_competitions(router: Router<Arc<Mediator>>) -> Router<Arc<Mediator>> {
    router.route(
        "/api/site/tournaments/{id}/competitions",
        get(competitions).fallback(|| async { not_there() }),
    )
}

// A number as JavaScript writes it, which writes a whole number without a fraction.
fn number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        #[allow(clippy::cast_possible_truncation)]
        let whole = value as i64;
        whole.to_string()
    } else {
        serde_json::Value::from(value).to_string()
    }
}

// One competition, its fields in the order the TypeScript site writes them: what every competition
// has, then its kind and what that kind has. What may be nothing is left out where it is, as JSON
// leaves out what is undefined, except the most hoops, which is null for no most.
fn listed(competition: &ListedCompetition) -> String {
    let mut fields = vec![
        ("id", text(&competition.id)),
        ("name", text(&competition.name)),
        ("slug", text(&competition.slug)),
        ("archived", competition.archived.to_string()),
        ("handicap", competition.handicap.to_string()),
        ("drawsAllowed", competition.draws_allowed.to_string()),
        ("worldRankings", competition.world_rankings.to_string()),
        (
            "maximumHoops",
            or_null(competition.maximum_hoops.map(number)),
        ),
        ("advantage", competition.advantage.to_string()),
    ];
    match &competition.kind {
        ListedKind::Block {
            best_of,
            rounds,
            tie_break,
        } => fields.extend([
            ("kind", text("block")),
            ("bestOf", best_of.to_string()),
            ("rounds", rounds.to_string()),
            ("tieBreak", text(tie_break)),
        ]),
        ListedKind::Swiss { best_of } => {
            fields.extend([("kind", text("swiss")), ("bestOf", best_of.to_string())]);
        }
        ListedKind::Knockout {
            places,
            rounds,
            can_set_players,
            losers_of,
        } => {
            let rounds: Vec<String> = rounds.iter().map(u64::to_string).collect();
            fields.extend([
                ("kind", text("knockout")),
                ("places", places.to_string()),
                ("rounds", format!("[{}]", rounds.join(","))),
                ("canSetPlayers", can_set_players.to_string()),
            ]);
            if let Some(losers) = losers_of {
                fields.push((
                    "losersOf",
                    object(&[
                        ("competition", text(&losers.competition)),
                        ("round", number(losers.round)),
                    ]),
                ));
            }
        }
        ListedKind::Test {
            best_of,
            teams,
            starts,
            finishes,
            expected_matches,
            group,
            has_games,
        } => {
            let teams: Vec<String> = teams
                .iter()
                .map(|team| {
                    object(&[
                        ("id", text(&team.id)),
                        ("name", text(&team.name)),
                        ("shortName", text(&team.short_name)),
                    ])
                })
                .collect();
            fields.extend([
                ("kind", text("test")),
                ("bestOf", best_of.to_string()),
                ("teams", format!("[{}]", teams.join(","))),
                ("starts", text(starts)),
                ("finishes", text(finishes)),
                ("expectedMatches", expected_matches.to_string()),
            ]);
            if let Some(group) = group {
                fields.push(("group", text(group)));
            }
            fields.push(("hasGames", has_games.to_string()));
        }
    }
    object(&fields)
}

// A tournament's competitions, as its manager lists them, in the tournament's order.
async fn competitions(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let competitions = mediator
        .query(CompetitionsOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = competitions.iter().map(listed).collect();
    Ok(listed_as(&object(&[(
        "competitions",
        format!("[{}]", listed.join(",")),
    )])))
}
