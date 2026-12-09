//! `/api/site`: JSON, for the website's own pages, as `src/web/api/site/index.ts` is for the
//! TypeScript site, and not for apps, which have an API of their own. Its routes arrive here as
//! the features that ask them are converted (#1178).
//!
//! The first is the one errors.feature sends a body it cannot read to, changing a key's limits.
//! It is brought whole, with the operation it sends, rather than as an address that only reads a
//! body, so that nothing here answers otherwise than the TypeScript site would. Its own feature,
//! apiKeys.feature, comes with the pages that make keys.
//!
//! The second is the health check, which unknownHost.feature asks from an address that is no
//! website's. The third is the question put to the help, which the panel at the top of the help
//! asks as it is typed (helpSearch.feature).
//!
//! A tournament's scorers and its managers are listed to its managers here, as the website's page
//! that manages them lists them; tournamentPeople.feature reads them so to see a change made through
//! `/api/v1`. Only the lists are here: making and taking one off is at `/api/v1` alone, and asking
//! anything else of these addresses is answered as an address nothing is at, as Fastify answers it.
//!
//! What the admin's first page asks follows: the tournaments the reader looks after in a year, the
//! years they have any in, and the names of the website's tournaments for the form that creates
//! one to suggest from (myTournaments.feature). A tournament, a competition and a team found by
//! the tournament's address are in `at_address`; a tournament's players, as its manager adds,
//! pairs and corrects them, in `players`; its teams, their players and its tests, as its manager
//! corrects them, in `teams`; and its competitions, as its managers list them, in `competitions`.
//!
//! A tournament's players and its teams are listed to its managers here too, as the website's
//! pages that manage them list them, each flag as the reader sees it, and a team's players and a
//! competition's as well; tournamentPlayerActions.feature, teamActions.feature,
//! teamPlayerActions.feature and competitionPlayerActions.feature read them so to see one changed
//! through `/api/v1`. A competition's games are listed to its managers and scorers so, for
//! competitionGameActions.feature. Adding a team and entering a player come with the features that
//! ask them; until then they are answered as an address nothing is at.

mod at_address;
mod competitions;
mod players;
mod teams;

use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::change_api_key_limits::ChangeApiKeyLimits;
use croquetscores_application::operations::competitions::games_of_competition::GamesOfCompetition;
use croquetscores_application::operations::competitions::players_of_competition::PlayersOfCompetition;
use croquetscores_application::operations::help::search_help::SearchHelp;
use croquetscores_application::operations::tournaments::managers_of_tournament::{
    ManagersListed, ManagersOfTournament,
};
use croquetscores_application::operations::tournaments::players_of_team::PlayersOfTeam;
use croquetscores_application::operations::tournaments::players_of_tournament::PlayersOfTournament;
use croquetscores_application::operations::tournaments::scorers_of_tournament::ScorersOfTournament;
use croquetscores_application::operations::tournaments::teams_of_tournament::TeamsOfTournament;
use croquetscores_application::operations::tournaments::tournament_names_of_website::TournamentNamesOfWebsite;
use croquetscores_application::operations::tournaments::tournament_years_of_account::TournamentYearsOfAccount;
use croquetscores_application::operations::tournaments::tournaments_of_account::{
    TournamentOfAccount, TournamentsOfAccount,
};
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCount;
use croquetscores_domain::tournaments::value_objects::flags::Flags;
use croquetscores_domain::validation::Field;
use serde_json::{Map, Value, json};

use crate::api::v1::conditional::{object, text};
use crate::api::v1::tournaments::asked_in;
use crate::assets::Assets;
use crate::errors::{Failed, not_there};
use crate::help_search::{HELP_SEARCH_API_PATH, answer_help_question};
use crate::language::speaking_of;
use crate::public::help::help_address_of;
use crate::reader::{is_administrator, reader_of};
use crate::request_body::{number_of, said_in, text_of};
use crate::requested_at::RequestedAt;
use crate::site::website_of;
use at_address::register_at_address;
use competitions::register_competitions;
use players::register_players;
use teams::register_teams;

