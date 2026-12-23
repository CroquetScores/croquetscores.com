//! `GET /api/v1/tournaments/{tournament}/competitions/{competition}`: a competition of a
//! tournament, for apps (competition.feature). It follows the conventions of the others
//! (`tournaments/in_year.rs`): the tournament and the competition are named by the part of their
//! ids after their kind, and an answer says whether it has changed, by its mark or by its date.
//!
//! Its games (games.feature), its players (players.feature) and its standings (standings.feature)
//! are answered at `.../games`, `.../players` and `.../standings` by the same steps
//! ([`answering`]). Entering a player at `.../players` is `competition_players.rs`.

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::http::header::VARY;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::query::Query;
use croquetscores_application::operations::competitions::games_of_competition::GamesOfCompetition as GamesAsListed;
use croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::{
    CompetitionOfTournamentForApps, CompetitionToTell,
};
use croquetscores_application::operations::tournaments::for_apps::games_for_apps::{
    GameForApps, GamesForApps, GamesOfCompetition, GamesToTell,
};
use croquetscores_application::operations::tournaments::its_competitions::games_to_tell::{
    SideOfGameToTell, WhoPlayed,
};
use croquetscores_application::operations::tournaments::for_apps::players_for_apps::{
    PlayerForApps, PlayersForApps, PlayersToTell,
};
use croquetscores_application::operations::tournaments::for_apps::standings_for_apps::{
    StandingForApps, StandingsForApps, StandingsToTell,
};
use croquetscores_application::operations::tournaments::itself::tournament_contents::CompetitionHead;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;

use crate::api::v1::api_key::refuse_key;
use crate::api::v1::conditional::{
    marked, object, or_null, send_conditionally, send_conditionally_by_date, text,
};
use crate::api::v1::hrefs::{competition_href, games_href, players_href, standings_href, uri_of};
use crate::api::v1::rate_limit::{Allowances, Asks, Counted};
use crate::api::v1::writer::writer_of;
use crate::api::v1::{admitted, refusal, with_headers};
use crate::readers::reader::reader_of;
use crate::serving::errors::Failed;
use crate::serving::site::website_of;

/// The tournament and the competition an address names, each by the part of its id after its kind.
#[derive(Debug)]
pub struct Named {
    /// The part of the tournament's id after `tournament/`.
    pub tournament: String,
    /// The part of the competition's id after `competition/`.
    pub competition: String,
}

/// What is asked of the application for a read of a competition: the website, by its host, the
/// tournament and the competition, each as its id is written.
#[derive(Debug)]
pub struct Asking {
    /// The website being read, by its host.
    pub website: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The competition, as its id is written.
    pub competition: String,
}

// What the application's refusal of a read of a competition is, said as the API says it, by what
// follows the operation's name in its code.
fn refused_as(refused: &str) -> Option<Response> {
    let (status, code, message) = match refused {
        "NoSuchTournament" => (
            StatusCode::NOT_FOUND,
            "Tournament.NotFound",
            "There is no such tournament.",
        ),
        "NoSuchCompetition" => (
            StatusCode::NOT_FOUND,
            "Competition.NotFound",
            "There is no such competition.",
        ),
        "NoStandings" => (
            StatusCode::NOT_FOUND,
            "Competition.HasNoStandings",
            "A knockout and a test have no standings.",
        ),
        _ => return None,
    };
    Some(refusal(status, code, message, None))
}

/// The fields every read of a competition begins with, in a fixed order, so that a mark made of
/// them is the one apps have been given.
#[must_use]
pub fn head_of(head: &CompetitionHead, named: &Named) -> Vec<(&'static str, String)> {
    vec![
        ("id", text(&head.id)),
        ("name", text(&head.name)),
        ("kind", text(&head.kind)),
        (
            "href",
            text(&competition_href(&named.tournament, &named.competition)),
        ),
        ("changedAt", text(&head.changed_at.to_iso_string())),
    ]
}

/// A read of a competition, by the same steps for each of the three: the request counted and its
/// ids found one segment each, a key that was sent and does not work refused and having none not, a
/// key made for another tournament refused, then the query `asked` makes sent and what it read said
/// by `said`, answered not modified by its mark or by the date the competition last changed.
/// `operation` is the name the application's refusals of it begin with.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn answering<Q: Query>(
    mediator: &Mediator,
    allowances: &Allowances,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
    operation: &str,
    asked: impl FnOnce(Asking) -> Q,
    said: impl FnOnce(&Q::Answer, &Named) -> (String, ReadOnlyDate),
) -> Response {
    answering_as(
        mediator,
        allowances,
        ids,
        request,
        operation,
        asked,
        false,
        async |read: Q::Answer, named: Named, _| Ok(said(&read, &named)),
    )
    .await
}

