//! What a scenario says the admin's tournaments already hold, done through the site's own control
//! as the manager who is said to have done it, and what it says they hold afterwards, read from
//! what the site tells of them. Who and what is meant is found by the name the scenario gave: a
//! tournament by its name, and everything in it by its name in the tournament, from what the site
//! says the tournament holds, so that what was made through a page is found as well as what was
//! made through the control.
//!
//! What is looked for in what the site says is said as an error rather than a panic where it is
//! looked for again and again ([`retried`]), so that what was made a moment ago through a page is
//! given the time to be kept.

// The parts, a module for each.
mod carried_forward;
mod manager_notes;
mod teams_and_competitions;
mod tournament_and_players;
mod what_a_competition_holds;

use serde::Deserialize;
use serde_json::Value;

use super::super::running::control::{Method, call};
use super::super::running::kept::{Kept, KeptCompetition, KeptTeam, competition_held, kept_of};
use super::super::world::{MadeTournament, WebWorld};

// What the site is told, and what it answers with the id of, if it does.
async fn told(what: &str, path: &str, body: Value) -> Option<String> {
    #[derive(Deserialize)]
    struct Made {
        id: String,
    }

    let answer = call(Method::Post, path, Some(body)).await;
    assert!(
        answer.status == 201 || answer.status == 200,
        "The site would not {what}: {} {}",
        answer.status,
        answer.body
    );
    (answer.status == 201).then(|| answer.json::<Made>().id)
}

fn tournament_for<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

// What a step looks for in what the site says, or what it found wrong.
type Found<T> = Result<T, String>;

fn player_of(kept: &Kept, tournament: &str, name: &str) -> Found<String> {
    kept.players
        .iter()
        .find(|each| each.name == name)
        .map(|found| found.id.clone())
        .ok_or_else(|| format!("{tournament} has no player {name}."))
}

fn competition_of<'a>(kept: &'a Kept, tournament: &str, name: &str) -> Found<&'a KeptCompetition> {
    kept.competitions
        .iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no competition {name}."))
}

fn team_of<'a>(kept: &'a Kept, tournament: &str, name: &str) -> Found<&'a KeptTeam> {
    kept.teams
        .iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no team {name}."))
}

// What was found, where a step that looks once has no use for an error it cannot look again for.
fn surely<T>(found: Found<T>) -> T {
    found.unwrap_or_else(|failure| panic!("{failure}"))
}

/// A tournament's player as a competition holds them, which is another id, and the competition's
/// id.
struct PlayerIn {
    id: String,
    competition: String,
}

async fn player_in(
    world: &WebWorld,
    tournament: &str,
    competition: &str,
    player: &str,
) -> Found<PlayerIn> {
    let kept = kept_of(world, tournament).await;
    let competition_id = competition_of(&kept, tournament, competition)?.id.clone();
    let held = competition_held(&competition_id).await;
    let wanted = player_of(&kept, tournament, player)?;
    let found = held
        .players
        .iter()
        .find(|each| each.tournament_player == wanted)
        .ok_or_else(|| format!("{competition} has no player {player}."))?;
    Ok(PlayerIn {
        id: found.id.clone(),
        competition: competition_id,
    })
}

// A tournament that is there --------------------------------------------------------------------

// Its players -----------------------------------------------------------------------------------

// Its teams -------------------------------------------------------------------------------------

// Its competitions ------------------------------------------------------------------------------

// What a competition's players carry forward ----------------------------------------------------

// What a competition holds ----------------------------------------------------------------------

// Its manager notes -----------------------------------------------------------------------------