/// The router given, with the routes of `/api/site` on it, each sending what it is asked to the
/// mediator the router holds. A flag is answered with where its image is among `assets`.
pub fn register_api_site(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    let router = register_competitions(register_players(register_teams(router)));
    let of_players = Arc::clone(&assets);
    let of_entrants = Arc::clone(&assets);
    register_at_address(router, Arc::clone(&assets))
        .route("/api/site/health", get(health))
        .route("/api/site/api-keys/limits", post(change_api_key_limits))
        .route(HELP_SEARCH_API_PATH, post(search_help))
        .route(
            "/api/site/tournaments/{id}/scorers",
            get(scorers).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/managers",
            get(managers).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/my/tournaments",
            get(my_tournaments).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/my/tournament-years",
            get(my_tournament_years).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/names",
            get(tournament_names).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/players",
            get(
                move |mediator: State<Arc<Mediator>>, id: Path<String>, request: Request| {
                    players(mediator, id, of_players, request)
                },
            )
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/competitions/{competition}/players",
            get(
                move |mediator: State<Arc<Mediator>>,
                      ids: Path<(String, String)>,
                      request: Request| {
                    players_of_competition(mediator, ids, of_entrants, request)
                },
            )
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/competitions/{competition}/games",
            get(games_of_competition).fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/teams",
            get(
                move |mediator: State<Arc<Mediator>>, id: Path<String>, request: Request| {
                    teams(mediator, id, assets, request)
                },
            )
            .fallback(|| async { not_there() }),
        )
        .route(
            "/api/site/tournaments/{id}/teams/{team}/players",
            get(players_of_team).fallback(|| async { not_there() }),
        )
}

