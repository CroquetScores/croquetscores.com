//! What a tournament's manager does to what is already there, done by the test control, as the
//! `moving` routes of `testControlTournaments.ts` do it for the TypeScript site: a player, a team,
//! a team's player or a competition moved up or down a place, a player paired with another, a
//! team's player renamed or archived, a player's carry forward changed, a player removed from a
//! competition, and a losers knockout added to a knockout. Each is sent as the command the
//! manager's own dialog sends, as the account `"manager"` names, so that what a scenario sets up is
//! what the site would have made of it.
//!
//! Part of the test control, and guarded as it is: put among the control's own routes
//! (`test_control.rs`), which answer only to the token.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use croquetscores_application::command::Command;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::competitions::change_carry_forward::ChangeCarryForward;
use croquetscores_application::operations::competitions::remove_player::RemovePlayer;
use croquetscores_application::operations::tournaments::add_losers_knockout::AddLosersKnockout;
use croquetscores_application::operations::tournaments::add_pair::AddPair;
use croquetscores_application::operations::tournaments::add_team_player::TeamPlayerRequest;
use croquetscores_application::operations::tournaments::archive_team_player::ArchiveTeamPlayer;
use croquetscores_application::operations::tournaments::move_competition::MoveCompetition;
use croquetscores_application::operations::tournaments::move_player::MovePlayer;
use croquetscores_application::operations::tournaments::move_team::MoveTeam;
use croquetscores_application::operations::tournaments::move_team_player::MoveTeamPlayer;
use croquetscores_application::operations::tournaments::update_team_player::UpdateTeamPlayer;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::{
    CarryForwardCount, CarryForwardCounts,
};
use croquetscores_domain::validation::Field;
use serde_json::{Value, json};

use crate::requested_at::Clock;
use crate::test_control::{
    AccountsToControl, body_of, made_as, manager_named, needed, not_carried_out, stamped,
};

// What every route here sends with: the mediator, what finds the manager's account, and the
// site's clock, each route given its own, so that one route's call holds nothing another's waits
// on.
type Sending = (Arc<Mediator>, Arc<dyn AccountsToControl>, Clock);

