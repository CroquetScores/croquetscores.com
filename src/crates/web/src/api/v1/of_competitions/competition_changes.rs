//! A competition changed, made another kind, and what a player carries forward into it said; and
//! the names the website's competitions go by, for the dialog that adds one to suggest from
//! (`competition_changes.feature`): `POST
//! /api/v1/tournaments/{id}/competitions/{competition}/change`, `.../kind`,
//! `.../players/{player}/carry-forward`, and `GET /api/v1/tournaments/{id}/competition-names`. A
//! tournament, a competition and a player are named in the address by the part of their ids after
//! the slash.
//!
//! Each was at `/api/site`, where a key did not stand in for the session, and is only here now. A
//! change is asked for as every change is, and who may make it is the tournament's to decide. The
//! names are the website's and no tournament's own, so any caller known by a key or a session is
//! answered them, and they are counted as a list a form chooses from.
//!
//! A competition changed to Advantage where the website does not offer Advantage Golf Croquet is
//! refused before it is changed, and one already Advantage may still be changed (advantage.feature),
//! as a test is (`teams_corrected.rs`).

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, Request, State};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForward;
use croquetscores_application::operations::tournaments::its_competitions::add_block::BlockRequest;
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::SwissRequest;
use croquetscores_application::operations::tournaments::its_competitions::change_competition_kind::{
    ChangeCompetitionKind, KindRequest, KnockoutShapeRequest,
};
use croquetscores_application::operations::tournaments::websites::competition_names_of_website::CompetitionNamesOfWebsite;
use croquetscores_application::operations::tournaments::its_competitions::update_block::UpdateBlock;
use croquetscores_application::operations::tournaments::its_competitions::update_knockout::UpdateKnockout;
use croquetscores_application::operations::tournaments::its_competitions::update_swiss::UpdateSwiss;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::validation::Field;

use crate::api::v1::conditional::{object, text};
use crate::api::v1::of_competitions::add_competition::not_offered;
use crate::api::v1::rate_limit::{Allowances, Asks};
use crate::api::v1::with_headers;
use crate::api::v1::writer::{Asked, asked_to_change, asked_to_read_as, changed, read_for};
use crate::requests::body::{count_of, number_of, numbers_of, optional_text_of, rules_of, text_of};
use crate::requests::requested_at::RequestedAt;
use crate::serving::advantage_golf_croquet::{AdvantageOffered, makes_advantage_not_offered};
use crate::serving::errors::Failed;
use crate::serving::site::website_of;

/// What the website's competitions are called, for the dialog to suggest a name from, less those
/// the tournament has already. Matching what was typed to them is the dialog's, which has it as it
/// is typed.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` says.
pub async fn competition_names(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    id: Result<Path<String>, PathRejection>,
    request: Request,
) -> Response {
    let website = website_of(request.extensions()).host().to_owned();
    let asked = match asked_to_read_as(&mediator, &allowances, id, request, Asks::Choices).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let names = mediator
        .query(CompetitionNamesOfWebsite {
            website,
            tournament: asked.tournament,
        })
        .await
        .map(|names| {
            let names: Vec<String> = names.iter().map(|name| text(name)).collect();
            object(&[("names", format!("[{}]", names.join(",")))])
        });
    read_for(names, &asked.headers)
}

/// A competition changed, as the competition dialog sends it opened from Edit: its name and the
/// shape its kind has. The kind is said rather than looked up, so that the command is the one the
/// dialog meant, and a kind that is not the competition's is refused by the tournament as any other
/// mistaken update is. Anything but a knockout or a Swiss is taken for a block.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn change_competition(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(advantage): Extension<AdvantageOffered>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let offered = advantage.to(request.extensions());
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let competition = format!("competition/{}", asked.segments.1);
    if let Some(refused) = refused_advantage(&mediator, offered, &asked, &competition).await {
        return refused;
    }
    let said = &asked.said;
    let (writer, tournament) = (asked.writer.clone(), asked.tournament.clone());
    let name = text_of(said, "name");
    let at = requested_at.moment();
    let sent = match text_of(said, "kind").as_str() {
        "knockout" => {
            mediator
                .send(UpdateKnockout::new(
                    writer,
                    tournament,
                    competition,
                    name,
                    number_of(said, "places"),
                    numbers_of(said, "rounds"),
                    rules_of(said),
                    at,
                ))
                .await
        }
        "swiss" => {
            mediator
                .send(UpdateSwiss::new(
                    writer,
                    tournament,
                    competition,
                    SwissRequest {
                        name,
                        best_of: number_of(said, "bestOf"),
                        rules: rules_of(said),
                    },
                    at,
                ))
                .await
        }
        _ => {
            mediator
                .send(UpdateBlock::new(
                    writer,
                    tournament,
                    competition,
                    BlockRequest {
                        name,
                        best_of: number_of(said, "bestOf"),
                        rounds: number_of(said, "rounds"),
                        rules: rules_of(said),
                        tie_break: optional_text_of(said, "tieBreak"),
                    },
                    at,
                ))
                .await
        }
    };
    changed(sent, &asked.headers)
}

