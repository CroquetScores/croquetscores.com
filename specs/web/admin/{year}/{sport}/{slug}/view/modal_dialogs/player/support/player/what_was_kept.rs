//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: what was kept.

use crate::support::on_pages::tournament_page::{eventually, retried, settled};
use crate::support::on_pages::world_ranking_players::world_ranking_player_id;
use crate::support::running::kept::{KeptPlayer, kept_of};
use crate::support::world::WebWorld;
use cucumber::then;

async fn players_of(world: &WebWorld, tournament: &str) -> Vec<KeptPlayer> {
    kept_of(world, tournament).await.players
}

/// The player of `tournament` called `name`, as it is kept now.
///
/// # Errors
///
/// Where `tournament` has no such player.
pub async fn player_called(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptPlayer, String> {
    players_of(world, tournament)
        .await
        .into_iter()
        .find(|player| player.name == name)
        .ok_or_else(|| format!("{tournament} has no player {name}."))
}

// What is kept of a player, once it is as the scenario says: the tab settled, where there is one,
// then asked again until it is. The API's scenarios ask it too, and they have no browser.
async fn kept_as<T: PartialEq + std::fmt::Debug>(
    world: &WebWorld,
    tournament: &str,
    name: &str,
    part: impl Fn(&KeptPlayer) -> T,
    wanted: T,
) {
    if world.page.is_some() {
        settled(world).await;
    }
    retried(|| async {
        let player = player_called(world, tournament, name).await?;
        let found = part(&player);
        if found == wanted {
            Ok(())
        } else {
            Err(format!("{name} of {tournament} is kept with {found:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} has the player {string}")]
async fn has_the_player(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        player_called(world, &tournament, &name).await.map(|_| ())
    })
    .await;
}

#[then(expr = "{string} does not have the player {string}")]
async fn does_not_have_the_player(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament).await;
        if players.iter().any(|player| player.name == name) {
            Err(format!("{tournament} has {name}."))
        } else {
            Ok(())
        }
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no players")]
async fn has_no_players(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament).await;
        if players.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} players.", players.len()))
        }
    })
    .await;
}

// What is represented is read as Cucumber reads a string, with a quote escaped inside it taken for
// the quote: cucumber-rs hands the step the words as they are written, backslashes and all.
#[then(expr = "the player {string} of {string} represents {string}")]
async fn the_player_represents(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    representing: String,
) {
    let representing = representing.replace("\\\"", "\"").replace("\\'", "'");
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.representing.clone(),
        Some(representing),
    )
    .await;
}

#[then(expr = "the player {string} of {string} has the handicap {string}")]
async fn the_player_has_the_handicap(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    handicap: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.handicap.clone(),
        Some(handicap),
    )
    .await;
}

#[then(expr = "the player {string} of {string} has the world ranking name {string}")]
async fn the_player_has_the_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_name: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_name.clone(),
        Some(world_ranking_name),
    )
    .await;
}

#[then(expr = "the player {string} of {string} is tied to the world ranking player {string}")]
async fn the_player_is_tied_to(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_player: String,
) {
    let id = world_ranking_player_id(&world_ranking_player, None).await;
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        Some(id),
    )
    .await;
}

#[then(
    expr = "the player {string} of {string} is tied to the world ranking player {string} from {string}"
)]
async fn the_player_is_tied_to_from(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_player: String,
    country: String,
) {
    let id = world_ranking_player_id(&world_ranking_player, Some(&country)).await;
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        Some(id),
    )
    .await;
}

#[then(expr = "the player {string} of {string} is tied to no world ranking player")]
async fn the_player_is_tied_to_nobody(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} has no world ranking name")]
async fn the_player_has_no_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_name.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} represents nothing")]
async fn the_player_represents_nothing(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.representing.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} flies the flag {string}")]
async fn the_player_flies_the_flag(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    flag: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.flag.clone(),
        Some(flag),
    )
    .await;
}

#[then(expr = "the player {string} of {string} flies no flag")]
async fn the_player_flies_no_flag(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.flag.clone(),
        None,
    )
    .await;
}
