//! A tournament's competitions, as its managers and scorers list them, each with its shape so that
//! a change to it can start from what it is; the names the website's competitions go by, for the
//! dialog to suggest one from; a competition changed, and made another kind; its players, each
//! with what they carry forward, and what one carries forward changed; its games; and a test's two
//! teams, each with its players in use (competitions.feature). Several of the tournament's players
//! are entered in a competition at once here too, as its Add Players dialog enters them
//! (`competition_players.feature`).
//!
//! A competition and a player in it are named in the address by the part of their ids after the
//! slash. Who may ask and change what is the tournament's to decide.
//!
//! A competition changed to Advantage where the website does not offer Advantage Golf Croquet is
//! refused before it is changed, and one already Advantage may still be changed (advantage.feature),
//! as a test is (teams.rs).

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post, put};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForward;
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
use croquetscores_application::operations::tournaments::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::add_swiss::SwissRequest;
use croquetscores_application::operations::tournaments::change_competition_kind::{
    ChangeCompetitionKind, KindRequest, KnockoutShapeRequest,
};
use croquetscores_application::operations::tournaments::competition_names_of_website::CompetitionNamesOfWebsite;
use croquetscores_application::operations::tournaments::competitions_of_tournament::{
    CompetitionsOfTournament, ListedCompetition, ListedKind,
};
use croquetscores_application::operations::tournaments::update_block::UpdateBlock;
use croquetscores_application::operations::tournaments::update_knockout::UpdateKnockout;
use croquetscores_application::operations::tournaments::update_swiss::UpdateSwiss;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::validation::Field;
use serde_json::{Value, json};

use super::{
    advantage_not_offered, done, flag_as_seen, listed_as, not_to_keep, said_by,
    signed_in_or_refused,
};
use crate::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::api::v1::conditional::{object, or_null, text};
use crate::assets::Assets;
use crate::errors::{Failed, not_there};
use crate::request_body::{count_of, number_of, numbers_of, optional_text_of, rules_of, text_of};
use crate::requested_at::RequestedAt;
use crate::site::website_of;

const COMPETITIONS: &str = "/api/site/tournaments/{id}/competitions";

