//! `/api/v1`: JSON, for apps. The public API, which became v1 when everyone concerned accepted it
//! (#684): a breaking change is a new version beside it, never an edit. Its routes arrive here as
//! the features that ask them are converted (#1178).
//!
//! Every request to it is counted against the caller's allowances, a minute's and then a day's
//! (`rate_limit.rs`), an address there is nothing at included, so that asking for what is not there
//! is no way round them. The first route is the list of a year's tournaments (tournaments.rs),
//! which `day_with_no_key.feature` asks with no key to see the day's allowance used up. A
//! tournament is created at the same address (`create_tournament.rs`), changed at its own
//! (`tournament_details.rs`), archived and restored (`tournament_actions.rs`), and its competitions added (`add_competition.rs`), and moved,
//! archived and restored (`competition_actions.rs`), its scorers and managers made and taken off
//! here too, and its scorers listed (`tournament_people.rs`), its players, its teams and their players added
//! (`tournament_players.rs`, `tournament_teams.rs`), and moved, archived and restored
//! (`tournament_player_actions.rs`, `team_actions.rs`, `team_player_actions.rs`), its tests added
//! (`tournament_tests.rs`), a player corrected (`tournament_players.rs`), its teams and their
//! players listed to its managers and corrected, and a test corrected (`teams_corrected.rs`), its
//! managers' notes added, listed, opened, edited and deleted (`manager_notes.rs`), a competition
//! changed and made another kind, and what a player carries forward into it said
//! (`competition_changes.rs`), its competitions'
//! players entered (`competition_players.rs`), and moved, withdrawn, taken back and removed
//! (`competition_player_actions.rs`), and their games added and corrected (`competition_games.rs`),
//! and moved, archived, restored, withdrawn and taken back (`competition_game_actions.rs`), by
//! whoever the request is for (writer.rs).
//!
//! The count is a layer laid over every route of the API. Here each route counts as it begins
//! ([`counted`]), since what counts by a key asks the mediator who the key is, and the mediator is
//! the routes' state and not a layer's: the same order, before anything the route does, with one
//! line in each route to say so.
//!
//! What an app reads besides the tournaments: what its key may do in a tournament (permissions.rs),
//! which countries there are and the regions of each (countries.rs), which sports the site offers
//! (sports.rs), which formats a tournament may be played in (formats.rs), a tournament, its
//! competitions, its players and its teams, by its id or by where its page is (tournament.rs), one of its competitions, its games, its
//! players and its standings (competition.rs), which tournaments have been archived (archived.rs), which
//! tournaments have come into another year (`changed_year.rs`), and the players the world rankings
//! know of each sport (`world_ranking_players.rs`) with the games of each
//! (`world_ranking_player_games.rs`). What the website's admin reads besides: whether the website
//! offers Advantage Golf Croquet (`advantage_offered.rs`), and the tournaments a caller looks after,
//! their years, and the names of the website's tournaments and its competitions, for its forms to
//! suggest from (`my_tournaments.rs`, `competition_changes.rs`), which need a key or a session.

pub mod actions;
pub mod add_competition;
pub mod advantage_offered;
pub mod api_key;
pub mod archived;
pub mod changed_year;
pub mod competition;
pub mod competition_actions;
pub mod competition_changes;
pub mod competition_game_actions;
pub mod competition_games;
pub mod competition_player_actions;
pub mod competition_players;
pub mod conditional;
pub mod countries;
pub mod create_tournament;
pub mod flags;
pub mod formats;
pub mod hrefs;
pub mod manager_notes;
pub mod my_tournaments;
pub mod permissions;
pub mod places;
pub mod rate_limit;
pub mod sports;
pub mod team_actions;
pub mod team_player_actions;
pub mod teams_corrected;
pub mod tournament;
pub mod tournament_actions;
pub mod tournament_details;
pub mod tournament_people;
pub mod tournament_player_actions;
pub mod tournament_players;
pub mod tournament_teams;
pub mod tournament_tests;
pub mod tournaments;
pub mod world_ranking_player_games;
pub mod world_ranking_players;
pub mod writer;

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::extract::{FromRequestParts, RawPathParams, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, any, get, post};
use croquetscores_application::mediator::Mediator;