/// A read of a competition as [`answering`] makes it, but with what was read said by `said` once
/// it has asked something more of the application, and given the account the caller could change
/// the tournament as, where there is one, as a change would find it (`writer_of`). What `said`
/// answers in place of the read, where it fails, is answered as it is.
///
/// Where `by_caller` says what is said may depend on who asks, the answer says it differs by the
/// key and the session, and a caller who sent either is answered not modified by its mark alone:
/// the date says only when the competition changed, and a key made, or a scorer named, since an
/// app's copy was made would otherwise be answered not modified with that copy.
///
/// # Panics
///
/// As [`answering`] does.
#[expect(
    clippy::too_many_arguments,
    reason = "each is a thing the read is told, as `answering` takes them"
)]
pub async fn answering_as<Q: Query>(
    mediator: &Mediator,
    allowances: &Allowances,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
    operation: &str,
    asked: impl FnOnce(Asking) -> Q,
    by_caller: bool,
    said: impl AsyncFnOnce(Q::Answer, Named, Option<String>) -> Result<(String, ReadOnlyDate), Response>,
) -> Response {
    let (mut parts, _) = request.into_parts();
    let Counted { caller, headers } =
        match admitted(mediator, allowances, &mut parts, Asks::Read).await {
            Ok(admitted) => admitted,
            Err(refused) => return refused,
        };
    // An address whose ids could not be read is answered as axum answers one, once it is counted.
    let (tournament, competition) = match ids {
        Ok(Path(ids)) => ids,
        Err(rejection) => return with_headers(rejection.into_response(), &headers),
    };
    if caller.carried_key && caller.key.is_none() {
        return with_headers(refuse_key(true), &headers);
    }
    let named = Named {
        tournament,
        competition,
    };
    let tournament = format!("tournament/{}", named.tournament);
    // A key made for one tournament reads that one and no other.
    if caller
        .key
        .as_ref()
        .and_then(|key| key.tournament.as_deref())
        .is_some_and(|limited_to| limited_to != tournament)
    {
        return with_headers(
            refusal(
                StatusCode::FORBIDDEN,
                "ApiKey.LimitedToAnotherTournament",
                "The API key was made for another tournament.",
                None,
            ),
            &headers,
        );
    }
    // A read is answered to whoever asks, so a caller who could not change the tournament is not
    // refused here but only told less.
    let writer = writer_of(&caller, &parts.extensions, Some(&tournament)).ok();
    let known = caller.key.is_some() || reader_of(&parts.extensions).is_some();
    let read = mediator
        .query(asked(Asking {
            website: website_of(&parts.extensions).host().to_owned(),
            tournament,
            competition: format!("competition/{}", named.competition),
        }))
        .await;
    let answer = match read {
        Ok(read) => match said(read, named, writer).await {
            Ok((written, changed_at)) if by_caller => {
                let mut answered = if known {
                    send_conditionally(&parts.headers, written, Some(changed_at))
                } else {
                    send_conditionally_by_date(&parts.headers, written, changed_at)
                };
                answered
                    .headers_mut()
                    .insert(VARY, HeaderValue::from_static("Authorization, Cookie"));
                answered
            }
            Ok((written, changed_at)) => {
                send_conditionally_by_date(&parts.headers, written, changed_at)
            }
            Err(answer) => answer,
        },
        Err(failure) => {
            let refused = failure
                .downcast_ref::<Refused>()
                .map(Refused::code)
                .and_then(|code| code.strip_prefix(operation)?.strip_prefix('.'))
                .and_then(refused_as);
            refused.unwrap_or_else(|| Failed(failure).into_response())
        }
    };
    with_headers(answer, &headers)
}

/// The competition the address names.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn competition(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    answering(
        &mediator,
        &allowances,
        ids,
        request,
        "CompetitionOfTournamentForApps",
        |asking| CompetitionOfTournamentForApps {
            website: asking.website,
            tournament: asking.tournament,
            competition: asking.competition,
        },
        competition_said,
    )
    .await
}

