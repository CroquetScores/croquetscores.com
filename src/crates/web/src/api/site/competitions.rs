//! A tournament's competitions, as its managers and scorers list them, each with its shape so that
//! a change to it can start from what it is; its players, each with what they carry forward; its
//! games; and a test's two teams, each with its players in use (competitions.feature). Several of
//! the tournament's players are entered in a competition at once here too, as its Add Players
//! dialog enters them (`competition_players.feature`).
//!
//! A competition and a player in it are named in the address by the part of their ids after the
//! slash. Who may ask what is the tournament's to decide. A competition is changed and made another
//! kind, what a player carries forward is said, and the names the website's competitions go by are
//! offered, through `/api/v1` (`competition_changes.rs`).

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::enter_players::EnterPlayers;
use croquetscores_application::operations::competitions::games_of_competition::{
    GamesOfCompetition, ListedGame,
};
use croquetscores_application::operations::competitions::players_of_competition::{
    ListedCompetitionPlayer, PlayersOfCompetition,
};
use croquetscores_application::operations::competitions::players_of_test::{
    PlayersOfTest, TeamInTest,
};
use croquetscores_application::operations::tournaments::its_competitions::competitions_of_tournament::{
    CompetitionsOfTournament, ListedCompetition, ListedKind,
};
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCount;
use croquetscores_domain::validation::Field;
use serde_json::{Value, json};

use super::{flag_as_seen, listed_as, not_to_keep, said_by, signed_in_or_refused};
use crate::api::v1::conditional::{object, or_null, text};
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::Assets;
use crate::serving::errors::{Failed, not_there};

const COMPETITIONS: &str = "/api/site/tournaments/{id}/competitions";

/// The router given, with the routes of a tournament's competitions on it, each flag of a
/// competition's players answered with where its image is among `assets`.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_competitions(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    router
        .route(
            COMPETITIONS,
            get(competitions).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}/players"),
            get(
                move |mediator: State<Arc<Mediator>>,
                      ids: Path<(String, String)>,
                      request: Request| { players(mediator, ids, assets, request) },
            )
            .fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}/players/many"),
            post(enter_players).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}/games"),
            get(games).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}/teams"),
            get(teams).fallback(|| async { not_there() }),
        )
}

// A number as JavaScript writes it, which writes a whole number without a fraction.
fn number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a whole number no larger than a double holds exactly"
        )]
        let whole = value as i64;
        whole.to_string()
    } else {
        serde_json::Value::from(value).to_string()
    }
}

// One competition, its fields in the order the admin reads them: what every competition has, then
// its kind and what that kind has. What may be nothing is left out where it is, as JSON leaves out
// what is undefined, except the most hoops, which is null for no most.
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

// What a player carries forward, each count where they carry one, in the order the counts are
// named, a count that is not there left out.
fn carried(player: &ListedCompetitionPlayer) -> String {
    let counts: Vec<(&str, String)> = CarryForwardCount::ALL
        .into_iter()
        .filter_map(|count| {
            player
                .carry_forward
                .of(count)
                .map(|carried| (count.name(), carried.to_string()))
        })
        .collect();
    object(&counts)
}

// A competition's players, as its tournament's managers and scorers list them, in the
// competition's order, each flag as the reader sees it. The fields are in the order the admin
// reads them, the flag last, and what is nothing is left out.
async fn players(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    assets: Arc<Assets>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let players = mediator
        .query(PlayersOfCompetition {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
            competition: format!("competition/{competition}"),
        })
        .await?;
    let listed: Vec<String> = players
        .iter()
        .map(|player| {
            let mut fields = vec![
                ("id", text(&player.id)),
                ("tournamentPlayer", text(&player.tournament_player)),
                ("name", text(&player.name)),
            ];
            for (name, value) in [
                ("representing", &player.representing),
                ("handicap", &player.handicap),
            ] {
                if let Some(value) = value {
                    fields.push((name, text(value)));
                }
            }
            fields.extend([
                ("withdrawn", player.withdrawn.to_string()),
                ("hasGamesInUse", player.has_games_in_use.to_string()),
            ]);
            if let Some(drawn) = &player.drawn_against {
                fields.push(("drawnAgainst", text(drawn)));
            }
            fields.extend([
                ("bye", player.bye.to_string()),
                ("carryForward", carried(player)),
                ("order", player.order.to_string()),
            ]);
            if let Some(flag) = player
                .flag
                .as_deref()
                .and_then(|flag| flag_as_seen(request.extensions(), &assets, flag))
            {
                fields.push(("flag", flag));
            }
            object(&fields)
        })
        .collect();
    Ok(listed_as(&object(&[(
        "players",
        format!("[{}]", listed.join(",")),
    )])))
}

