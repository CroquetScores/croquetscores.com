//! `/api/site`: JSON, for the website's own pages, and not for apps, which have an API of their
//! own. Its routes arrive here as the features that ask them are converted (#1178).
//!
//! The first is the one errors.feature sends a body it cannot read to, changing a key's limits.
//! It is brought whole, with the operation it sends, rather than as an address that only reads a
//! body. Its own feature, `api_keys.feature`, comes with the pages that make keys.
//!
//! The second is the health check, which `unknown_host.feature` asks from an address that is no
//! website's. The third is the question put to the help, which the panel at the top of the help
//! asks as it is typed (`help_search.feature`).
//!
//! A tournament's managers are listed to its managers here, as the website's page that manages
//! them lists them; `tournament_people.feature` reads them so to see a change made through
//! `/api/v1`. Only the list is here: making and taking one off is at `/api/v1` alone, and asking
//! anything else of this address is answered as an address nothing is at. They stay here, and are
//! not listed through `/api/v1` as the scorers are, since an administrator and a world ranking
//! officer are told the managers' email addresses, which a key would carry out of the site.
//!
//! What the admin's first page asks, the tournaments the reader looks after, their years and the
//! names of the website's tournaments, is asked of `/api/v1` (`my_tournaments.rs`). A tournament,
//! a competition and a team found by the tournament's address are in `at_address`; a tournament's
//! players, as its manager adds several at once and pairs them, and the name the world rankings
//! know one by, in `players`; the name the world rankings know a team's player by in `teams`; and
//! its competitions, their players and their games, as its managers and scorers list them, in
//! `competitions`. Its notes, its teams and their players, and correcting a player, a team, a
//! team's player, a test and a competition, are kept through `/api/v1` alone. What an administrator
//! reads and sets, the keys, the log, the tournaments in unlisted countries, the roles and database
//! access, is in `administrator`, and the import of the world rankings' players, which is answered
//! as it goes, in `world_ranking_import`. Asking for emergency access, which any reader signed in
//! may, is in `emergency_access`.
//!
//! A tournament's players are listed to its managers here too, as the website's page that manages
//! them lists them, each flag as the reader sees it; `tournament_player_actions.feature` reads them
//! so to see one moved, archived or restored through `/api/v1`.
//!
//! What the player dialogs offer as a manager types, the world ranking players a name may be and
//! what players already added represent, and the flags a player can fly, are in `offered`.

mod administrator;
mod at_address;
mod competitions;
mod emergency_access;
mod offered;
mod players;
mod teams;
mod world_ranking_import;

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Extensions, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::accounts::api_keys::change_api_key_limits::ChangeApiKeyLimits;
use croquetscores_application::operations::help::search_help::SearchHelp;
use croquetscores_application::operations::tournaments::its_people::managers_of_tournament::{
    ManagersListed, ManagersOfTournament,
};
use croquetscores_application::operations::tournaments::its_players::players_of_tournament::PlayersOfTournament;
use croquetscores_application::ports::database::database_access::DatabaseAccess;
use croquetscores_domain::accounts::account::AccountId;
use serde_json::{Value, json};
use url::form_urlencoded;

use crate::api::v1::conditional::{object, text};
use crate::api::v1::reference::flags::flag_as_seen;
use crate::help::search::{HELP_SEARCH_API_PATH, answer_help_question};
use crate::languages::page_words::speaking_of;
use crate::public::site_pages::help::help_address_of;
use crate::readers::reader::reader_of;
use crate::requests::body::{number_of, said_in, text_of};
use crate::requests::requested_at::RequestedAt;
use crate::serving::assets::Assets;
use crate::serving::errors::{Failed, not_there};
use administrator::register_administrator;
use at_address::register_at_address;
use competitions::register_competitions;
use emergency_access::register_emergency_access;
use offered::register_offered;
use players::register_players;
use teams::register_teams;
use world_ranking_import::register_world_ranking_import;

/// The router given, with the routes of `/api/site` on it, each sending what it is asked to the
/// mediator the router holds. A flag is answered with where its image is among `assets`, and an
/// administrator reads and sets the switch for database access `access`.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_api_site(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
    access: &Arc<dyn DatabaseAccess>,
) -> Router<Arc<Mediator>> {
    let router = register_players(register_teams(router));
    let router = register_administrator(router, access);
    let router = register_emergency_access(register_world_ranking_import(router));
    let router = register_competitions(router, Arc::clone(&assets));
    let router = register_offered(router, Arc::clone(&assets));
    let of_players = Arc::clone(&assets);
    register_at_address(router, assets)
        .route("/api/site/health", get(health))
        .route("/api/site/api-keys/limits", post(change_api_key_limits))
        .route(HELP_SEARCH_API_PATH, post(search_help))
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
}

// A tournament's managers, as its manager lists them, and whether the reader may change them,
// in the order the admin reads them. An email address is written only where the application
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

// A tournament's players, as its manager lists them, in the order the admin reads them, which puts
// the flag last, and each of the rest that may be nothing, the world ranking player they are tied
// to among them, only where it is something.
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
                ("worldRankingPlayerId", &player.world_ranking_player_id),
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

// What is answered for a change that has nothing to say: no body, and nothing to keep.
fn done() -> Response {
    (StatusCode::NO_CONTENT, [(CACHE_CONTROL, "no-store")]).into_response()
}

// The body, read before the reader is asked, and the account the reader is signed in to, or
// the answer that refuses them.
async fn said_by(request: Request) -> Result<Result<(Value, String), Response>, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    Ok(signed_in_or_refused(&parts.extensions).map(|reader| (said, reader.value().to_owned())))
}

// What the address asks under `name`, where it asks it once. Asked more than once, it is a list,
// which is no text and so asks for nothing.
fn asked_once(query: Option<&str>, name: &str) -> Option<String> {
    let mut asked = form_urlencoded::parse(query.unwrap_or_default().as_bytes())
        .filter(|(field, _)| field == name)
        .map(|(_, value)| value.into_owned());
    let first = asked.next()?;
    asked.next().is_none().then_some(first)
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

// A question put to the help, answered with the pages most likely to answer it
// (help_search.feature). Open to anybody, as the help is: nothing it answers with is not on a page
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
// has a slash in it and an address has no place for one (api_keys.feature). The body is read before
// the reader is asked.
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