// The competition as the API says it: where the site shows it, the rounds a block is played in,
// and where the API tells of its games, which every competition has, of its players, which a test
// has none of since they are its teams', and of its standings, which only a block and a Swiss
// have, so that a competition that has none says none. The rounds are said here and not in the
// head, which the games, the players and the standings begin with too, since they are what the
// competition is played as and not which competition it is.
fn competition_said(read: &CompetitionToTell, named: &Named) -> (String, ReadOnlyDate) {
    let mut fields = head_of(&read.competition, named);
    fields.push(("uri", text(&uri_of(&read.address))));
    if read.competition.kind == "block"
        && let Some(rounds) = read.rounds
    {
        fields.push(("rounds", rounds.to_string()));
    }
    fields.push((
        "games",
        text(&games_href(&named.tournament, &named.competition)),
    ));
    if read.competition.kind != "test" {
        fields.push((
            "players",
            text(&players_href(&named.tournament, &named.competition)),
        ));
    }
    if matches!(read.competition.kind.as_str(), "block" | "swiss") {
        fields.push((
            "standings",
            text(&standings_href(&named.tournament, &named.competition)),
        ));
    }
    (object(&fields), read.competition.changed_at)
}

/// The games of the competition the address names: every one of a block, a Swiss or a knockout in
/// the order they were added, and a test's under the match each is in.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn games(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    answering_as(
        &mediator,
        &allowances,
        ids,
        request,
        "GamesForApps",
        |asking| GamesForApps {
            website: asking.website,
            tournament: asking.tournament,
            competition: asking.competition,
        },
        true,
        async |read: GamesToTell, named: Named, writer: Option<String>| {
            let changeable = players_changeable(&mediator, writer, &named).await?;
            Ok(games_said(&read, &named, changeable.as_ref()))
        },
    )
    .await
}

// Whether each game's players can be changed, by the game's id, as the competition says to the
// tournament's managers and scorers when they list its games. Nothing for a caller who could not
// correct a game: one who could change nothing, and one the listing refuses because they neither
// manage nor score the tournament. Any other failure is the read's, and answered as one.
async fn players_changeable(
    mediator: &Mediator,
    writer: Option<String>,
    named: &Named,
) -> Result<Option<HashMap<String, bool>>, Response> {
    let Some(account) = writer else {
        return Ok(None);
    };
    let listed = mediator
        .query(GamesAsListed {
            account,
            tournament: format!("tournament/{}", named.tournament),
            competition: format!("competition/{}", named.competition),
        })
        .await;
    match listed {
        Ok(games) => Ok(Some(
            games
                .into_iter()
                .map(|game| (game.id, game.players_changeable))
                .collect(),
        )),
        Err(failure) if failure.downcast_ref::<Refused>().is_some() => Ok(None),
        Err(failure) => Err(Failed(failure).into_response()),
    }
}

// The games as the API says them: the competition first, then its games, or a test's matches, each
// with a mark of itself, and with whether its players can be changed where `changeable` says.
fn games_said(
    read: &GamesToTell,
    named: &Named,
    changeable: Option<&HashMap<String, bool>>,
) -> (String, ReadOnlyDate) {
    let competition = object(&head_of(&read.competition, named));
    let game = |each: &GameForApps| game_of(each, changeable);
    let fields = match &read.games {
        GamesOfCompetition::Games(games) => {
            vec![("competition", competition), ("games", list(games, game))]
        }
        GamesOfCompetition::Matches(matches) => vec![
            ("competition", competition),
            (
                "matches",
                list(matches, |each| {
                    marked(&[
                        ("players", list(&each.players, player_of)),
                        ("games", list(&each.games, game)),
                    ])
                }),
            ),
        ],
    };
    (object(&fields), read.competition.changed_at)
}

// Each of `items` as `each` writes it, as a JSON array.
fn list<T>(items: &[T], each: impl Fn(&T) -> String) -> String {
    let written: Vec<String> = items.iter().map(each).collect();
    format!("[{}]", written.join(","))
}

