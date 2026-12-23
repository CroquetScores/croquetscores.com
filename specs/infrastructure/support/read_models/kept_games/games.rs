//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: its
//! games.

use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use cucumber::given;
use serde_json::json;

use crate::held_tournaments::HeldTournaments;

use super::draws_allowed_in;

/// Adds a game known as `label` to `competition` of `tournament`, won by `winner` against `loser`
/// with those scores.
///
/// # Panics
///
/// Where either player was not entered in the competition, or a score is not one the tournament's
/// website reads; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Where
/// `game_added` does, as it says.
#[given(
    regex = r#"^"([^"]*)" beat "([^"]*)" (\S+) to (\S+) in "([^"]*)" of "([^"]*)" as "([^"]*)"$"#
)]
#[expect(
    clippy::too_many_arguments,
    reason = "cucumber hands a step each thing it captured as an argument of its own"
)]
pub(super) async fn beat(
    world: &mut HeldTournaments,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
    label: String,
) {
    world
        .game_added(
            (&winner, &loser),
            (&winner_score, &loser_score),
            &competition,
            &tournament,
            &label,
        )
        .await;
}

/// Corrects the game known as `label` in `competition` of `tournament` to those scores.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`, or a score is not one
/// the tournament's website reads; or where no competition called `competition` was made in
/// `tournament`, either cannot be read from what it recorded, the competition refuses what is done
/// to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only where
/// `Competition::correct_game` or `Tournament::website` does, and each says why it does not.
#[given(expr = "the game {string} in {string} of {string} is corrected to {int} to {int}")]
async fn game_corrected(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
    winner_score: u32,
    loser_score: u32,
) {
    let id = world.the_game(&label, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let website = with.tournament.website();
            let scores = (
                Score::read(&winner_score.to_string(), website).expect("a score"),
                Score::read(&loser_score.to_string(), website).expect("a score"),
            );
            each.correct_game(
                &id,
                &scores,
                None,
                with.told,
                draws_allowed_in(with.tournament, with.id),
                with.by,
                with.at,
            )
        })
        .await;
}

/// Archives, restores or withdraws the game known as `label` in `competition` of `tournament`, as
/// `what` says.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`; or where no
/// competition called `competition` was made in `tournament`, either cannot be read from what it
/// recorded, the competition refuses what is done to it, or the read models do not take what it
/// records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in practice: only
/// where `Competition::archive_game`, `Competition::restore_game` or `Competition::withdraw_game`
/// does, and each says why it does not.
#[given(
    regex = r#"^the game "([^"]*)" in "([^"]*)" of "([^"]*)" is (archived|restored|withdrawn)$"#
)]
async fn game_changed(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
    what: String,
) {
    let id = world.the_game(&label, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            match what.as_str() {
                "archived" => each.archive_game(&id, with.told, with.by, with.at),
                "restored" => each.restore_game(&id, with.told, with.by, with.at),
                _ => each.withdraw_game(&id, with.told, with.by, with.at),
            }
        })
        .await;
}

/// Said by an event made here, as imported events say it: the competition has no operation that
/// reverses a game's withdrawal, and the read model keeps what the event says whoever made it.
///
/// # Panics
///
/// Where no game known as `label` was added to `competition` of `tournament`, or no competition
/// called `competition` was; or where the event cannot be projected, as
/// `HeldTournaments::append_to_competition` says. Otherwise never in practice: only where
/// `Event::from_stored` does, and it says why it does not.
#[given(expr = "the withdrawal of the game {string} in {string} of {string} is reversed")]
async fn game_withdrawal_reversed(
    world: &mut HeldTournaments,
    label: String,
    competition: String,
    tournament: String,
) {
    let game = world.the_game(&label, &competition, &tournament);
    let id = world.the_competition_id(&competition, &tournament);
    let reversed = json!({
        "createdBy": HeldTournaments::manager().value(),
        "occurredAt": HeldTournaments::moment().to_iso_string(),
        "gameId": game.value(),
    });
    let event =
        Event::from_stored("competition-game-withdrawal-reversed", &reversed).expect("an event");
    world.append_to_competition(id.value(), vec![event]).await;
}
