//! A tournament, a competition of it and a team of it, found by the address the tournament is at,
//! as `2026/ac/spring-open`, as the admin asks for them (`tournament_at_address.feature`): the
//! tournament as the form that changes it begins, and changed; as its page shows it; and every
//! event kept of it, for an administrator; and a competition and a team as their pages show them.
//!
//! An address the tournament had is as good as the one it has now, since the application finds a
//! tournament at either: the admin keeps the address it was opened at while a change moves it.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Extension, Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::competition_page::{
    CompetitionPage, ReadersPart,
};
use croquetscores_application::operations::tournaments::events_of_tournament::EventsOfTournament;
use croquetscores_application::operations::tournaments::team_page::TeamPage;
use croquetscores_application::operations::tournaments::tournament_page::{
    PartInTournament, TournamentPage, WhyLeftOut,
};
use croquetscores_application::operations::tournaments::tournament_to_change::{
    ChangingTournament, TournamentToChange,
};
use croquetscores_application::operations::tournaments::update_tournament::UpdateTournament;
use serde_json::{Map, Value, json};

use super::{flag_as_seen, not_to_keep, signed_in_or_refused};
use crate::assets::Assets;
use crate::errors::{Failed, not_there};
use crate::request_body::{said_in, tournament_from};
use crate::requested_at::RequestedAt;
use crate::site::website_of;

const AT: &str = "/api/site/tournaments/at/{year}/{sport}/{slug}";

/// The router given, with the routes beneath `/api/site/tournaments/at/` on it. A team's flag is
/// answered with the address of its image among `assets`, as it is seen.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub fn register_at_address(
    router: Router<Arc<Mediator>>,
    assets: Arc<Assets>,
) -> Router<Arc<Mediator>> {
    router
        .route(
            AT,
            get(tournament_to_change)
                .put(change_tournament)
                .fallback(|| async { not_there() }),
        )
        .route(
            &format!("{AT}/page"),
            get(tournament_page).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{AT}/events"),
            get(events_of_tournament).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{AT}/competitions/{{competition}}/page"),
            get(competition_page).fallback(|| async { not_there() }),
        )
        .route(
            &format!("{AT}/teams/{{team}}/page"),
            get(team_page)
                .layer(Extension(assets))
                .fallback(|| async { not_there() }),
        )
}

// The three parts of an API address that carry a tournament's address: its year, its sport and its
// slug, in the order the address names them.
type AtAddress = (String, String, String);

// The parts of a tournament's address and the slug of a competition or a team beneath it.
type BeneathAddress = (String, String, String, String);

// A tournament's address, from the parts of an API address that carry it, so that it reads as the
// admin's own address does.
fn written(year: &str, sport: &str, slug: &str) -> String {
    format!("{year}/{sport}/{slug}")
}

// What is said, with each field that has nothing in it left out, as JSON leaves out what is
// undefined, rather than said to be null.
fn said_of(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(
        fields
            .into_iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(name, value)| (name.to_owned(), value))
            .collect::<Map<String, Value>>(),
    )
}

fn changing(tournament: &ChangingTournament) -> Value {
    said_of(vec![
        ("id", json!(tournament.id)),
        ("address", json!(tournament.address)),
        ("name", json!(tournament.name)),
        ("starts", json!(tournament.starts)),
        ("finishes", json!(tournament.finishes)),
        ("format", json!(tournament.format)),
        ("hasGroups", json!(tournament.has_groups)),
        ("sport", json!(tournament.sport)),
        ("country", json!(tournament.country)),
        ("region", json!(tournament.region)),
        ("subtitle", json!(tournament.subtitle)),
        ("levelTestsDrawn", json!(tournament.level_tests_drawn)),
        ("national", json!(tournament.national)),
        ("international", json!(tournament.international)),
    ])
}

