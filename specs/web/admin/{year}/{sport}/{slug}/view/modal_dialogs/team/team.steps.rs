//! The team dialog (`team.feature`), and the team player dialog on a team's page
//! (`team_player.feature`). What they share with the player dialog, being modal dialogs of the
//! same kind, is said once for all in `player.steps.rs`; these are what they add: what a field is
//! described by, and what was kept.
use cucumber::then;

use crate::support::locales::words::words_for;
use crate::support::on_pages::modal_dialog::field_of;
use crate::support::on_pages::tournament_page::{eventually, retried, settled};
use crate::support::on_pages::world_ranking_players::world_ranking_player_id;
use crate::support::running::kept::{KeptTeam, kept_of};
use crate::support::world::WebWorld;

// Read from what the field is described by, which is what a screen reader reads out with it, so
// that words said somewhere else on the page do not count as said of the field.
#[then(expr = "{string} is described by the words for {string}")]
async fn is_described_by_the_words_for(world: &mut WebWorld, label: String, key: String) {
    let words = words_for(&key);
    let field = field_of(world, &label);
    field
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog does not ask for {label}: {failure}"));
    let described = field
        .get_attribute("aria-describedby")
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be read: {failure}"))
        .unwrap_or_default();
    let mut said = Vec::new();
    for id in described.split(' ').filter(|id| !id.is_empty()) {
        said.push(
            world
                .page()
                .locator(format!("#{id}"))
                .inner_text()
                .await
                .unwrap_or_else(|failure| panic!("#{id} could not be read: {failure}"))
                .trim()
                .to_owned(),
        );
    }
    assert!(
        said.iter().any(|each| each == words),
        "{label} is described by {said:?}."
    );
}

// What was kept ------------------------------------------------------------------

async fn teams_of(world: &WebWorld, tournament: &str) -> Vec<KeptTeam> {
    kept_of(world, tournament).await.teams
}

/// The team of `tournament` called `name`, as it is kept now, or what was found wrong where it
/// has none, for a check that is asked again until it is satisfied.
async fn team_called(world: &WebWorld, tournament: &str, name: &str) -> Result<KeptTeam, String> {
    teams_of(world, tournament)
        .await
        .into_iter()
        .find(|team| team.name == name)
        .ok_or_else(|| format!("{tournament} has no team {name}."))
}

#[then(expr = "{string} has the team {string}")]
async fn has_the_team(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        team_called(world, &tournament, &name).await.map(|_| ())
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no teams")]
async fn has_no_teams(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let teams = teams_of(world, &tournament).await;
        if teams.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} teams.", teams.len()))
        }
    })
    .await;
}

#[then(expr = "the team {string} of {string} is known for short as {string}")]
async fn the_team_of_is_known_for_short_as(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    short_name: String,
) {
    let world = &*world;
    eventually(world, || async {
        let team = team_called(world, &tournament, &name).await?;
        if team.short_name == short_name {
            Ok(())
        } else {
            Err(format!("{name} is known for short as {}.", team.short_name))
        }
    })
    .await;
}

#[then(expr = "the team {string} of {string} flies the flag {string}")]
async fn the_team_of_flies_the_flag(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    flag: String,
) {
    let world = &*world;
    eventually(world, || async {
        let team = team_called(world, &tournament, &name).await?;
        if team.flag.as_deref() == Some(flag.as_str()) {
            Ok(())
        } else {
            Err(format!("{name} flies {:?}.", team.flag))
        }
    })
    .await;
}

#[then(expr = "the team {string} of {string} flies no flag")]
async fn the_team_of_flies_no_flag(world: &mut WebWorld, name: String, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let team = team_called(world, &tournament, &name).await?;
        match team.flag {
            None => Ok(()),
            Some(flag) => Err(format!("{name} flies {flag}.")),
        }
    })
    .await;
}

async fn players_of(world: &WebWorld, tournament: &str, team: &str) -> Result<Vec<String>, String> {
    Ok(team_called(world, tournament, team)
        .await?
        .players
        .into_iter()
        .map(|player| player.name)
        .collect())
}

#[then(expr = "the team {string} of {string} has the player {string}")]
async fn the_team_of_has_the_player(
    world: &mut WebWorld,
    team: String,
    tournament: String,
    name: String,
) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament, &team).await?;
        if players.contains(&name) {
            Ok(())
        } else {
            Err(format!("{team} has {players:?}."))
        }
    })
    .await;
}

#[then(
    expr = "the player {string} of the team {string} of {string} has the world ranking name {string}"
)]
async fn the_player_of_the_team_of_has_the_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    team: String,
    tournament: String,
    world_ranking_name: String,
) {
    let world = &*world;
    eventually(world, || async {
        let player = team_called(world, &tournament, &team)
            .await?
            .players
            .into_iter()
            .find(|each| each.name == name)
            .ok_or_else(|| format!("{team} has no player {name}."))?;
        if player.world_ranking_name.as_deref() == Some(world_ranking_name.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "{name} has the world ranking name {:?}.",
                player.world_ranking_name
            ))
        }
    })
    .await;
}

// The world ranking player the player `name` of the team `team` is kept tied to, once it is the
// one wanted: asked again until it is, since what a dialog sends is kept a moment after. The tab is
// settled first where there is one: the API's scenarios ask it too, and they have no browser.
async fn team_player_tied_as(
    world: &WebWorld,
    name: &str,
    team: &str,
    tournament: &str,
    wanted: Option<String>,
) {
    if world.page.is_some() {
        settled(world).await;
    }
    retried(|| async {
        let player = team_called(world, tournament, team)
            .await?
            .players
            .into_iter()
            .find(|each| each.name == name)
            .ok_or_else(|| format!("{team} has no player {name}."))?;
        if player.world_ranking_player_id == wanted {
            Ok(())
        } else {
            Err(format!(
                "{name} is tied to {:?}.",
                player.world_ranking_player_id
            ))
        }
    })
    .await;
}

#[then(
    expr = "the player {string} of the team {string} of {string} is tied to the world ranking player {string}"
)]
async fn the_player_of_the_team_is_tied_to(
    world: &mut WebWorld,
    name: String,
    team: String,
    tournament: String,
    world_ranking_player: String,
) {
    let id = world_ranking_player_id(&world_ranking_player, None).await;
    team_player_tied_as(world, &name, &team, &tournament, Some(id)).await;
}

#[then(
    expr = "the player {string} of the team {string} of {string} is tied to no world ranking player"
)]
async fn the_player_of_the_team_is_tied_to_nobody(
    world: &mut WebWorld,
    name: String,
    team: String,
    tournament: String,
) {
    team_player_tied_as(world, &name, &team, &tournament, None).await;
}

#[then(expr = "the team {string} of {string} does not have the player {string}")]
async fn the_team_of_does_not_have_the_player(
    world: &mut WebWorld,
    team: String,
    tournament: String,
    name: String,
) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament, &team).await?;
        if players.contains(&name) {
            Err(format!("{team} has {players:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the team {string} of {string} has no players")]
async fn the_team_of_has_no_players(world: &mut WebWorld, team: String, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament, &team).await?;
        if players.is_empty() {
            Ok(())
        } else {
            Err(format!("{team} has {players:?}."))
        }
    })
    .await;
}