use crate::advantage_golf_croquet::AdvantageOffered;
use crate::assets::Assets;
use crate::errors::{api_error, not_there};
use actions::Action;
use competition_game_actions::GameAction;
use competition_player_actions::CompetitionPlayerAction;
use rate_limit::{Allowances, Asks, Counted, counted};

/// Where the API is.
pub const API_V1_PATH: &str = "/api/v1";

// What the wildcard calls the rest of an address nothing is at, which is not an id.
const REST: &str = "rest";

/// The router given, with the routes of `/api/v1` on it, each counted against `allowances` and
/// sending what it is asked to the mediator the router holds. A competition or a test made
/// Advantage is refused where `advantage` says it is not offered.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_api_v1(
    router: Router<Arc<Mediator>>,
    allowances: Arc<Allowances>,
    advantage: AdvantageOffered,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    let api = Router::new()
        .merge(read_routes())
        .merge(tournament_change_routes())
        .merge(competition_change_routes())
        // An address nothing is at, under the API, whatever is asked of it: counted as any other
        // request is, and answered in the API's shape (errors.rs). The API's own address with
        // nothing after it is not one of these: the wildcard needs a slash to match.
        .route(&format!("{API_V1_PATH}/"), any(nothing_here))
        .route(&format!("{API_V1_PATH}/{{*{REST}}}"), any(nothing_here))
        .layer(Extension(allowances))
        .layer(Extension(advantage))
        .layer(Extension(assets));
    router.merge(api)
}