// A game, in a fixed order, with a mark of itself. Whether its players can be changed comes last,
// and only where `changeable` says it, so that a caller told nothing of it is answered as before.
// A game the listing did not name, read between the two, is told nothing of it either.
fn game_of(game: &GameForApps, changeable: Option<&HashMap<String, bool>>) -> String {
    let mut fields = vec![
        ("id", text(&game.id)),
        ("winner", side_of(&game.winner)),
        ("loser", side_of(&game.loser)),
        ("drawn", game.drawn.to_string()),
        ("withdrawn", game.withdrawn.to_string()),
        ("round", or_null(game.round.map(|round| round.to_string()))),
        ("changedAt", text(&game.changed_at.to_iso_string())),
    ];
    if let Some(can) = changeable.and_then(|changeable| changeable.get(&game.id)) {
        fields.push(("playersChangeable", can.to_string()));
    }
    marked(&fields)
}

// One side of a game: the player, and their score as it was typed.
fn side_of(side: &SideOfGameToTell) -> String {
    object(&[
        ("playerId", text(&side.player_id)),
        ("name", text(&side.name)),
        ("score", text(&side.score)),
    ])
}

// One of the two players of a test's match.
fn player_of(player: &WhoPlayed) -> String {
    object(&[
        ("playerId", text(&player.player_id)),
        ("name", text(&player.name)),
    ])
}

/// The players and byes of the competition the address names, in its order, each with their place.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn players(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    answering(
        &mediator,
        &allowances,
        ids,
        request,
        "PlayersForApps",
        |asking| PlayersForApps {
            website: asking.website,
            tournament: asking.tournament,
            competition: asking.competition,
        },
        players_said,
    )
    .await
}

// The players as the API says them: the competition first, then each player and bye, in the
// competition's order, with a mark of itself.
fn players_said(read: &PlayersToTell, named: &Named) -> (String, ReadOnlyDate) {
    let fields = vec![
        ("competition", object(&head_of(&read.competition, named))),
        ("players", list(&read.players, entry_of)),
    ];
    (object(&fields), read.competition.changed_at)
}

// One player or bye, in a fixed order. A bye is nobody, so it names no tournament player and has
// no name, and it says its order, which is what names it to the actions on a competition's
// players, every bye having the same id.
fn entry_of(player: &PlayerForApps) -> String {
    marked(&[
        ("place", player.place.to_string()),
        ("id", text(&player.id)),
        ("bye", player.bye.to_string()),
        (
            "tournamentPlayerId",
            or_null(player.tournament_player_id.as_deref().map(text)),
        ),
        ("name", or_null(player.name.as_deref().map(text))),
        ("withdrawn", player.withdrawn.to_string()),
        ("order", player.order.to_string()),
    ])
}

/// The standings of the block or the Swiss the address names, best first: a knockout and a test
/// have none, and are answered so.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn standings(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    answering(
        &mediator,
        &allowances,
        ids,
        request,
        "StandingsForApps",
        |asking| StandingsForApps {
            website: asking.website,
            tournament: asking.tournament,
            competition: asking.competition,
        },
        standings_said,
    )
    .await
}

// The standings as the API says them: the competition first, then each player's standing, with a
// mark of itself.
fn standings_said(read: &StandingsToTell, named: &Named) -> (String, ReadOnlyDate) {
    let fields = vec![
        ("competition", object(&head_of(&read.competition, named))),
        ("standings", list(&read.standings, standing_of)),
    ];
    (object(&fields), read.competition.changed_at)
}

// One player's standing, in a fixed order. Only a block has matches lost, games won and net
// games, and a Swiss says nothing of them rather than nothing for them.
fn standing_of(standing: &StandingForApps) -> String {
    let mut fields = vec![
        ("playerId", text(&standing.player_id)),
        ("name", text(&standing.name)),
        ("withdrawn", standing.withdrawn.to_string()),
        ("played", standing.played.to_string()),
        ("won", standing.won.to_string()),
    ];
    for (name, value) in [
        ("lost", standing.lost),
        ("gamesWon", standing.games_won),
        ("netGames", standing.net_games),
    ] {
        if let Some(value) = value {
            fields.push((name, value.to_string()));
        }
    }
    fields.push(("netHoops", standing.net_hoops.to_string()));
    fields.push((
        "position",
        or_null(standing.position.map(|position| position.to_string())),
    ));
    fields.push(("shared", standing.shared.to_string()));
    // Last, so that what is said of every field before it is as it was. Left out of a Swiss's
    // line, as `lost` is, rather than said as null: a Swiss has no grid for it to be a row of.
    if let Some(display_order) = standing.display_order {
        fields.push(("displayOrder", display_order.to_string()));
    }
    marked(&fields)
}