/// The router given, with the routes of a tournament's competitions on it, each flag of a
/// competition's players answered with where its image is among `assets`, and a competition
/// changed to Advantage refused where `advantage` says it is not offered.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_competitions(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
    advantage: AdvantageOffered,
) -> Router<Arc<Mediator>> {
    router
        .route(
            COMPETITIONS,
            get(competitions).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/competition-names",
            get(competition_names).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}"),
            put(
                move |mediator: State<Arc<Mediator>>,
                      ids: Path<(String, String)>,
                      requested_at: RequestedAt,
                      request: Request| {
                    change_competition(mediator, ids, advantage, requested_at, request)
                },
            )
            .fallback(|| async { not_there() }),
        )
        .route(
            &format!("{COMPETITIONS}/{{competition}}/kind"),
            put(
                move |mediator: State<Arc<Mediator>>,
                      ids: Path<(String, String)>,
                      requested_at: RequestedAt,
                      request: Request| {
                    change_competition_kind(mediator, ids, advantage, requested_at, request)
                },
            )
            .fallback(|| async { not_there() }),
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
            &format!("{COMPETITIONS}/{{competition}}/players/{{player}}/carry-forward"),
            put(change_carry_forward).fallback(|| async { not_there() }),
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

// What the website's competitions are called, for the dialog to suggest a name from, less those the
// tournament has already. Matching what was typed to them is the dialog's, which has it as it is
// typed.
async fn competition_names(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    if let Err(refused) = signed_in_or_refused(request.extensions()) {
        return Ok(refused);
    }
    let names = mediator
        .query(CompetitionNamesOfWebsite {
            website: website_of(request.extensions()).host().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let names: Vec<String> = names.iter().map(|name| text(name)).collect();
    Ok(listed_as(&object(&[(
        "names",
        format!("[{}]", names.join(",")),
    )])))
}

// A competition changed, as the competition dialog sends it opened from Edit: its name and the
// shape its kind has. The kind is said rather than looked up, so that the command is the one the
// dialog meant, and a kind that is not the competition's is refused by the tournament as any other
// mistaken update is. Anything but a knockout or a Swiss is taken for a block.
async fn change_competition(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    advantage: AdvantageOffered,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let offered = advantage.to(request.extensions());
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    let (tournament, competition) = (
        format!("tournament/{id}"),
        format!("competition/{competition}"),
    );
    if makes_advantage_not_offered(
        &mediator,
        offered,
        &said,
        &reader,
        &tournament,
        Some(&competition),
    )
    .await?
    {
        return Ok(advantage_not_offered());
    }
    let name = text_of(&said, "name");
    let at = requested_at.moment();
    match text_of(&said, "kind").as_str() {
        "knockout" => {
            mediator
                .send(UpdateKnockout::new(
                    reader,
                    tournament,
                    competition,
                    name,
                    number_of(&said, "places"),
                    numbers_of(&said, "rounds"),
                    rules_of(&said),
                    at,
                ))
                .await?;
        }
        "swiss" => {
            mediator
                .send(UpdateSwiss::new(
                    reader,
                    tournament,
                    competition,
                    SwissRequest {
                        name,
                        best_of: number_of(&said, "bestOf"),
                        rules: rules_of(&said),
                    },
                    at,
                ))
                .await?;
        }
        _ => {
            mediator
                .send(UpdateBlock::new(
                    reader,
                    tournament,
                    competition,
                    BlockRequest {
                        name,
                        best_of: number_of(&said, "bestOf"),
                        rounds: number_of(&said, "rounds"),
                        rules: rules_of(&said),
                        tie_break: optional_text_of(&said, "tieBreak"),
                    },
                    at,
                ))
                .await?;
        }
    }
    Ok(done())
}

// A competition made another kind, as the competition dialog sends it opened from Edit with another
// kind chosen: the same body as a change, read the same way, but asked for as a change of kind, so
// that a change to the competition's own kind sent here is refused rather than taken for an update.
// Anything but a knockout or a Swiss is taken for a block, as a change takes it.
async fn change_competition_kind(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition)): Path<(String, String)>,
    advantage: AdvantageOffered,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let offered = advantage.to(request.extensions());
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    let (tournament, competition) = (
        format!("tournament/{id}"),
        format!("competition/{competition}"),
    );
    if makes_advantage_not_offered(
        &mediator,
        offered,
        &said,
        &reader,
        &tournament,
        Some(&competition),
    )
    .await?
    {
        return Ok(advantage_not_offered());
    }
    let name = text_of(&said, "name");
    let kind = match text_of(&said, "kind").as_str() {
        "knockout" => KindRequest::Knockout(KnockoutShapeRequest {
            name,
            places: number_of(&said, "places"),
            rounds: numbers_of(&said, "rounds"),
            rules: rules_of(&said),
        }),
        "swiss" => KindRequest::Swiss(SwissRequest {
            name,
            best_of: number_of(&said, "bestOf"),
            rules: rules_of(&said),
        }),
        _ => KindRequest::Block(BlockRequest {
            name,
            best_of: number_of(&said, "bestOf"),
            rounds: number_of(&said, "rounds"),
            rules: rules_of(&said),
            tie_break: optional_text_of(&said, "tieBreak"),
        }),
    };
    mediator
        .send(ChangeCompetitionKind::new(
            reader,
            tournament,
            competition,
            kind,
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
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

// What a competition's player carries forward, by the part of their id after
// `competition-player/`: all six counts said again, each as it was typed.
async fn change_carry_forward(
    State(mediator): State<Arc<Mediator>>,
    Path((id, competition, player)): Path<(String, String, String)>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (said, reader) = match said_by(request).await? {
        Ok(read) => read,
        Err(refused) => return Ok(refused),
    };
    let count = |count: CarryForwardCount| count_of(&said, count.name());
    mediator
        .send(ChangeCarryForward::new(
            reader,
            format!("tournament/{id}"),
            format!("competition/{competition}"),
            format!("competition-player/{player}"),
            CarryForwardCounts {
                match_wins: count(CarryForwardCount::MatchWins),
                match_losses: count(CarryForwardCount::MatchLosses),
                game_wins: count(CarryForwardCount::GameWins),
                game_losses: count(CarryForwardCount::GameLosses),
                hoops_for: count(CarryForwardCount::HoopsFor),
                hoops_against: count(CarryForwardCount::HoopsAgainst),
                // Not read yet: the dialog does not ask for net SF%, and nothing of the site's
                // says what one sent here is to do until it does.
                net_sf: None,
            },
            requested_at.moment(),
        ))
        .await?;
    Ok(done())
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
