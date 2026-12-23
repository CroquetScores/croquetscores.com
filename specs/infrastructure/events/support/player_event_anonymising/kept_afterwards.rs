//! The steps of `player_event_anonymising.feature`, in `player_event_anonymising.steps.rs`: what is
//! kept afterwards, and what was refused.

use croquetscores_infrastructure::events::player_event_anonymising::REWRITTEN;
use cucumber::then;

use super::{Anonymising, Row, field_of};

#[then(
    regex = r"^the event that (added|updated) the player holds the (name|slug|world ranking name) (.*)$"
)]
pub(super) async fn holds(world: &mut Anonymising, which: String, field: String, value: String) {
    let at = if which == "added" {
        world.added.clone()
    } else {
        world.updated.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    assert_eq!(
        data[field_of(&field)].as_str(),
        Some(value.trim_matches('"')),
        "{data}"
    );
}

#[then(expr = "the event that added the player holds no world ranking name")]
async fn holds_no_world_ranking_name(world: &mut Anonymising) {
    let at = world.added.clone().expect("the event was kept");
    let data = world.data_of(at).await;
    assert!(data["worldRankingName"].is_null(), "{data}");
}

#[then(regex = r"^the event that (added|updated) the player holds no world ranking player$")]
async fn holds_no_world_ranking_player(world: &mut Anonymising, which: String) {
    let at = if which == "added" {
        world.added.clone()
    } else {
        world.updated.clone()
    }
    .expect("the event was kept");
    let data = world.data_of(at).await;
    // Left out, as a player tied to nobody's events leave it: one that is there and null is no
    // event the site can read back.
    assert!(data.get("worldRankingPlayerId").is_none(), "{data}");
}

#[then(regex = r"^the event that added the player still holds (.*) as it was kept$")]
async fn still_holds(world: &mut Anonymising, what: String) {
    let at = world.added.clone().expect("the event was kept");
    let data = world.data_of(at).await;
    let field = field_of(&what);
    let kept = world.added_as_kept.clone().expect("the event was kept");
    assert!(!kept[field].is_null(), "{field} was never kept");
    assert_eq!(data[field], kept[field]);
}

#[then(expr = "nothing kept of the tournament's events contains {string}")]
async fn nothing_contains(world: &mut Anonymising, words: String) {
    for row in world.rows().await {
        let data = row.data.to_string();
        assert!(!data.contains(&words), "{} holds it: {data}", row.name);
    }
}

#[then(expr = "every event that did not hold the name of {string} is kept exactly as it was noted")]
async fn kept_but_the_players(world: &mut Anonymising, name: String) {
    let player = world.player(&name);
    let rows = world.rows().await;
    let mut checked = 0;
    for noted in &world.noted {
        let rewritten = REWRITTEN.iter().any(|(kind, _)| *kind == noted.name)
            && noted.data["playerId"].as_str() == Some(player.id.as_str());
        if rewritten {
            continue;
        }
        assert!(rows.contains(noted), "{noted:?} is not kept as it was");
        checked += 1;
    }
    assert!(checked > 0, "nothing was checked");
}

#[then(expr = "the tournament's events are all still kept")]
async fn all_still_kept(world: &mut Anonymising) {
    let rows = world.rows().await;
    for noted in &world.noted {
        assert!(
            rows.iter()
                .any(|row| row.stream == noted.stream && row.version == noted.version),
            "{noted:?} was taken away"
        );
    }
    assert_eq!(rows.len(), world.noted.len() + 1);
}

#[then(expr = "the events of {string} are kept exactly as they were noted")]
async fn kept_in(world: &mut Anonymising, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let rows: Vec<Row> = world
        .rows()
        .await
        .into_iter()
        .filter(|row| row.stream == stream)
        .collect();
    let noted: Vec<Row> = world
        .noted
        .iter()
        .filter(|row| row.stream == stream)
        .cloned()
        .collect();
    assert!(!noted.is_empty(), "nothing of {tournament} was noted");
    assert_eq!(rows, noted);
}

#[then(expr = "every event before the second anonymising is kept exactly as it was noted")]
async fn kept_before_the_second(world: &mut Anonymising) {
    let rows = world.rows().await;
    assert!(!world.noted.is_empty(), "nothing was noted");
    assert_eq!(rows[..world.noted.len()], world.noted[..]);
    assert_eq!(rows.len(), world.noted.len() + 1);
}

#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut Anonymising) {
    assert!(!world.noted.is_empty(), "nothing was noted");
    assert_eq!(world.rows().await, world.noted);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn refused_with(world: &mut Anonymising, code: String) {
    assert_eq!(world.refusal.as_deref(), Some(code.as_str()));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is held")]
fn is_held(world: &mut Anonymising, name: String) {
    let held = world.held.as_ref().expect("the players were read back");
    assert!(held.contains(&name), "{held:?}");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no player {string} is held")]
fn is_not_held(world: &mut Anonymising, name: String) {
    let held = world.held.as_ref().expect("the players were read back");
    assert!(!held.is_empty(), "no player is held");
    assert!(!held.contains(&name), "{held:?}");
}
