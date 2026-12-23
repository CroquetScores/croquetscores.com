//! A tournament's competitions, as the test control makes and changes them, by the commands the
//! admin's dialogs send: blocks, knockouts, Swisses and tests, the players entered in them, their
//! games, and what each holds.

use axum::response::IntoResponse;
use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::Response;
use axum::routing::post;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::Command;
use croquetscores_application::operations::competitions::add_game::{AddGame, GameRequest};
use croquetscores_application::operations::competitions::advantage_scores::{ScoresAsked, Typed};
use croquetscores_application::operations::competitions::archive_game::ArchiveGame;
use croquetscores_application::operations::competitions::enter_player::EnterPlayer;
use croquetscores_application::operations::competitions::move_competition_player::MoveCompetitionPlayer;
use croquetscores_application::operations::competitions::withdraw_game::WithdrawGame;
use croquetscores_application::operations::competitions::withdraw_player::WithdrawPlayer;
use croquetscores_application::operations::tournaments::its_competitions::add_block::{
    AddBlock, BlockRequest,
};
use croquetscores_application::operations::tournaments::its_competitions::add_knockout::{
    AddKnockout, KnockoutRequest,
};
use croquetscores_application::operations::tournaments::its_competitions::add_swiss::{
    AddSwiss, SwissRequest,
};
use croquetscores_application::operations::tournaments::its_competitions::add_test::AddTest;
use croquetscores_application::operations::tournaments::its_competitions::archive_competition::ArchiveCompetition;
use croquetscores_application::operations::tournaments::its_competitions::restore_competition::RestoreCompetition;
use croquetscores_application::operations::tournaments::its_competitions::test_operations::TestRequest;
use croquetscores_application::operations::tournaments::its_competitions::update_test::UpdateTest;
use croquetscores_domain::events::Maybe;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use serde_json::Value;

use super::PREFIX;
use super::accounts::AccountsToControl;
use super::answering::{
    asked_in, body_of, made_as, manager_named, needed, not_carried_out, stamped,
};
use super::clock::SettableClock;
use super::tournaments::TournamentsToControl;
use crate::requests::requested_at::Clock;
use crate::serving::errors::Failed;

// What a competition holds, made and changed by the routes beneath, as `tournament_contents` says.
pub(super) fn competition_contents(
    mediator: &Arc<Mediator>,
    accounts: &Arc<dyn AccountsToControl>,
    clock: &SettableClock,
) -> Router {
    // Each route is given the control's own of what it sends with, so that one route's call holds
    // nothing another's waits on.
    let with = || (Arc::clone(mediator), Arc::clone(accounts), clock.clock());
    let (entered, game, archive_game) = (with(), with(), with());
    let (game_withdrawn, player_withdrawn, player_moved) = (with(), with(), with());
    Router::new()
        .route(
            &format!("{PREFIX}/competitions/players"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = entered.clone();
                enter_a_player(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = game.clone();
                add_a_game(mediator, accounts, clock, request)
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games/archive"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = archive_game.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("game", "A game"),
                    ArchiveGame::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/games/withdraw"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = game_withdrawn.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("game", "A game"),
                    WithdrawGame::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/players/withdraw"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_withdrawn.clone();
                in_a_competition(
                    mediator,
                    accounts,
                    clock,
                    request,
                    ("player", "A player"),
                    WithdrawPlayer::new,
                )
            }),
        )
        .route(
            &format!("{PREFIX}/competitions/players/move"),
            post(move |request: Request| {
                let (mediator, accounts, clock) = player_moved.clone();
                move_an_entered_player(mediator, accounts, clock, request)
            }),
        )
}