// A tournament's scorers, as its manager lists them, in the order the TypeScript site writes them.
async fn scorers(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let scorers = mediator
        .query(ScorersOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = scorers
        .iter()
        .map(|scorer| object(&[("id", text(&scorer.id)), ("name", text(&scorer.name))]))
        .collect();
    Ok(listed_as(&object(&[(
        "scorers",
        format!("[{}]", listed.join(",")),
    )])))
}

// A tournament's managers, as its manager lists them, and whether the reader may change them, in the
// order the TypeScript site writes them. An email address is written only where the application
// answers one.
async fn managers(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let ManagersListed {
        managers,
        may_change,
    } = mediator
        .query(ManagersOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = managers
        .iter()
        .map(|manager| {
            let mut fields = vec![
                ("id", text(&manager.id)),
                ("name", text(&manager.name)),
                ("isReader", manager.is_reader.to_string()),
            ];
            if let Some(address) = &manager.email_address {
                fields.push(("emailAddress", text(address)));
            }
            object(&fields)
        })
        .collect();
    Ok(listed_as(&object(&[
        ("managers", format!("[{}]", listed.join(","))),
        ("mayChange", may_change.to_string()),
    ])))
}

// A tournament's players, as its manager lists them, in the order the TypeScript site writes them,
// which puts the flag last, and each of the rest that may be nothing only where it is something.
async fn players(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    assets: Arc<Assets>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let players = mediator
        .query(PlayersOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = players
        .iter()
        .map(|player| {
            let mut fields = vec![("id", text(&player.id)), ("name", text(&player.name))];
            let maybe = [
                ("representing", &player.representing),
                ("handicap", &player.handicap),
                ("worldRankingName", &player.world_ranking_name),
            ];
            for (name, value) in maybe {
                if let Some(value) = value {
                    fields.push((name, text(value)));
                }
            }
            let competitions: Vec<String> =
                player.competitions.iter().map(|name| text(name)).collect();
            fields.extend([
                ("archived", player.archived.to_string()),
                ("hasPlayed", player.has_played.to_string()),
                ("competitions", format!("[{}]", competitions.join(","))),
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

// A competition's players, as its tournament's managers and scorers list them, in the order the
// TypeScript site writes them, which puts the flag last, and each of the rest that may be nothing
// only where it is something, the counts carried forward among them.
async fn players_of_competition(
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
            fields.push(("withdrawn", player.withdrawn.to_string()));
            fields.push(("hasGamesInUse", player.has_games_in_use.to_string()));
            if let Some(against) = &player.drawn_against {
                fields.push(("drawnAgainst", text(against)));
            }
            let carried: Vec<(&str, String)> = CarryForwardCount::ALL
                .into_iter()
                .filter_map(|count| {
                    player
                        .carry_forward
                        .of(count)
                        .map(|value| (count.name(), value.to_string()))
                })
                .collect();
            fields.extend([
                ("bye", player.bye.to_string()),
                ("carryForward", object(&carried)),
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

// A tournament's teams, as its manager lists them, in the order the TypeScript site writes them,
// which puts the flag last, and only where the team flies one.
async fn teams(
    State(mediator): State<Arc<Mediator>>,
    Path(id): Path<String>,
    assets: Arc<Assets>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let teams = mediator
        .query(TeamsOfTournament {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
        })
        .await?;
    let listed: Vec<String> = teams
        .iter()
        .map(|team| {
            let mut fields = vec![
                ("id", text(&team.id)),
                ("name", text(&team.name)),
                ("shortName", text(&team.short_name)),
                ("slug", text(&team.slug)),
                ("archived", team.archived.to_string()),
                ("inATest", team.in_a_test.to_string()),
            ];
            if let Some(flag) = team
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
        "teams",
        format!("[{}]", listed.join(",")),
    )])))
}

// A competition's games, as its tournament's managers and scorers list them, in the order the
// TypeScript site writes them: what may be nothing left out where it is, as its JSON leaves out
// what is undefined.
async fn games_of_competition(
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
    let listed: Vec<String> = games
        .iter()
        .map(|game| {
            let mut fields = vec![
                ("id", text(&game.id)),
                ("winner", text(&game.winner)),
                ("winnerId", text(&game.winner_id)),
                ("winnerScore", text(&game.winner_score)),
                ("loser", text(&game.loser)),
                ("loserId", text(&game.loser_id)),
                ("loserScore", text(&game.loser_score)),
                ("archived", game.archived.to_string()),
                ("archivable", game.archivable.to_string()),
                ("withdrawn", game.withdrawn.to_string()),
                ("withdrawable", game.withdrawable.to_string()),
            ];
            let maybe = [
                ("winnerTeam", game.winner_team.as_deref().map(text)),
                ("loserTeam", game.loser_team.as_deref().map(text)),
                (
                    "winnerHoops",
                    game.winner_hoops.map(|hoops| hoops.to_string()),
                ),
                ("winnerWon", game.winner_won.map(|won| won.to_string())),
                (
                    "winnerTarget",
                    game.winner_target.map(|target| target.to_string()),
                ),
                (
                    "loserHoops",
                    game.loser_hoops.map(|hoops| hoops.to_string()),
                ),
                (
                    "loserTarget",
                    game.loser_target.map(|target| target.to_string()),
                ),
            ];
            fields.extend(
                maybe
                    .into_iter()
                    .filter_map(|(name, value)| value.map(|value| (name, value))),
            );
            object(&fields)
        })
        .collect();
    Ok(listed_as(&object(&[(
        "games",
        format!("[{}]", listed.join(",")),
    )])))
}

// A team's players, as its manager lists them, in the order the TypeScript site writes them, a
// world ranking name only where the player has one.
async fn players_of_team(
    State(mediator): State<Arc<Mediator>>,
    Path((id, team)): Path<(String, String)>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let players = mediator
        .query(PlayersOfTeam {
            account: reader.value().to_owned(),
            tournament: format!("tournament/{id}"),
            team: format!("team/{team}"),
        })
        .await?;
    let listed: Vec<String> = players
        .iter()
        .map(|player| {
            let mut fields = vec![("id", text(&player.id)), ("name", text(&player.name))];
            if let Some(name) = &player.world_ranking_name {
                fields.push(("worldRankingName", text(name)));
            }
            fields.push(("archived", player.archived.to_string()));
            fields.push(("hasPlayed", player.has_played.to_string()));
            object(&fields)
        })
        .collect();
    Ok(listed_as(&object(&[(
        "players",
        format!("[{}]", listed.join(",")),
    )])))
}

// A flag, as a reader sees it: its picture, and the name of the place it is the flag of, in the
// reader's language. Nothing where there is no such flag, which leaves it out of what is listed, as
// the TypeScript site leaves it out.
fn flag_as_seen(extensions: &Extensions, assets: &Assets, code: &str) -> Option<String> {
    let flag = Flags::there_are().find(code)?;
    let name = speaking_of(extensions).say(&format!("country.{}", flag.name()), &HashMap::new());
    Some(object(&[
        ("code", text(flag.name())),
        ("name", text(&name)),
        (
            "image",
            text(&assets.url(&format!("images/{}", flag.relative_path()))),
        ),
    ]))
}

// A list, kept by nobody, since it is the reader's and changes as they change it.
fn listed_as(said: &str) -> Response {
    json_not_kept(StatusCode::OK, said.to_owned())
}

// What the website's own pages are answered with: JSON that nobody keeps, since an answer here is
// the reader's own, or changes as what it was asked about does, and a copy kept by a browser or a
// proxy would be shown to somebody else or shown stale.
fn not_to_keep(status: StatusCode, sent: &Value) -> Response {
    json_not_kept(status, sent.to_string())
}

fn json_not_kept(status: StatusCode, written: String) -> Response {
    (
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        written,
    )
        .into_response()
}

// A year as an address writes one: four digits, the first not a nought. Asked more than once, it
// is read as the TypeScript site reads it, its values joined by commas, which is never a year.
fn year_asked(query: Option<&str>) -> Option<i32> {
    let asked = asked_in(query);
    let year = asked.get("year")?;
    let bytes = year.as_bytes();
    let is_a_year = bytes.len() == 4 && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit);
    is_a_year.then(|| year.parse().ok()).flatten()
}

// The tournaments the reader manages or scores that start in a year (myTournaments.feature). The
// reader's own, which is who "my" is: nothing a caller sends can name another account.
async fn my_tournaments(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, _) = request.into_parts();
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    // A year it cannot read is a request it could not understand and not a rule broken, so it has
    // no code of an operation's.
    let Some(year) = year_asked(parts.uri.query()) else {
        return Ok(not_to_keep(
            StatusCode::BAD_REQUEST,
            &json!({ "error": "YearUnreadable" }),
        ));
    };
    let tournaments = mediator
        .query(TournamentsOfAccount {
            account: reader.value().to_owned(),
            website: website_of(&parts.extensions).host().to_owned(),
            year,
        })
        .await?;
    // Whether the reader is an administrator, which the list offers a tournament's events to:
    // said once here and not of every row, since it is the reader's.
    Ok(not_to_keep(
        StatusCode::OK,
        &json!({
            "tournaments": tournaments.iter().map(listed).collect::<Vec<_>>(),
            "administrator": is_administrator(&parts.extensions),
        }),
    ))
}

// A tournament as the list holds it, by the TypeScript site's names, with a region left out where
// there is none, as JSON leaves out what is undefined, rather than said to be null.
fn listed(tournament: &TournamentOfAccount) -> Value {
    let mut said = Map::new();
    said.insert("id".into(), json!(tournament.id));
    said.insert("name".into(), json!(tournament.name));
    said.insert("starts".into(), json!(tournament.starts));
    said.insert("finishes".into(), json!(tournament.finishes));
    said.insert("address".into(), json!(tournament.address));
    said.insert("archived".into(), json!(tournament.archived));
    said.insert("country".into(), json!(tournament.country));
    if let Some(region) = &tournament.region {
        said.insert("region".into(), json!(region));
    }
    said.insert("worldRankings".into(), json!(tournament.world_rankings));
    said.insert("national".into(), json!(tournament.national));
    said.insert("international".into(), json!(tournament.international));
    said.insert("part".into(), json!(tournament.part.code()));
    Value::Object(said)
}

// The years the reader has a tournament starting in, the newest first, each once.
async fn my_tournament_years(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, _) = request.into_parts();
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let years = mediator
        .query(TournamentYearsOfAccount {
            account: reader.value().to_owned(),
            website: website_of(&parts.extensions).host().to_owned(),
        })
        .await?;
    Ok(not_to_keep(StatusCode::OK, &json!({ "years": years })))
}

// What the website's tournaments are called, for the form that creates one to suggest a name from.
// Matching what was typed to them is the form's, which has it as it is typed. Only for a reader
// signed in, since only one may create a tournament, though the names are those of the website's
// public pages.
async fn tournament_names(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, _) = request.into_parts();
    if let Err(refused) = signed_in_or_refused(&parts.extensions) {
        return Ok(refused);
    }
    let names = mediator
        .query(TournamentNamesOfWebsite {
            website: website_of(&parts.extensions).host().to_owned(),
        })
        .await?;
    Ok(not_to_keep(StatusCode::OK, &json!({ "names": names })))
}

// A question put to the help, answered with the pages most likely to answer it
// (helpSearch.feature). Open to anybody, as the help is: nothing it answers with is not on a page
// anyone can read. In the language the reader reads, and in the first language where that has
// nothing to say, as the first page of the help answers its form.
async fn search_help(
    State(mediator): State<Arc<Mediator>>,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let speaking = speaking_of(&parts.extensions);
    let answered = answer_help_question(
        said.get("query").and_then(Value::as_str),
        speaking.language.tag,
        speaking.offered.first().map(|first| first.tag),
        |tag, rules, query| mediator.query(SearchHelp { tag, rules, query }),
        help_address_of,
    )
    .await?;
    let (status, sent) = match answered {
        Ok(answers) => (
            StatusCode::OK,
            json!({
                "results": answers
                    .iter()
                    .map(|answer| json!({
                        "title": answer.title,
                        "url": answer.url,
                        "snippet": answer.snippet,
                        "score": answer.score,
                    }))
                    .collect::<Vec<_>>(),
            }),
        ),
        Err(refused) => (StatusCode::BAD_REQUEST, json!({ "error": refused.code() })),
    };
    Ok(not_to_keep(status, &sent))
}

// That the process is up and answering, for a load balancer or an uptime probe, which call it by
// an address that is no website's: the placing lets it through for that (site.rs). It reads
// nothing, the database included, so that a site whose database is down is not taken for one
// that is.
async fn health() -> Response {
    (
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        r#"{"status":"ok"}"#,
    )
        .into_response()
}

// Only what the reader is signed in to can be asked about, so nobody signed in is refused before
// anything is looked up.
fn signed_in_or_refused(extensions: &Extensions) -> Result<AccountId, Response> {
    reader_of(extensions)
        .ok_or_else(|| not_to_keep(StatusCode::UNAUTHORIZED, &json!({ "error": "NotSignedIn" })))
}

// The limits of a key changed, the key named in the body by the id the list gave it, since an id
// has a slash in it and an address has no place for one (apiKeys.feature). The body is read before
// the reader is asked, as Fastify reads it before any handler of the TypeScript site's.
async fn change_api_key_limits(
    State(mediator): State<Arc<Mediator>>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let command = ChangeApiKeyLimits::new(
        reader.value(),
        text_of(&said, "keyId"),
        number_of(&said, "perMinute"),
        number_of(&said, "perDay"),
        requested_at.moment(),
    );
    mediator.send(command).await?;
    Ok((StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response())
}