/// The control's routes that change what a tournament already holds, beneath the control's
/// prefix, which the control puts among its own (`test_control.rs`), so that they answer only to its
/// token.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub(crate) fn routes(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &Clock,
) -> Router {
    let with = || -> Sending { (Arc::clone(mediator), Arc::clone(accounts), clock.clone()) };
    Router::new()
        .route(
            "/__test/tournaments/players/move",
            changed_by(with(), |manager, said, at| {
                Ok(MovePlayer::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "player", "A player")?,
                    needed(said, "direction", "A direction")?,
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/pairs",
            changed_by(with(), |manager, said, at| {
                Ok(AddPair::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "first", "A first player")?,
                    needed(said, "second", "A second player")?,
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/teams/move",
            changed_by(with(), |manager, said, at| {
                Ok(MoveTeam::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "team", "A team")?,
                    needed(said, "direction", "A direction")?,
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/teams/players/move",
            changed_by(with(), |manager, said, at| {
                Ok(MoveTeamPlayer::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "team", "A team")?,
                    needed(said, "player", "A player")?,
                    needed(said, "direction", "A direction")?,
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/teams/players/update",
            changed_by(with(), |manager, said, at| {
                Ok(UpdateTeamPlayer::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "team", "A team")?,
                    needed(said, "player", "A player")?,
                    team_player_said(said),
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/teams/players/archive",
            changed_by(with(), |manager, said, at| {
                Ok(ArchiveTeamPlayer::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "team", "A team")?,
                    needed(said, "player", "A player")?,
                    at,
                ))
            }),
        )
        .route(
            "/__test/tournaments/competitions/move",
            changed_by(with(), |manager, said, at| {
                Ok(MoveCompetition::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "competition", "A competition")?,
                    needed(said, "direction", "A direction")?,
                    at,
                ))
            }),
        )
        .merge(competition_routes(mediator, accounts, clock))
}

// The routes that change what a competition holds, kept apart from those that move what a
// tournament holds so that each list stays short enough to read.
fn competition_routes(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &Clock,
) -> Router {
    let with = || -> Sending { (Arc::clone(mediator), Arc::clone(accounts), clock.clone()) };
    Router::new()
        .route(
            "/__test/competitions/players/carry-forward",
            changed_by(with(), |manager, said, at| {
                Ok(ChangeCarryForward::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "competition", "A competition")?,
                    needed(said, "player", "A player")?,
                    counts_said(said),
                    at,
                ))
            }),
        )
        .route(
            "/__test/competitions/players/remove",
            changed_by(with(), |manager, said, at| {
                Ok(RemovePlayer::new(
                    manager,
                    needed(said, "tournament", "A tournament")?,
                    needed(said, "competition", "A competition")?,
                    needed(said, "player", "A player")?,
                    // Only a whole number, as the TypeScript control reads only a number.
                    said.get("byeOrder").and_then(Value::as_i64),
                    at,
                ))
            }),
        )
        .route("/__test/tournaments/losers-knockouts", {
            let (mediator, accounts, clock) = with();
            post(move |request: Request| {
                add_a_losers_knockout(
                    Arc::clone(&mediator),
                    Arc::clone(&accounts),
                    clock.clone(),
                    request,
                )
            })
        })
}

// A route that sends the command `command` makes of what the call said, as the account `"manager"`
// names, at the moment `"at"` names or the site's clock reads. Answered with nothing where it was
// carried out, whatever the command answers, as the TypeScript control answers it, and as the
// request being wrong, with the reason, where it was refused.
fn changed_by<C: Command>(
    (mediator, accounts, clock): Sending,
    command: fn(String, &Value, ReadOnlyDate) -> Result<C, Failure>,
) -> axum::routing::MethodRouter {
    post(move |request: Request| {
        let (mediator, accounts, clock) =
            (Arc::clone(&mediator), Arc::clone(&accounts), clock.clone());
        async move {
            let said = body_of(request).await.unwrap_or(Value::Null);
            let changed = async {
                let manager = manager_named(accounts.as_ref(), &said).await?;
                let at = stamped(&said, &clock)?;
                mediator.send(command(manager, &said, at)?).await
            };
            match changed.await {
                Ok(_) => StatusCode::OK.into_response(),
                Err(failure) => not_carried_out(failure),
            }
        }
    })
}

// A team's player as `{"details": {"name": "…", "worldRankingName": "…"}}` says them, in the
// dialog's own words, the name blank where it says none, as the TypeScript control passes it on.
fn team_player_said(said: &Value) -> TeamPlayerRequest {
    let details = said.get("details").unwrap_or(&Value::Null);
    let text = |name: &str| details.get(name).and_then(Value::as_str).map(str::to_owned);
    TeamPlayerRequest {
        name: text("name").unwrap_or_default(),
        world_ranking_name: text("worldRankingName"),
    }
}

// What a player carries forward as `{"counts": {"matchWins": 3, …}}` says it, each count by the
// name the dialog gives it, and nothing carried of a count it does not name, as the TypeScript
// control passes on whatever it was given.
fn counts_said(said: &Value) -> CarryForwardCounts {
    let counts = said.get("counts").unwrap_or(&Value::Null);
    let count = |count: CarryForwardCount| counts.get(count.name()).and_then(Value::as_f64);
    CarryForwardCounts {
        match_wins: count(CarryForwardCount::MatchWins),
        match_losses: count(CarryForwardCount::MatchLosses),
        game_wins: count(CarryForwardCount::GameWins),
        game_losses: count(CarryForwardCount::GameLosses),
        hoops_for: count(CarryForwardCount::HoopsFor),
        hoops_against: count(CarryForwardCount::HoopsAgainst),
    }
}

// A knockout for the losers of a round of the knockout `"from"` names, called what `"name"` says,
// added to the tournament `"tournament"` names, as the account `"manager"` names. The round is
// counted from nothing, the first where the call names none, as the TypeScript control has it.
// Answered with its id, as `{"id": "…"}`.
async fn add_a_losers_knockout(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(AddLosersKnockout::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "name", "A name")?,
                needed(&said, "from", "A knockout")?,
                said.get("round").and_then(Value::as_f64).unwrap_or(0.0),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}
