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
//! A tournament's players and its teams are listed to its managers here too, as the website's
//! pages that manage them list them, each flag as the reader sees it, and a team's players and a
//! competition's as well; tournamentPlayerActions.feature, teamActions.feature,
//! teamPlayerActions.feature and competitionPlayerActions.feature read them so to see one changed
//! through `/api/v1`. Adding a player or a team, entering one and changing one come with the
//! features that ask them; until then they are answered as an address nothing is at.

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
use croquetscores_application::operations::competitions::players_of_competition::PlayersOfCompetition;
use croquetscores_application::operations::help::search_help::SearchHelp;
use croquetscores_application::operations::tournaments::managers_of_tournament::{
    ManagersListed, ManagersOfTournament,
};
use croquetscores_application::operations::tournaments::players_of_team::PlayersOfTeam;
use croquetscores_application::operations::tournaments::players_of_tournament::PlayersOfTournament;
use croquetscores_application::operations::tournaments::scorers_of_tournament::ScorersOfTournament;
use croquetscores_application::operations::tournaments::teams_of_tournament::TeamsOfTournament;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCount;
use croquetscores_domain::tournaments::value_objects::flags::Flags;
use croquetscores_domain::validation::Field;
use serde_json::{Value, json};

use crate::api::v1::conditional::{object, text};
use crate::assets::Assets;
use crate::errors::{Failed, not_there};
use crate::help_search::{HELP_SEARCH_API_PATH, answer_help_question};
use crate::language::speaking_of;
use crate::public::help::help_address_of;
use crate::reader::reader_of;
use crate::request_body::{number_of, said_in, text_of};
use crate::requested_at::RequestedAt;

/// The router given, with the routes of `/api/site` on it, each sending what it is asked to the
/// mediator the router holds, and each flag it lists drawn from `assets`.
pub fn register_api_site(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    let of_players = Arc::clone(&assets);
    let of_entrants = Arc::clone(&assets);
    router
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
    (
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        said.to_owned(),
    )
        .into_response()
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
    Ok((
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        sent.to_string(),
    )
        .into_response())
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
    reader_of(extensions).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            [
                (CACHE_CONTROL, "no-store"),
                (CONTENT_TYPE, "application/json; charset=utf-8"),
            ],
            r#"{"error":"NotSignedIn"}"#,
        )
            .into_response()
    })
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