// The tournament found at an address, now or before, as the reader would change it, with where it
// is found now. Refused where they do not manage it, where it is archived, and where nothing has
// been found there.
async fn tournament_to_change(
    State(mediator): State<Arc<Mediator>>,
    Path((year, sport, slug)): Path<AtAddress>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let tournament = mediator
        .query(TournamentToChange {
            account: reader.value().to_owned(),
            address: written(&year, &sport, &slug),
            website: website_of(request.extensions()).host().to_owned(),
        })
        .await?;
    Ok(not_to_keep(StatusCode::OK, &changing(&tournament)))
}

// The tournament found at an address changed, and answered with where it is found afterwards,
// which is somewhere else when its year or its sport changed. Found at the address it was asked at
// both times, which still leads to it after it has moved. The body is read before the reader is
// asked.
async fn change_tournament(
    State(mediator): State<Arc<Mediator>>,
    Path((year, sport, slug)): Path<AtAddress>,
    requested_at: RequestedAt,
    request: Request,
) -> Result<Response, Failed> {
    let (parts, body) = request.into_parts();
    let said = said_in(&parts.headers, body).await?;
    let reader = match signed_in_or_refused(&parts.extensions) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let website = website_of(&parts.extensions).host();
    let asked = || TournamentToChange {
        account: reader.value().to_owned(),
        address: written(&year, &sport, &slug),
        website: website.to_owned(),
    };
    let before = mediator.query(asked()).await?;
    mediator
        .send(UpdateTournament::new(
            reader.value(),
            before.id,
            tournament_from(&said),
            requested_at.moment(),
        ))
        .await?;
    let after = mediator.query(asked()).await?;
    Ok(not_to_keep(
        StatusCode::OK,
        &json!({ "address": after.address }),
    ))
}

// The tournament found at an address as its page shows it to the reader, with their part in it.
// Refused where they have no part in it, where it is archived, and where nothing has been found
// there.
async fn tournament_page(
    State(mediator): State<Arc<Mediator>>,
    Path((year, sport, slug)): Path<AtAddress>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let paged = mediator
        .query(TournamentPage {
            account: reader.value().to_owned(),
            address: written(&year, &sport, &slug),
            website: website_of(request.extensions()).host().to_owned(),
        })
        .await?;
    let part = match paged.part {
        PartInTournament::Manager => "manager",
        PartInTournament::Scorer => "scorer",
        PartInTournament::RankingOfficer => "rankingOfficer",
    };
    // Each reason by a word of its own, which the Rankings tab says in the reader's language.
    let left_out: Vec<Value> = paged
        .left_out_of_world_rankings
        .iter()
        .map(|competition| {
            let why = match competition.why {
                WhyLeftOut::Handicap => "handicap",
                WhyLeftOut::DrawsAllowed => "drawsAllowed",
                WhyLeftOut::Advantage => "advantage",
                WhyLeftOut::SaidNotTo => "saidNotTo",
            };
            json!({ "id": competition.id, "name": competition.name, "why": why })
        })
        .collect();
    // A player in no team has the team left out, as every field with nothing in it is.
    let renames: Vec<Value> = paged
        .world_ranking_renames
        .iter()
        .map(|renamed| {
            said_of(vec![
                ("player", json!(renamed.player)),
                ("team", json!(renamed.team)),
                ("from", json!(renamed.from)),
                ("to", json!(renamed.to)),
                ("at", json!(renamed.at)),
            ])
        })
        .collect();
    Ok(not_to_keep(
        StatusCode::OK,
        &said_of(vec![
            ("id", json!(paged.id)),
            ("address", json!(paged.address)),
            ("name", json!(paged.name)),
            ("part", json!(part)),
            (
                "mayChangeWorldRankingNames",
                json!(paged.may_change_world_ranking_names),
            ),
            ("mayWriteToManagers", json!(paged.may_write_to_managers)),
            ("playedByTeams", json!(paged.played_by_teams)),
            ("worldRankingSport", json!(paged.world_ranking_sport)),
            ("usualMaximumHoops", json!(paged.usual_maximum_hoops)),
            ("sport", json!(paged.sport)),
            (
                "countsTowardsWorldRankings",
                json!(paged.counts_towards_world_rankings),
            ),
            ("mayDelete", json!(paged.may_delete)),
            ("leftOutOfWorldRankings", Value::Array(left_out)),
            ("worldRankingRenames", Value::Array(renames)),
        ]),
    ))
}

