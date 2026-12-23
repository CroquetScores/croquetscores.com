//! The steps of a tournament's teams, their players and its competitions, in
//! `support/read_models/in_tournaments.rs`: its teams and their players.

use crate::held_tournaments::{HeldTournaments, TeamMade, TeamPlayerMade};
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use cucumber::{given, when};
use serde_json::json;

/// Adds the team `name` to `tournament` with the short name `short`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the read models
/// do not take what it records, as `HeldTournaments::done_to` says. Where `add_the_team` does, as
/// it says.
#[given(expr = "the team {string} is added to {string} with the short name {string}")]
async fn team_added(world: &mut HeldTournaments, name: String, tournament: String, short: String) {
    add_the_team(world, name, tournament, short, None).await;
}

/// Adds the team `name` to `tournament` with the short name `short`, flying the flag `flag`.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the read models
/// do not take what it records, as `HeldTournaments::done_to` says. Where `add_the_team` does, as
/// it says.
#[given(
    expr = "the team {string} is added to {string} with the short name {string}, flying the flag {string}"
)]
async fn team_added_flying(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
    flag: String,
) {
    add_the_team(world, name, tournament, short, Some(flag)).await;
}

/// The team `name` added to `tournament` with the short name `short`, flying `flag` where there is
/// one.
///
/// # Panics
///
/// As `done_to` does: where no tournament called `tournament` was created, it refuses the change,
/// or the read models do not take what it records. Otherwise never in practice: only where
/// `Tournament::add_team` does, and it says why it does not.
async fn add_the_team(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
    flag: Option<String>,
) {
    let team = TeamMade {
        called: name.clone(),
        name,
        tournament: tournament.clone(),
        id: TeamId::mint(),
        short_name: short,
    };
    world.in_it.teams.push(team.clone());
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.name,
                short_name: &team.short_name,
                flag: flag.as_deref(),
            };
            each.add_team(&team.id, &details, by, at)
        })
        .await;
}

/// Adds the team `name` to `tournament` by an event that writes its order as `order`, as an event
/// kept by an older version of the site, or by a fault, could write it: the tournament itself only
/// ever writes a whole number. Whether the read models took it is kept, and not thrown, so that a
/// scenario can say it was refused.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the change, or the database
/// cannot be reached, as `HeldTournaments::try_append_event_to` says; or where the event cannot be
/// read back from what it says once its order is rewritten, which is a fault in the step.
/// Otherwise never in practice: only where `Tournament::add_team` does, and it says why it does
/// not.
#[given(expr = "the team {string} is added to {string} with its order written as {float}")]
#[when(expr = "the team {string} is added to {string} with its order written as {float}")]
async fn team_added_with_its_order_written_as(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    order: f64,
) {
    let team = TeamMade {
        called: name.clone(),
        name,
        tournament: tournament.clone(),
        id: TeamId::mint(),
        short_name: "AUS".to_owned(),
    };
    let mut each = world.the_tournament(&tournament);
    let by = Asker::Account(world.creator_of(&tournament));
    let details = TeamDetails {
        name: &team.name,
        short_name: &team.short_name,
        flag: None,
    };
    each.add_team(&team.id, &details, &by, HeldTournaments::moment())
        .unwrap_or_else(|failure| panic!("{tournament} refused it: {}", failure.code()));
    let added = each.hand_over().pop().expect("the team added");
    let mut data = added.data();
    data["order"] = json!(order);
    let written = Event::from_stored(added.name(), &data).expect("an event");
    let projected = world.try_append_event_to(&tournament, written).await;
    // A team the read models refused is not one the scenario can go on to name.
    if projected.is_ok() {
        world.in_it.teams.push(team);
    }
    world.projected = Some(projected.map_err(|failure| failure.to_string()));
}

// Called by the name it was added with from here on, as a scenario goes on calling it.
/// Renames the team `name` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Where `team_updated` does, as it says.
#[given(expr = "the team {string} of {string} is renamed {string}")]
async fn team_renamed(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    renamed: String,
) {
    world.the_team_made(&name, &tournament).called = renamed;
    world.team_updated(&name, &tournament).await;
}

/// Gives the team `name` of `tournament` the short name `short`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Where `team_updated` does, as it says.
#[given(expr = "the team {string} of {string} is given the short name {string}")]
async fn team_given_the_short_name(
    world: &mut HeldTournaments,
    name: String,
    tournament: String,
    short: String,
) {
    world.the_team_made(&name, &tournament).short_name = short;
    world.team_updated(&name, &tournament).await;
}

/// Archives the team `name` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_team` does, and it says why it does not.
#[given(expr = "the team {string} of {string} is archived")]
async fn team_archived(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.archive_team(&id, by, at))
        .await;
}

/// Restores the team `name` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_team` does, and it says why it does not.
#[given(expr = "the team {string} of {string} is restored")]
async fn team_restored(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| each.restore_team(&id, by, at))
        .await;
}

/// Moves the team `name` of `tournament` up.
///
/// # Panics
///
/// Where `tournament` has no team called `name`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where `Tournament::move_team`
/// does, and it says why it does not.
#[given(expr = "the team {string} of {string} is moved up")]
async fn team_moved_up(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.the_team_made(&name, &tournament).id.clone();
    world
        .done_to(&tournament, |each, by, at| {
            each.move_team(&id, Direction::Up, by, at)
        })
        .await;
}

/// Adds the player `name` to the team `team` of `tournament`.
///
/// # Panics
///
/// Where `tournament` has no team called `team`, or no tournament called `tournament` was created,
/// it refuses the change, or the read models do not take what it records, as
/// `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::add_team_player` does, and it says why it does not.
#[given(expr = "the player {string} is added to the team {string} of {string}")]
async fn team_player_added(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = TeamPlayerMade {
        name,
        team_id: world.the_team_made(&team, &tournament).id.clone(),
        team,
        tournament: tournament.clone(),
        id: TeamPlayerId::mint(),
    };
    world.in_it.team_players.push(player.clone());
    // Tied as a tournament's player the scenario said is to be tied, since a player is said to be
    // tied by their name whichever they are added to.
    let tie = world
        .player_to_be
        .iter()
        .find(|(each, _)| *each == player.name)
        .and_then(|(_, to_be)| to_be["worldRankingPlayerId"].as_str().map(str::to_owned));
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &player.name,
                world_ranking_name: None,
                world_ranking_player_id: tie.as_deref(),
            };
            each.add_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

/// Renames the player `name` of the team `team` of `tournament` to `renamed`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::update_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is renamed {string}")]
async fn team_player_renamed(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
    renamed: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let details = TeamPlayerDetails {
                name: &renamed,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            each.update_team_player(&player.team_id, &player.id, &details, by, at)
        })
        .await;
}

/// Archives the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::archive_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is archived")]
async fn team_player_archived(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.archive_team_player(&player.team_id, &player.id, false, by, at)
        })
        .await;
}

/// Restores the player `name` of the team `team` of `tournament`.
///
/// # Panics
///
/// Where no player called `name` was added to the team `team` of `tournament`, or no tournament
/// called `tournament` was created, it refuses the change, or the read models do not take what it
/// records, as `HeldTournaments::done_to` says. Otherwise never in practice: only where
/// `Tournament::restore_team_player` does, and it says why it does not.
#[given(expr = "the player {string} of the team {string} of {string} is restored")]
async fn team_player_restored(
    world: &mut HeldTournaments,
    name: String,
    team: String,
    tournament: String,
) {
    let player = world.the_team_player_made(&name, &team, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.restore_team_player(&player.team_id, &player.id, by, at)
        })
        .await;
}