// The routes that read, which every caller may ask and whose answers carry no change, kept apart
// from the routes that change something so that the two can be read side by side.
fn read_routes() -> Router<Arc<Mediator>> {
    Router::new()
        .route(
            &format!("{API_V1_PATH}/tournaments"),
            counted_only_by(
                get(tournaments::tournaments).post(create_tournament::create_tournament),
            ),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/permissions"),
            counted_only_by(get(permissions::permissions)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/changed-year"),
            counted_only_by(get(changed_year::changed_year)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/archived"),
            counted_only_by(get(archived::archived)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}"),
            counted_only_by(
                get(tournament::tournament).patch(tournament_details::change_tournament),
            ),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/at/{{year}}/{{sport}}/{{slug}}"),
            counted_only_by(get(tournament::tournament_at)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}"),
            counted_only_by(get(competition::competition)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/standings"),
            counted_only_by(get(competition::standings)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/formats"),
            counted_only_by(get(formats::formats)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/sports"),
            counted_only_by(get(sports::sports)),
        )
        .route(
            &format!("{API_V1_PATH}/ac/world-ranking-players"),
            counted_only_by(get(world_ranking_players::association_croquet)),
        )
        .route(
            &format!("{API_V1_PATH}/gc/world-ranking-players"),
            counted_only_by(get(world_ranking_players::golf_croquet)),
        )
        .route(
            &format!("{API_V1_PATH}/ac/world-ranking-players/{{id}}/games"),
            counted_only_by(get(world_ranking_player_games::association_croquet)),
        )
        .route(
            &format!("{API_V1_PATH}/gc/world-ranking-players/{{id}}/games"),
            counted_only_by(get(world_ranking_player_games::golf_croquet)),
        )
        .route(
            &format!("{API_V1_PATH}/countries"),
            counted_only_by(get(countries::countries)),
        )
        .route(
            &format!("{API_V1_PATH}/advantage-golf-croquet"),
            counted_only_by(get(advantage_offered::advantage_offered)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/names"),
            counted_only_by(get(my_tournaments::tournament_names)),
        )
        .route(
            &format!("{API_V1_PATH}/my/tournaments"),
            counted_only_by(get(my_tournaments::my_tournaments)),
        )
        .route(
            &format!("{API_V1_PATH}/my/tournament-years"),
            counted_only_by(get(my_tournaments::my_tournament_years)),
        )
}

// The routes that change a tournament, its people, its players, its notes, its tests and its
// teams, and the reads of its scorers, its notes, its teams and a team's players, which are at the
// addresses that change them and are answered to its managers alone, as `writer.rs` judges a
// change; and the names of the website's competitions, which the dialog that adds one asks.
fn tournament_change_routes() -> Router<Arc<Mediator>> {
    Router::new()
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/scorers"),
            counted_only_by(get(tournament_people::scorers).post(tournament_people::scorer_made)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/scorers/{{account}}/remove"),
            counted_only_by(post(tournament_people::scorer_taken_off)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/managers"),
            counted_only_by(post(tournament_people::manager_made)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/managers/{{account}}/remove"),
            counted_only_by(post(tournament_people::manager_taken_off)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/players"),
            counted_only_by(post(tournament_players::add_player)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/archive"),
            counted_only_by(post(tournament_actions::archive)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/restore"),
            counted_only_by(post(tournament_actions::restore)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions"),
            counted_only_by(post(add_competition::add_competition)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/notes"),
            counted_only_by(get(manager_notes::notes).post(manager_notes::add_note)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/notes/{{note}}"),
            counted_only_by(get(manager_notes::note)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/notes/{{note}}/edit"),
            counted_only_by(post(manager_notes::edit_note)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/notes/{{note}}/delete"),
            counted_only_by(post(manager_notes::delete_note)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/tests"),
            counted_only_by(post(tournament_tests::add_test)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/tests/{{test}}/correct"),
            counted_only_by(post(teams_corrected::correct_test)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams"),
            counted_only_by(get(teams_corrected::teams).post(tournament_teams::add_team)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams/{{team}}/correct"),
            counted_only_by(post(teams_corrected::correct_team)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams/{{team}}/players"),
            counted_only_by(
                get(teams_corrected::team_players).post(tournament_teams::add_team_player),
            ),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams/{{team}}/players/{{player}}/correct"),
            counted_only_by(post(teams_corrected::correct_team_player)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/players/{{player}}/correct"),
            counted_only_by(post(tournament_players::correct_player)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competition-names"),
            counted_only_by(get(competition_changes::competition_names)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/change"),
            counted_only_by(post(competition_changes::change_competition)),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/kind"),
            counted_only_by(post(competition_changes::change_competition_kind)),
        )
        .route(
            &format!(
                "{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/players/{{player}}/carry-forward"
            ),
            counted_only_by(post(competition_changes::change_carry_forward)),
        )
}

// The routes that change a competition, its players and its games, and the actions on a
// tournament's players, teams and teams' players.
fn competition_change_routes() -> Router<Arc<Mediator>> {
    Router::new()
        .merge(at_each_action(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}"),
            competition_actions::doing,
        ))
        .merge(at_each_action(
            &format!("{API_V1_PATH}/tournaments/{{id}}/players/{{player}}"),
            tournament_player_actions::doing,
        ))
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/move"),
            counted_only_by(competition_actions::moving_to_a_place()),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/players/{{player}}/move"),
            counted_only_by(tournament_player_actions::moving_to_a_place()),
        )
        .merge(at_each_action(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams/{{team}}"),
            team_actions::doing,
        ))
        .merge(at_each_action(
            &format!("{API_V1_PATH}/tournaments/{{id}}/teams/{{team}}/players/{{player}}"),
            team_player_actions::doing,
        ))
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/players"),
            counted_only_by(
                get(competition::players).post(competition_players::enter_player),
            ),
        )
        .route(
            &format!("{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/games"),
            counted_only_by(get(competition::games).post(competition_games::add_game)),
        )
        .route(
            &format!(
                "{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/games/{{game}}/correct"
            ),
            counted_only_by(post(competition_games::correct_game)),
        )
        .merge(CompetitionPlayerAction::ALL.into_iter().fold(
            Router::new(),
            |routes, (action, segment)| {
                routes.route(
                    &format!(
                        "{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/players/{{player}}/{segment}"
                    ),
                    counted_only_by(competition_player_actions::doing(action)),
                )
            },
        ))
        .merge(
            GameAction::ALL
                .into_iter()
                .fold(Router::new(), |routes, (action, segment)| {
                    routes.route(
                        &format!(
                            "{API_V1_PATH}/tournaments/{{id}}/competitions/{{competition}}/games/{{game}}/{segment}"
                        ),
                        counted_only_by(competition_game_actions::doing(action)),
                    )
                }),
        )
}

// The routes beneath `address` at which each of the four actions is done, each counted.
fn at_each_action(
    address: &str,
    doing: fn(Action) -> MethodRouter<Arc<Mediator>>,
) -> Router<Arc<Mediator>> {
    Action::ALL
        .into_iter()
        .fold(Router::new(), |routes, (action, segment)| {
            routes.route(
                &format!("{address}/{segment}"),
                counted_only_by(doing(action)),
            )
        })
}

// A route that answers only the methods it was made with, and answers the rest as an address
// nothing is at, counted: a method an address does not take says nothing to an app that "not
// found" does not.
fn counted_only_by(route: MethodRouter<Arc<Mediator>>) -> MethodRouter<Arc<Mediator>> {
    route.fallback(nothing_here)
}

async fn nothing_here(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    match counted(&mediator, &allowances, &parts, Asks::Read).await {
        Ok(Counted { headers, .. }) => with_headers(not_there(), &headers),
        Err(refused) => refused,
    }
}

/// The request with `parts` counted, as [`counted`] counts it, and then refused as an address
/// nothing is at where one of the ids in it has a slash in it. Every id in an address is one
/// segment, so that the id a route builds from it is the one asked for: an encoded slash read as
/// part of an id would make "a%2Fb" the id "tournament/a/b". It is counted first, so that asking
/// for such an address is no way round the allowance. The rest of an address nothing is at is
/// not an id, and is not looked at.
///
/// # Errors
///
/// As counting does, and 404 `Route.NotFound` with what the count says of the allowance where an
/// id has a slash in it.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` says.
pub async fn admitted(
    mediator: &Mediator,
    allowances: &Allowances,
    parts: &mut Parts,
    asks: Asks,
) -> Result<Counted, Response> {
    let admitted = counted(mediator, allowances, parts, asks).await?;
    // Ids that could not be read are left to the route, which answers them as axum does.
    if let Ok(ids) = RawPathParams::from_request_parts(parts, &()).await
        && ids
            .iter()
            .any(|(name, id)| name != REST && id.contains('/'))
    {
        return Err(with_headers(not_there(), &admitted.headers));
    }
    Ok(admitted)
}

/// `response`, with `headers` laid on it: what the count says of the allowance, which every answer
/// the API gives carries, whatever the route answered.
#[must_use]
pub fn with_headers(mut response: Response, headers: &HeaderMap) -> Response {
    for (name, value) in headers {
        response.headers_mut().insert(name, value.clone());
    }
    response
}

/// A header's value read a byte to a character, so that one that is not text is still read
/// rather than taken for none.
#[must_use]
pub fn read_as_node_does(value: &HeaderValue) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| char::from(*byte))
        .collect()
}

/// An error in the API's one shape (errors.feature), answered with `status`. Kept by nobody, the
/// caller included: an error is for the one who asked, now.
#[must_use]
pub fn refusal(status: StatusCode, code: &str, message: &str, field: Option<&str>) -> Response {
    (
        status,
        [
            (CACHE_CONTROL, "no-store"),
            (CONTENT_TYPE, "application/json; charset=utf-8"),
        ],
        api_error(code, message, field).to_string(),
    )
        .into_response()
}