// Several of the tournament's players entered at once, by the parts of their ids after
// `tournament-player/`, and answered with their ids in the competition, in the order they were
// given, and those who were not entered, each as the rule it broke and where it was listed. Whole
// or nothing unless `"enterWhatCan"` is true, which is sent once the manager has been told which of
// them cannot be and has chosen to enter the rest (competition_players.feature). Whatever is not a
// list of text is as good as nobody listed, and is refused as that is.
async fn enter_players(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    let players: Vec<String> = said
        .get("players")
        .and_then(Value::as_array)
        .map_or_default(|listed| {
            listed
                .iter()
                .map(|each| format!("tournament-player/{}", each.as_str().unwrap_or_default()))
                .collect()
        });
    let entered = mediator
        .send(EnterPlayers::new(
            reader,
            format!("tournament/{id}"),
            format!("competition/{competition}"),
            players,
            said.get("enterWhatCan") == Some(&Value::Bool(true)),
            requested_at.moment(),
        ))
        .await?;
    let ids: Vec<&str> = entered
        .entered
        .iter()
        .map(croquetscores_domain::id::Id::value)
        .collect();
    let refused: Vec<Value> = entered
        .refused
        .iter()
        .map(|rule| json!({ "code": rule.code, "fields": rule.fields }))
        .collect();
    Ok(not_to_keep(
        StatusCode::CREATED,
        &json!({ "ids": ids, "refused": refused }),
    ))
}

// One game, its fields in the order the admin reads them, what is nothing left out.
fn game(listed: &ListedGame) -> String {
    let mut fields = vec![
        ("id", text(&listed.id)),
        ("winner", text(&listed.winner)),
        ("winnerId", text(&listed.winner_id)),
        ("winnerScore", text(&listed.winner_score)),
        ("loser", text(&listed.loser)),
        ("loserId", text(&listed.loser_id)),
        ("loserScore", text(&listed.loser_score)),
        ("archived", listed.archived.to_string()),
        ("archivable", listed.archivable.to_string()),
        ("withdrawn", listed.withdrawn.to_string()),
        ("withdrawable", listed.withdrawable.to_string()),
    ];
    let teams = [
        ("winnerTeam", &listed.winner_team),
        ("loserTeam", &listed.loser_team),
    ];
    fields.extend(
        teams
            .into_iter()
            .filter_map(|(name, team)| team.as_ref().map(|team| (name, text(team)))),
    );
    let counts = [
        (
            "winnerHoops",
            listed.winner_hoops.map(|hoops| hoops.to_string()),
        ),
        ("winnerWon", listed.winner_won.map(|won| won.to_string())),
        (
            "winnerTarget",
            listed.winner_target.map(|target| target.to_string()),
        ),
        (
            "loserHoops",
            listed.loser_hoops.map(|hoops| hoops.to_string()),
        ),
        (
            "loserTarget",
            listed.loser_target.map(|target| target.to_string()),
        ),
    ];
    fields.extend(
        counts
            .into_iter()
            .filter_map(|(name, value)| value.map(|value| (name, value))),
    );
    object(&fields)
}

// A competition's games, as its tournament's managers and scorers list them, archived ones among
// them, in the order they were added.
async fn games(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let games = mediator
        .query(GamesOfCompetition {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
            competition: format!("competition/{competition}"),
        })
        .await?;
    let listed: Vec<String> = games.iter().map(game).collect();
    Ok(listed_as(&object(&[(
        "games",
        format!("[{}]", listed.join(",")),
    )])))
}

// One of a test's teams, with its players in use, each by id and name.
fn team(listed: &TeamInTest) -> String {
    let players: Vec<String> = listed
        .players
        .iter()
        .map(|player| object(&[("id", text(&player.id)), ("name", text(&player.name))]))
        .collect();
    object(&[
        ("id", text(&listed.id)),
        ("name", text(&listed.name)),
        ("shortName", text(&listed.short_name)),
        ("players", format!("[{}]", players.join(","))),
    ])
}

// A test's two teams and their players in use, the first first, as its managers and scorers choose
// a game's players from them.
async fn teams(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let teams = mediator
        .query(PlayersOfTest {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
            test: format!("competition/{competition}"),
        })
        .await?;
    let listed: Vec<String> = teams.iter().map(team).collect();
    Ok(listed_as(&object(&[(
        "teams",
        format!("[{}]", listed.join(",")),
    )])))
}
