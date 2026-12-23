//! The steps of `player_event_anonymising.feature`, in `player_event_anonymising.steps.rs`: the
//! scene, a store and the tournament, players, teams, blocks, games and notes kept in it.

use cucumber::given;
use serde_json::{Value, json};

use super::{Anonymising, slug_of, stream_of};

#[given(expr = "an event store in Postgres")]
async fn a_store(world: &mut Anonymising) {
    world.database().await;
}

/// Keeps a tournament created as `name`.
///
/// # Panics
///
/// Where it is not kept.
#[given(regex = r#"^(?:a|another) tournament is kept as created as "([^"]*)"$"#)]
async fn a_tournament(world: &mut Anonymising, name: String) {
    let stream = stream_of("tournament");
    let address = format!("2026/ac/{}", slug_of(&name));
    world
        .keep(
            &stream,
            "tournament-created",
            &json!({
                "website": "croquetscores.com",
                "name": name,
                "starts": "2026-10-03T00:00:00.000Z",
                "finishes": "2026-10-04T00:00:00.000Z",
                "format": "Standard",
                "sport": "ac",
                "country": "au",
                "national": false,
                "international": false,
                "address": address,
            }),
        )
        .await;
    world.tournaments.push((name, stream));
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn to_have_the_world_ranking_name(world: &mut Anonymising, ranked: String) {
    world
        .to_have
        .insert("worldRankingName".to_owned(), Value::String(ranked));
}

#[given(expr = "the player is to be tied to the world ranking player {string}")]
fn to_be_tied_to(world: &mut Anonymising, tied: String) {
    world
        .to_have
        .insert("worldRankingPlayerId".to_owned(), Value::String(tied));
}

#[given(expr = "the player is to represent {string}")]
fn to_represent(world: &mut Anonymising, representing: String) {
    world
        .to_have
        .insert("representing".to_owned(), Value::String(representing));
}

#[given(expr = "the player is to have the handicap {string}")]
fn to_have_the_handicap(world: &mut Anonymising, handicap: String) {
    world
        .to_have
        .insert("handicap".to_owned(), Value::String(handicap));
}

#[given(expr = "the player is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut Anonymising, flag: String) {
    world.to_have.insert("flag".to_owned(), Value::String(flag));
}

#[given(expr = "the player {string} is kept as added to the tournament as {string}")]
async fn player_added_as(world: &mut Anonymising, name: String, id: String) {
    let tournament = world.the_tournament();
    world.add_player(&tournament, &name, id).await;
}

#[given(expr = "the player {string} is kept as added to the tournament")]
async fn player_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    world
        .add_player(&tournament, &name, stream_of("tournament-player"))
        .await;
}

#[given(expr = "the player {string} is kept as added to that tournament")]
async fn player_added_to_that(world: &mut Anonymising, name: String) {
    let tournament = world.tournaments.last().expect("a tournament").1.clone();
    world
        .add_player(&tournament, &name, stream_of("tournament-player"))
        .await;
}

#[given(expr = "the team {string} is kept as added to the tournament")]
async fn team_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    let team = stream_of("team");
    world
        .keep(
            &tournament,
            "tournament-team-added",
            &json!({
                "teamId": team,
                "name": name,
                "shortName": "AUS",
                "slug": slug_of(&name),
                "flag": null,
                "order": 1,
            }),
        )
        .await;
    world.teams.insert(name, team);
}

#[given(expr = "the player {string} is kept as added to the team {string} as {string}")]
async fn team_player_added_as(world: &mut Anonymising, name: String, team: String, id: String) {
    world.add_team_player(&team, &name, id).await;
}

#[given(expr = "the player {string} is kept as added to the team {string}")]
async fn team_player_added(world: &mut Anonymising, name: String, team: String) {
    world
        .add_team_player(&team, &name, stream_of("team-player"))
        .await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be called "([^"]*)"$"#
)]
async fn updated_to_be_called(world: &mut Anonymising, name: String, called: String) {
    world.update(&name, &called, None, None).await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be known in the world rankings as "([^"]*)"$"#
)]
async fn updated_to_be_known_as(world: &mut Anonymising, name: String, ranked: String) {
    world.update(&name, &name, Some(&ranked), None).await;
}

#[given(
    regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as updated to be tied to the world ranking player "([^"]*)"$"#
)]
async fn updated_to_be_tied_to(world: &mut Anonymising, name: String, tied: String) {
    world.update(&name, &name, None, Some(&tied)).await;
}

#[given(expr = "the block {string} is kept as added to the tournament")]
async fn block_added(world: &mut Anonymising, name: String) {
    let tournament = world.the_tournament();
    let competition = stream_of("competition");
    world
        .keep(
            &tournament,
            "tournament-block-added",
            &json!({
                "competitionId": competition,
                "name": name,
                "slug": slug_of(&name),
                "order": 1,
                "bestOf": 1,
                "rounds": 1,
                "handicap": false,
                "drawsAllowed": false,
                "worldRankings": true,
                "tieBreak": "other",
                "maximumHoops": 26,
                "advantage": false,
            }),
        )
        .await;
    world.competition = Some((name, competition));
}

#[given(expr = "the player {string} is kept as entered in {string}")]
pub(super) async fn entered(world: &mut Anonymising, name: String, block: String) {
    let player = world.player(&name);
    let (called, competition) = world.competition.clone().expect("a competition");
    assert_eq!(called, block);
    world
        .keep(
            &competition,
            "competition-player-entered",
            &json!({
                "playerId": stream_of("competition-player"),
                "tournamentPlayerId": player.id,
                "order": 1,
            }),
        )
        .await;
}

#[given(expr = "the game of {string} beating {string} {int} to {int} is kept in {string}")]
async fn game_kept(
    world: &mut Anonymising,
    winner: String,
    loser: String,
    winner_score: u32,
    loser_score: u32,
    block: String,
) {
    let winner = world.player(&winner);
    let loser = world.player(&loser);
    let (called, competition) = world.competition.clone().expect("a competition");
    assert_eq!(called, block);
    world
        .keep(
            &competition,
            "competition-game-added",
            &json!({
                "gameId": stream_of("game"),
                "winnerId": winner.id,
                "winnerScore": winner_score.to_string(),
                "loserId": loser.id,
                "loserScore": loser_score.to_string(),
                "winnerMarked": false,
            }),
        )
        .await;
}

#[given(expr = "every event is noted")]
pub(super) async fn noted(world: &mut Anonymising) {
    world.noted = world.rows().await;
}

#[given(expr = "the transaction keeping the anonymising fails once it is kept")]
fn fails_once_kept(world: &mut Anonymising) {
    world.failing = true;
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is updated to be called {string}, not yet kept")]
fn updated_not_kept(world: &mut Anonymising, name: String, called: String) {
    let player = world.player(&name);
    world
        .recorded
        .push(Anonymising::update_of(&player, &called, None, None));
    world.last_player = Some(player);
}

#[given(expr = "the player is anonymised, not yet kept")]
fn anonymised_not_kept(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    world.recorded.push(Anonymising::anonymising_of(&player));
}