/// A competition made another kind, as the competition dialog sends it opened from Edit with
/// another kind chosen: the same body as a change, read the same way, but asked for as a change of
/// kind, so that a change to the competition's own kind sent here is refused rather than taken for
/// an update. Anything but a knockout or a Swiss is taken for a block, as a change takes it.
///
/// # Panics
///
/// Where the request was never placed on a website, as `website_of` says; or where the mediator
/// does, as `Mediator::query` and `Mediator::send` say.
pub async fn change_competition_kind(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    Extension(advantage): Extension<AdvantageOffered>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let offered = advantage.to(request.extensions());
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let competition = format!("competition/{}", asked.segments.1);
    if let Some(refused) = refused_advantage(&mediator, offered, &asked, &competition).await {
        return refused;
    }
    let said = &asked.said;
    let name = text_of(said, "name");
    let kind = match text_of(said, "kind").as_str() {
        "knockout" => KindRequest::Knockout(KnockoutShapeRequest {
            name,
            places: number_of(said, "places"),
            rounds: numbers_of(said, "rounds"),
            rules: rules_of(said),
        }),
        "swiss" => KindRequest::Swiss(SwissRequest {
            name,
            best_of: number_of(said, "bestOf"),
            rules: rules_of(said),
        }),
        _ => KindRequest::Block(BlockRequest {
            name,
            best_of: number_of(said, "bestOf"),
            rounds: number_of(said, "rounds"),
            rules: rules_of(said),
            tie_break: optional_text_of(said, "tieBreak"),
        }),
    };
    let sent = mediator
        .send(ChangeCompetitionKind::new(
            asked.writer.clone(),
            asked.tournament.clone(),
            competition,
            kind,
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

/// What a competition's player carries forward, by the part of their id after
/// `competition-player/`: all seven counts said again, each as it was typed.
///
/// # Panics
///
/// Where the mediator does, as `Mediator::query` and `Mediator::send` say.
pub async fn change_carry_forward(
    State(mediator): State<Arc<Mediator>>,
    Extension(allowances): Extension<Arc<Allowances>>,
    requested_at: RequestedAt,
    ids: Result<Path<(String, String, String)>, PathRejection>,
    request: Request,
) -> Response {
    let asked = match asked_to_change(&mediator, &allowances, ids, request).await {
        Ok(asked) => asked,
        Err(answer) => return answer,
    };
    let count = |count: CarryForwardCount| count_of(&asked.said, count.name());
    let counts = CarryForwardCounts {
        match_wins: count(CarryForwardCount::MatchWins),
        match_losses: count(CarryForwardCount::MatchLosses),
        game_wins: count(CarryForwardCount::GameWins),
        game_losses: count(CarryForwardCount::GameLosses),
        hoops_for: count(CarryForwardCount::HoopsFor),
        hoops_against: count(CarryForwardCount::HoopsAgainst),
        net_sf: count(CarryForwardCount::NetSf),
    };
    let sent = mediator
        .send(ChangeCarryForward::new(
            asked.writer,
            asked.tournament,
            format!("competition/{}", asked.segments.1),
            format!("competition-player/{}", asked.segments.2),
            counts,
            requested_at.moment(),
        ))
        .await;
    changed(sent, &asked.headers)
}

// The answer to give in place of the change where it would make `competition` Advantage where the
// website does not offer it, or where finding out failed; nothing where it may go ahead.
async fn refused_advantage<T>(
    mediator: &Mediator,
    offered: bool,
    asked: &Asked<T>,
    competition: &str,
) -> Option<Response> {
    let refused: Result<bool, Failure> = makes_advantage_not_offered(
        mediator,
        offered,
        &asked.said,
        &asked.writer,
        &asked.tournament,
        Some(competition),
    )
    .await;
    match refused {
        Ok(false) => None,
        Ok(true) => Some(with_headers(not_offered(), &asked.headers)),
        Err(failure) => Some(with_headers(
            Failed(failure).into_response(),
            &asked.headers,
        )),
    }
}
