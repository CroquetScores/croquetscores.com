//! The steps of `player_event_anonymising.feature`, in `player_event_anonymising.steps.rs`: a
//! player's events kept as anonymised, kept again, and the read models rebuilt and read back.

use crate::player_event_anonymising::Untold;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::{PairSide, anonymised_on_side};
use croquetscores_infrastructure::keys::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::read_models::rebuild::{ReadModelsRebuild, Rebuilding};
use cucumber::{given, when};
use serde_json::json;
use std::sync::Arc;

use super::{Anonymising, KEY, event};

#[given(regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as anonymised$"#)]
async fn was_kept_as_anonymised(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 0).await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
}

#[when(regex = r#"^the player "([^"]*)"(?: of the team "[^"]*")? is kept as anonymised$"#)]
async fn kept_as_anonymised(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 0).await;
}

#[when(expr = "the player {string} of {string} is kept as anonymised")]
async fn kept_as_anonymised_in(world: &mut Anonymising, name: String, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let player = world
        .players
        .iter()
        .find(|(called, player)| *called == name && player.tournament == stream)
        .map_or_else(
            || panic!("{tournament} has no player called {name}."),
            |(_, player)| player.clone(),
        );
    world
        .append(&stream, vec![Anonymising::anonymising_of(&player)])
        .await;
    world.last_player = Some(player);
}

/// Keeps the anonymising of the last player anonymised again, as the tournament would not, since
/// it records nothing for a player anonymised already.
#[when(expr = "the anonymising of the player is kept again, going around the tournament")]
async fn kept_again(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    world
        .append(
            &player.tournament.clone(),
            vec![Anonymising::anonymising_of(&player)],
        )
        .await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
}

#[when(expr = "the player {string} is anonymised expecting the stream to have been added to")]
async fn anonymised_expecting_more(world: &mut Anonymising, name: String) {
    world.anonymise(&name, 1).await;
}

#[when(expr = "what the tournament recorded is kept")]
async fn recorded_kept(world: &mut Anonymising) {
    let player = world.last_player.clone().expect("a player");
    let recorded = std::mem::take(&mut world.recorded);
    world.append(&player.tournament, recorded).await;
    assert!(world.refusal.is_none(), "{:?}", world.refusal);
    let version = i32::try_from(world.versions[&player.tournament]).expect("a version");
    world.updated = Some((player.tournament, version - 1));
}

#[given(expr = "the read models are rebuilt")]
#[when(expr = "the read models are rebuilt")]
async fn rebuilt(world: &mut Anonymising) {
    let unit_of_work = world.unit_of_work().await;
    let rebuild = ReadModelsRebuild::new(
        Arc::clone(&unit_of_work),
        Anonymising::store(&unit_of_work),
        Arc::new(KeyedEmailAddressHasher::new(KEY)),
        KEY,
    );
    rebuild.rebuild(&mut Untold).await.expect("rebuilt");
}

#[when(expr = "the players of {string} are read back")]
async fn players_read_back(world: &mut Anonymising, tournament: String) {
    let stream = world.tournament_called(&tournament);
    let pool = world.database().await.pool();
    world.held = Some(
        sqlx::query_scalar("select name from tournament_players where tournament_id = $1")
            .bind(stream)
            .fetch_all(&pool)
            .await
            .expect("read"),
    );
}

/// Keeps the anonymising of the `side` side of the pair kept as `name`, holding what the tournament
/// calls the pair then, as the tournament records it.
///
/// # Panics
///
/// Where no player called `name` was kept, or their name is not a pair's, or keeping is refused.
#[given(regex = r#"^the (first|second) side of the player "([^"]*)" is kept as anonymised$"#)]
#[when(regex = r#"^the (first|second) side of the player "([^"]*)" is kept as anonymised$"#)]
async fn side_kept_as_anonymised(world: &mut Anonymising, side: String, name: String) {
    let player = world.player(&name);
    let side = PairSide::from_written(&side).expect("a side");
    let called = anonymised_on_side(&name, uuid_of(&player.id), side).expect("a pair's name");
    let stream = player.tournament.clone();
    world
        .append(
            &stream,
            vec![event(
                "tournament-player-anonymised",
                &json!({ "playerId": player.id, "name": called }),
            )],
        )
        .await;
    world.last_player = Some(player);
}