// Every event kept of the tournament found at an address, as an administrator reads them. Refused
// as any of the administrator's routes are, and as a tournament there is not is, whether or not it
// is archived.
async fn events_of_tournament(
    State(mediator): State<Arc<Mediator>>,
    Path((year, sport, slug)): Path<AtAddress>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let answered = mediator
        .query(EventsOfTournament {
            account: reader.value().to_owned(),
            address: written(&year, &sport, &slug),
            website: website_of(request.extensions()).host().to_owned(),
        })
        .await?;
    let events: Vec<Value> = answered
        .events
        .iter()
        .map(|event| {
            json!({
                "kind": event.kind,
                "stream": event.stream,
                "happenedAt": event.happened_at,
                "carried": event.carried,
            })
        })
        .collect();
    Ok(not_to_keep(
        StatusCode::OK,
        &json!({ "name": answered.name, "events": events }),
    ))
}

// A competition found beneath the tournament at an address, as its page shows it to the reader,
// with their part in the tournament.
async fn competition_page(
    State(mediator): State<Arc<Mediator>>,
    Path((year, sport, slug, competition)): Path<BeneathAddress>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let paged = mediator
        .query(CompetitionPage {
            account: reader.value().to_owned(),
            address: written(&year, &sport, &slug),
            website: website_of(request.extensions()).host().to_owned(),
            slug: competition,
        })
        .await?;
    let part = match paged.part {
        ReadersPart::Manager => "manager",
        ReadersPart::Scorer => "scorer",
    };
    Ok(not_to_keep(
        StatusCode::OK,
        &said_of(vec![
            ("id", json!(paged.id)),
            ("tournament", json!(paged.tournament)),
            ("name", json!(paged.name)),
            ("kind", json!(paged.kind.code())),
            ("canSetPlayers", json!(paged.can_set_players)),
            ("tournamentAddress", json!(paged.tournament_address)),
            ("slug", json!(paged.slug)),
            ("part", json!(part)),
            ("hasGames", json!(paged.has_games)),
            ("worldRankingSport", json!(paged.world_ranking_sport)),
            ("usualMaximumHoops", json!(paged.usual_maximum_hoops)),
            ("advantage", json!(paged.advantage)),
        ]),
    ))
}

// A team's page, found beneath the tournament at an address, as its manager sees it, its flag as
// it is seen: its code, the name of its country in the reader's language, and where its image is.
async fn team_page(
    State(mediator): State<Arc<Mediator>>,
    Extension(assets): Extension<Arc<Assets>>,
    Path((year, sport, slug, team)): Path<BeneathAddress>,
    request: Request,
) -> Result<Response, Failed> {
    let reader = match signed_in_or_refused(request.extensions()) {
        Ok(reader) => reader,
        Err(refused) => return Ok(refused),
    };
    let paged = mediator
        .query(TeamPage {
            account: reader.value().to_owned(),
            address: written(&year, &sport, &slug),
            website: website_of(request.extensions()).host().to_owned(),
            slug: team,
        })
        .await?;
    // Seen as the list of the tournament's teams sees it, which writes it as JSON text.
    let flag = paged
        .flag
        .as_deref()
        .and_then(|code| flag_as_seen(request.extensions(), &assets, code))
        .and_then(|seen| serde_json::from_str::<Value>(&seen).ok());
    Ok(not_to_keep(
        StatusCode::OK,
        &said_of(vec![
            ("id", json!(paged.id)),
            ("tournament", json!(paged.tournament)),
            ("name", json!(paged.name)),
            ("shortName", json!(paged.short_name)),
            ("flag", json!(flag)),
            ("tournamentAddress", json!(paged.tournament_address)),
            ("slug", json!(paged.slug)),
            ("worldRankingSport", json!(paged.world_ranking_sport)),
            ("manages", json!(paged.manages)),
        ]),
    ))
}
