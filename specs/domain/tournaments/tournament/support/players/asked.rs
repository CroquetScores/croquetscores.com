//! The steps of the tournament's features about its players, in `support/players.rs`: what is asked
//! of a player.

use super::{PlayerSaid, Tournaments, code_of, direction_of, position_of};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};
use cucumber::when;

use super::{player_id, player_named};

/// Asks the tournament to add the player `name`, as the scenario says the player is to be.
///
/// # Panics
///
/// Where the id the scenario gives the player is not a tournament player id, or the scenario has no
/// tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics on it,
/// which `Tournament::add_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is added")]
fn the_player_is_added(world: &mut Tournaments, name: String) {
    let said = world.player.clone();
    let id = said
        .id
        .as_deref()
        .map_or_else(TournamentPlayerId::mint, player_id);
    world.ask(|tournament, by, at| {
        tournament
            .add_player(
                id,
                &TournamentPlayerDetails {
                    name: &name,
                    representing: said.representing.as_deref(),
                    handicap: None,
                    flag: said.flag.as_deref(),
                    world_ranking_name: said.world_ranking_name.as_deref(),
                    world_ranking_player_id: said.world_ranking_player_id.as_deref(),
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// What `player` is, said again with what the scenario's update changes.
fn update_details<'a>(
    said: &'a PlayerSaid,
    player: Option<&'a TournamentPlayer>,
    flag: Option<&'a str>,
    name: &'a str,
) -> TournamentPlayerDetails<'a> {
    TournamentPlayerDetails {
        name: said.name.as_deref().unwrap_or(name),
        representing: said
            .representing
            .as_deref()
            .or(player.and_then(TournamentPlayer::representing)),
        handicap: said
            .handicap
            .as_deref()
            .or(player.and_then(TournamentPlayer::handicap)),
        flag: said.flag.as_deref().or(flag),
        world_ranking_name: said.world_ranking_name.as_deref(),
        // Said again only where the update says it, as a dialog sends it only where it was
        // chosen: an update that does not says the player is tied to nobody.
        world_ranking_player_id: said.world_ranking_player_id.as_deref(),
    }
}

/// Asks the tournament to update the player known by `id` as the scenario's update says, keeping
/// what it does not say as that player has it.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::update_player` says never happens in practice.
fn update_the_player(world: &mut Tournaments, id: &TournamentPlayerId) {
    let said = world.player_update.clone();
    world.ask(|tournament, by, at| {
        // The player is read from the tournament in hand, whichever player the id is, so that an
        // update by id keeps what that player has rather than what another does. Where the
        // tournament has no such player there is nothing of theirs to keep, and the domain refuses
        // the id before it reads the name, so no name is given.
        let player = tournament
            .players()
            .into_iter()
            .find(|player| player.id() == id)
            .cloned();
        let name = player
            .as_ref()
            .map_or_else(String::new, |player| player.name().to_string());
        let flag = player
            .as_ref()
            .and_then(|player| player.flag().map(ToString::to_string));
        let world_ranking_name = player
            .as_ref()
            .and_then(|player| player.world_ranking_name().map(ToString::to_string));
        let mut details = update_details(&said, player.as_ref(), flag.as_deref(), &name);
        details.world_ranking_name = said
            .world_ranking_name
            .as_deref()
            .or(world_ranking_name.as_deref());
        tournament
            .update_player(id, &details, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to update the player `name` as the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no player called `name`, or as
/// `update_the_player` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is updated")]
fn the_player_is_updated(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    update_the_player(world, &id);
}

/// Asks the tournament to update the player known by `id` as the scenario's update says.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or as `update_the_player` does.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is updated by their id")]
fn the_player_is_updated_by_their_id(world: &mut Tournaments, id: String) {
    update_the_player(world, &player_id(&id));
}

/// Asks the tournament to anonymise the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is anonymised")]
fn the_player_is_anonymised(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    world.ask(|tournament, by, at| tournament.anonymise_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to anonymise the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment,
/// or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::anonymise_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is anonymised by their id")]
fn the_player_is_anonymised_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| tournament.anonymise_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to archive the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::archive_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is archived")]
fn the_player_is_archived(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let has_games = world.players_with_games.contains(&name);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, has_games, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to archive the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::archive_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is archived by their id")]
fn the_player_is_archived_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .archive_player(&id, false, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to restore the player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::restore_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is restored")]
fn the_player_is_restored(world: &mut Tournaments, name: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    world.ask(|tournament, by, at| tournament.restore_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to restore the player known by `id`.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::restore_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is restored by their id")]
fn the_player_is_restored_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| tournament.restore_player(&id, by, at).map_err(code_of));
}

/// Asks the tournament to move the player `name` up or down.
///
/// # Panics
///
/// Where the tournament has no player called `name`, or the scenario has no tournament, names no
/// moment, or names nobody to ask, as `ask` says; or the domain panics on it, which
/// `Tournament::move_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is moved (up|down)$"#)]
fn the_player_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let direction = direction_of(&direction);
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, direction, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to put the player `name` in the place `ordinal` names among those in use.
///
/// # Panics
///
/// Where the tournament has no player called `name`, `ordinal` names no place, or the scenario has
/// no tournament, names no moment, or names nobody to ask, as `ask` says; or the domain panics on
/// it, which `Tournament::place_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#)]
fn the_player_is_put_in_the_place(world: &mut Tournaments, name: String, ordinal: String) {
    let id = player_named(world.tournament(), &name).id().clone();
    let place = i64::try_from(position_of(&ordinal) + 1).expect("five places fit");
    world.ask(|tournament, by, at| tournament.place_player(&id, place, by, at).map_err(code_of));
}

/// Asks the tournament to move the player known by `id` up.
///
/// # Panics
///
/// Where `id` is not a tournament player id, or the scenario has no tournament, names no moment, or
/// names nobody to ask, as `ask` says; or the domain panics on it, which `Tournament::move_player`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is moved up by their id")]
fn the_player_is_moved_up_by_their_id(world: &mut Tournaments, id: String) {
    let id = player_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .move_player(&id, Direction::Up, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to change the world ranking name of the player `name` to `changed`.
///
/// # Panics
///
/// Where the scenario has no tournament, names no moment, or names nobody to ask, as `ask` says; or
/// the domain panics on it, which `Tournament::change_world_ranking_name` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the world ranking name of the player {string} is changed to {string}")]
fn the_world_ranking_name_of_the_player_is_changed_to(
    world: &mut Tournaments,
    name: String,
    changed: String,
) {
    // A player there is not is found by a name the tournament has no player of, and so by an
    // id it has none of.
    let id = world
        .tournament()
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map_or_else(TournamentPlayerId::mint, |player| player.id().clone());
    let tie = world.change_ties_to.clone();
    world.ask(|tournament, by, at| {
        tournament
            .change_world_ranking_name(&id, &changed, tie.as_deref(), by, at)
            .map_err(code_of)
    });
}