// One of a competition's players moved up or down a place, as its manager moves them: the player
// `"player"` names, in the competition and tournament `"competition"` and `"tournament"` name, the
// way `"direction"` says, by the account `"manager"` names. Answered with nothing.
async fn move_an_entered_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let moved = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        mediator
            .send(MoveCompetitionPlayer::new(
                manager,
                needed(&said, "tournament", "A tournament")?,
                needed(&said, "competition", "A competition")?,
                needed(&said, "player", "A player")?,
                needed(&said, "direction", "A direction")?,
                None,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match moved.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A Swiss added to the tournament `"tournament"` names, called what `"name"` says, each of its
// matches the best of `"bestOf"`, one where the body says none, and played by the rules `"rules"`
// says ([`rules_said`]). Answered with its id, as `{"id": "…"}`.
pub(super) async fn add_a_swiss(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        mediator
            .send(AddSwiss::new(
                manager,
                tournament,
                SwissRequest {
                    name: name.to_owned(),
                    best_of: said.get("bestOf").and_then(Value::as_f64).unwrap_or(1.0),
                    rules: said.get("rules").and_then(rules_said),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A knockout added to the tournament `"tournament"` names, called what `"name"` says, of `"places"`
// places, four where the body says none, each round the best of the games `"rounds"` says, one each
// of two rounds where it says none, played by the rules `"rules"` says. With no losers' knockouts,
// which are added after it. Answered with its id.
pub(super) async fn add_a_knockout(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        let rounds = said.get("rounds").and_then(Value::as_array).map_or_else(
            || vec![1.0, 1.0],
            |rounds| rounds.iter().filter_map(Value::as_f64).collect(),
        );
        mediator
            .send(AddKnockout::new(
                manager,
                tournament,
                KnockoutRequest {
                    name: name.to_owned(),
                    places: said.get("places").and_then(Value::as_f64).unwrap_or(4.0),
                    rounds,
                    rules: said.get("rules").and_then(rules_said),
                    losers: Vec::new(),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A test between two of the tournament's teams, which is a competition of its own, added to the
// tournament `{"tournament": "…"}` names by its id, by the account `"manager"` names, as
// `{"test": {…}}` says it in the dialog's own words ([`test_said`]). Answered with its id, as
// `{"id": "…"}`.
pub(super) async fn add_a_test(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let tournament = needed(&said, "tournament", "A tournament")?;
        mediator
            .send(AddTest::new(
                manager,
                tournament,
                test_said(said.get("test").unwrap_or(&Value::Null)),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A test changed, as the test's dialog changes one: the test `{"id": "…"}` names by its whole id,
// of the tournament `{"tournament": "…"}` names, to be everything `{"test": {…}}` says, in the
// words it is added with ([`test_said`]), by the account `"manager"` names. Answered with nothing,
// and stamped at the moment `"at"` names, as a test is added.
pub(super) async fn change_a_test(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, test) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "id", "A test")?,
        );
        mediator
            .send(UpdateTest::new(
                manager,
                tournament,
                test,
                test_said(said.get("test").unwrap_or(&Value::Null)),
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What `{"test": {…}}` says a test is, in the dialog's own words: its `firstTeam` and `secondTeam`
// by their whole ids, the days it `starts` and `finishes`, its `expectedMatches` and what each
// match is the `bestOf`, where it is said its `group`, and its `rules` ([`rules_said`]). What is
// not said is refused by the command's own rules where they ask for it.
fn test_said(test: &Value) -> TestRequest {
    let words = |name: &str| test.get(name).and_then(Value::as_str).map(str::to_owned);
    let number = |name: &str| test.get(name).and_then(Value::as_f64).unwrap_or(f64::NAN);
    TestRequest {
        first_team: words("firstTeam"),
        second_team: words("secondTeam"),
        starts: words("starts").unwrap_or_default(),
        finishes: words("finishes").unwrap_or_default(),
        expected_matches: number("expectedMatches"),
        best_of: number("bestOf"),
        group: words("group"),
        rules: test.get("rules").and_then(rules_said),
    }
}

// A competition archived, as its manager archives it: the competition `{"competition": "…"}`
// names, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing.
pub(super) async fn archive_a_competition(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let archived = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        mediator
            .send(ArchiveCompetition::new(
                manager,
                tournament,
                competition,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match archived.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// A competition restored, as its manager restores it: the competition `{"competition": "…"}`
// names, of the tournament `{"tournament": "…"}` names, by the account `"manager"` names.
// Answered with nothing.
pub(super) async fn restore_a_competition(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let restored = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        mediator
            .send(RestoreCompetition::new(
                manager,
                tournament,
                competition,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match restored.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// The rules a competition is made with, as the dialog says them: whether it is played with
// handicaps, allows draws, counts to the world rankings or is Advantage, each left unsaid where
// it is not a yes or a no, and its most hoops, which a null says there is no most of. Nothing at
// all where nothing, or a null, is sent.
fn rules_said(rules: &Value) -> Option<CompetitionRulesSaid> {
    let yes_or_no = |name: &str| rules.get(name).and_then(Value::as_bool);
    rules.is_object().then(|| CompetitionRulesSaid {
        handicap: yes_or_no("handicap"),
        draws_allowed: yes_or_no("drawsAllowed"),
        world_rankings: yes_or_no("worldRankings"),
        maximum_hoops: match rules.get("maximumHoops") {
            None => Maybe::Absent,
            Some(Value::Null) => Maybe::Null,
            Some(hoops) => hoops.as_f64().map_or(Maybe::Absent, Maybe::Value),
        },
        advantage: yes_or_no("advantage"),
    })
}

// A block added to the tournament `{"tournament": "…"}` names by its id, called what `"name"` says,
// with no players until some are entered. Each of its matches is the best of `"bestOf"` and each
// pair meets `"rounds"` times, one of each where the body says nothing, and its players level on
// matches won are told apart as `"tieBreak"` says, where it says. It is played by the rules
// `"rules"` says ([`rules_said`]), and by the tournament's where it says none. Answered with its
// id, as `{"id": "…"}`.
pub(super) async fn add_a_block(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, name) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "name", "A name")?,
        );
        let number = |name: &str| said.get(name).and_then(Value::as_f64).unwrap_or(1.0);
        mediator
            .send(AddBlock::new(
                manager,
                tournament,
                BlockRequest {
                    name: name.to_owned(),
                    best_of: number("bestOf"),
                    rounds: number("rounds"),
                    rules: said.get("rules").and_then(rules_said),
                    tie_break: said
                        .get("tieBreak")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// One of the tournament's players, `{"player": "…"}`, entered in the competition `"competition"`
// names, of the tournament `"tournament"` names, each by its id. Answered with the player's id in
// that competition, as `{"id": "…"}`, which is what a game names.
async fn enter_a_player(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let entered = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition, player) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
            needed(&said, "player", "A player")?,
        );
        mediator
            .send(EnterPlayer::new(
                manager,
                tournament,
                competition,
                player,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match entered.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A game added to the competition and the tournament the body names, as entering a player names
// them: won by `"winner"` and lost by `"loser"`, each by their id in the competition, with the
// scores `"winnerScore"` and `"loserScore"` as they were typed, or, in an Advantage competition,
// the hoops each made of their target, `"winnerHoops"` of `"winnerTarget"` and `"loserHoops"` of
// `"loserTarget"`, each a number or as it was typed. Answered with its id, as `{"id": "…"}`.
async fn add_a_game(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let added = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition) = (
            needed(&said, "tournament", "A tournament")?,
            needed(&said, "competition", "A competition")?,
        );
        let text = |name: &str| said.get(name).and_then(Value::as_str).map(str::to_owned);
        let typed = |name: &str| match said.get(name) {
            Some(Value::Number(number)) => number.as_f64().map(Typed::Number),
            Some(Value::String(written)) => Some(Typed::Text(written.clone())),
            _ => None,
        };
        mediator
            .send(AddGame::new(
                manager,
                tournament,
                competition,
                GameRequest {
                    winner: text("winner"),
                    loser: text("loser"),
                    scores: ScoresAsked {
                        winner_score: text("winnerScore"),
                        loser_score: text("loserScore"),
                        winner_hoops: typed("winnerHoops"),
                        winner_target: typed("winnerTarget"),
                        loser_hoops: typed("loserHoops"),
                        loser_target: typed("loserTarget"),
                    },
                },
                stamped(&said, &clock)?,
            ))
            .await
    };
    match added.await {
        Ok(id) => made_as(&serde_json::json!({ "id": id.value() })),
        Err(failure) => not_carried_out(failure),
    }
}

// A game or a player of a competition changed, as its manager changes it from the competition's
// page: archiving or withdrawing a game, which `{"game": "…"}` names by its id, or withdrawing a
// player, which `{"player": "…"}` names by their id in the competition, in the competition and the
// tournament the body names, as entering a player names them, by the account `"manager"` names.
// `named` is which of them the body names and what it is called where it names none, and `command`
// makes what is sent of the four ids and the moment. Answered with nothing.
async fn in_a_competition<C: Command<Answer = ()>>(
    mediator: Arc<Mediator>,
    accounts: Arc<dyn AccountsToControl>,
    clock: Clock,
    request: Request,
    named: (&str, &str),
    command: fn(String, String, String, String, ReadOnlyDate) -> C,
) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let changed = async {
        let manager = manager_named(accounts.as_ref(), &said).await?;
        let (tournament, competition, which) = (
            needed(&said, "tournament", "A tournament")?.to_owned(),
            needed(&said, "competition", "A competition")?.to_owned(),
            needed(&said, named.0, named.1)?.to_owned(),
        );
        mediator
            .send(command(
                manager,
                tournament,
                competition,
                which,
                stamped(&said, &clock)?,
            ))
            .await
    };
    match changed.await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(failure) => not_carried_out(failure),
    }
}

// What the competition `?id=…` names holds, its players and its games, as plain data: one
// nobody has entered or played in has kept nothing yet, and is told as holding nothing. A
// failure to read it is a failure.
pub(super) async fn what_a_competition_holds(
    kept: Arc<dyn TournamentsToControl>,
    request: Request,
) -> Response {
    match kept.competition_of(&asked_in(&request, "id")).await {
        Ok(plain) => (
            [(CONTENT_TYPE, "application/json; charset=utf-8")],
            plain
                .unwrap_or_else(|| serde_json::json!({ "players": [], "games": [] }))
                .to_string(),
        )
            .into_response(),
        Err(failure) => Failed(failure).into_response(),
    }
}
