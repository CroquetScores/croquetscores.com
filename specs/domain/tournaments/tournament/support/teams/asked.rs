//! The steps of the tournament's features about its teams, in `support/teams.rs`: what is asked of
//! a team and its players: updated, archived, moved, changed and added.

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::{given, when};

use super::{PlayerSaid, Tournaments, code_of, direction_of, team_or_new, team_ref_of};

use super::{
    add_team_now, add_team_player_now, short_name_for, team_id_of, team_named, team_player_id_of,
    team_player_or_new, team_player_world_ranking_name, update_team_now,
};

/// Asks the tournament to add the team `name`, as the scenario said it is to be.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or the scenario gave the team an id that is not a team id; or where the domain panics on
/// adding it, which `Tournament::add_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is added")]
fn the_team_is_added(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team);
    world.ask(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

/// Asks the tournament to update the team `name` with what the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or the tournament has no team called `name`; or where the domain panics on updating it,
/// which `Tournament::update_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is updated")]
fn the_team_is_updated(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team_update);
    world.ask(|tournament, by, at| {
        let team = team_named(tournament, &name);
        update_team_now(tournament, &team, &said, by, at)
    });
}

/// Asks the tournament to update the team known by `id` with what the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or `id` is not a team id; or where the domain panics on updating it, which
/// `Tournament::update_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is updated by its id")]
fn the_team_is_updated_by_its_id(world: &mut Tournaments, id: String) {
    let said = std::mem::take(&mut world.team_update);
    world.ask(|tournament, by, at| {
        let name = said.name.clone().unwrap_or_else(|| "Australia".to_owned());
        let short = said.short.clone().unwrap_or_else(|| short_name_for(&name));
        tournament
            .update_team(
                &team_id_of(&id),
                &TeamDetails {
                    name: &name,
                    short_name: &short,
                    flag: said.flag.as_deref(),
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Asks the tournament to archive the team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or the tournament has no team called `name`; or where the domain panics on archiving it,
/// which `Tournament::archive_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is archived")]
fn the_team_is_archived(world: &mut Tournaments, name: String) {
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament.archive_team(&id, by, at).map_err(code_of)
    });
}

/// Asks the tournament to archive the team known by `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or `id` is not a team id; or where the domain panics on archiving it, which
/// `Tournament::archive_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is archived by its id")]
fn the_team_is_archived_by_its_id(world: &mut Tournaments, id: String) {
    world.ask(|tournament, by, at| {
        tournament
            .archive_team(&team_id_of(&id), by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to restore the team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or the tournament has no team called `name`; or where the domain panics on restoring it,
/// which `Tournament::restore_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is restored")]
fn the_team_is_restored(world: &mut Tournaments, name: String) {
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament.restore_team(&id, by, at).map_err(code_of)
    });
}

/// Asks the tournament to restore the team known by `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or `id` is not a team id; or where the domain panics on restoring it, which
/// `Tournament::restore_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team {string} is restored by its id")]
fn the_team_is_restored_by_its_id(world: &mut Tournaments, id: String) {
    world.ask(|tournament, by, at| {
        tournament
            .restore_team(&team_id_of(&id), by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to move the team `name` up or down, as `direction` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or the tournament has no team called `name`; or where the domain panics on moving it,
/// which `Tournament::move_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the team "([^"]*)" is moved (up|down)$"#)]
fn the_team_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let direction = direction_of(&direction);
    world.ask(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament
            .move_team(&id, direction, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to move the team known by `id` up or down, as `direction` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says, or `id` is not a team id; or where the domain panics on moving it, which
/// `Tournament::move_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the team "([^"]*)" is moved (up|down) by its id$"#)]
fn the_team_is_moved_by_its_id(world: &mut Tournaments, id: String, direction: String) {
    let direction = direction_of(&direction);
    world.ask(|tournament, by, at| {
        tournament
            .move_team(&team_id_of(&id), direction, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to add the player `name` to the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; where the tournament has no team called `team`, or the scenario gave the player an id that
/// is not a team player id; or where the domain panics on adding them, which
/// `Tournament::add_team_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is added to the team {string}")]
fn the_player_is_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let said = world.player.clone();
    let id = world.team_player.id.clone();
    world.ask(|tournament, by, at| {
        let team = team_named(tournament, &team);
        add_team_player_now(tournament, &team, &name, id.as_deref(), &said, by, at)
    });
}

/// Asks the tournament to update, archive, restore or move the player `name` of the team `team`,
/// as `what` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as
/// `Tournaments::ask` says; or where the domain panics on the change, as `TeamPlayerChange::ask`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (updated|archived|restored|anonymised|moved up|moved down)$"#
)]
fn the_team_player_is_changed(world: &mut Tournaments, name: String, team: String, what: String) {
    let has_games = world
        .team_players_with_games
        .contains(&format!("{team}/{name}"));
    let said = world.player_update.clone();
    world.ask(|tournament, by, at| {
        let (team_id, found) = team_or_new(tournament, &team);
        let player_id = team_player_or_new(found.as_ref(), &name);
        let existing = team_player_world_ranking_name(found.as_ref(), &name);
        TeamPlayerChange {
            team_id: &team_id,
            player_id: &player_id,
            name: &name,
            said: &said,
            existing: existing.as_deref(),
            what: &what,
            has_games,
        }
        .ask(tournament, by, at)
    });
}

/// Asks the tournament to update, archive, restore or move the team player known by `id`, of the
/// team known by `team`, as `what` says.
///
/// # Panics
///
/// Where `id` is not a team player id; where the scenario has no tournament, or named no moment or
/// nobody to ask, as `Tournaments::ask` says; or where the domain panics on the change, as
/// `TeamPlayerChange::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (updated|archived|restored|anonymised|moved up|moved down) by their ids?$"#
)]
fn the_team_player_is_changed_by_their_id(
    world: &mut Tournaments,
    id: String,
    team: String,
    what: String,
) {
    let player_id = team_player_id_of(&id);
    let has_games = world
        .team_players_with_games
        .contains(&format!("{team}/{id}"));
    let said = world.player_update.clone();
    world.ask(|tournament, by, at| {
        let team_id = team_ref_of(tournament, &team);
        // What the update does not say is the player's own, read from whichever player the id
        // is. Where the team has no such player there is nothing of theirs to keep, and the domain
        // refuses the id before it reads the name, so no name is given.
        let (name, existing) = tournament
            .teams()
            .into_iter()
            .find(|team| team.id() == &team_id)
            .and_then(|team| {
                team.players()
                    .into_iter()
                    .find(|player| player.id() == &player_id)
            })
            .map_or((String::new(), None), |player| {
                (
                    player.name().to_string(),
                    player.world_ranking_name().map(ToString::to_string),
                )
            });
        TeamPlayerChange {
            team_id: &team_id,
            player_id: &player_id,
            name: &name,
            said: &said,
            existing: existing.as_deref(),
            what: &what,
            has_games,
        }
        .ask(tournament, by, at)
    });
}

/// Asks the tournament to update the player `name` of the team `team` as a player of the team
/// `other`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; or where the domain panics on the update, which `Tournament::update_team_player` says
/// never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" is updated as a player of the team "([^"]*)"$"#
)]
fn the_team_player_is_updated_as_a_player_of_the_team(
    world: &mut Tournaments,
    name: String,
    team: String,
    other: String,
) {
    world.ask(|tournament, by, at| {
        let (_, found) = team_or_new(tournament, &team);
        let player_id = team_player_or_new(found.as_ref(), &name);
        let (other_id, _) = team_or_new(tournament, &other);
        tournament
            .update_team_player(
                &other_id,
                &player_id,
                &TeamPlayerDetails {
                    name: &name,
                    world_ranking_name: None,
                    world_ranking_player_id: None,
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Asks the tournament to add the player `name` to the team known by `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; or where the domain panics on adding them, which `Tournament::add_team_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player {string} is added to the team {string} by its id")]
fn the_player_is_added_to_the_team_by_its_id(world: &mut Tournaments, name: String, team: String) {
    let world_ranking_name = world.player.world_ranking_name.clone();
    let world_ranking_player_id = world.player.world_ranking_player_id.clone();
    world.ask(|tournament, by, at| {
        let team_id = team_ref_of(tournament, &team);
        tournament
            .add_team_player(
                &team_id,
                &TeamPlayerId::mint(),
                &TeamPlayerDetails {
                    name: &name,
                    world_ranking_name: world_ranking_name.as_deref(),
                    world_ranking_player_id: world_ranking_player_id.as_deref(),
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

#[given(expr = "the update has the team fly the flag {string}")]
fn the_update_has_the_team_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.team_update.flag = Some(flag);
}

/// Asks the tournament to change the world ranking name of the player `name` of the team `team` to
/// `changed`.
///
/// # Panics
///
/// Where the scenario has no tournament, or named no moment or nobody to ask, as `Tournaments::ask`
/// says; or where the domain panics on changing it, which
/// `Tournament::change_team_player_world_ranking_name` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the world ranking name of the player "([^"]*)" of the team "([^"]*)" is changed to "([^"]*)"$"#
)]
fn the_world_ranking_name_of_the_team_player_is_changed(
    world: &mut Tournaments,
    name: String,
    team: String,
    changed: String,
) {
    let tie = world.change_ties_to.clone();
    world.ask(|tournament, by, at| {
        let (team_id, found) = team_or_new(tournament, &team);
        let player_id = team_player_or_new(found.as_ref(), &name);
        tournament
            .change_team_player_world_ranking_name(
                &team_id,
                &player_id,
                &changed,
                tie.as_deref(),
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// One change to a team player, as a step asks it: the player of the team, the name they are known
/// by, what the scenario's update says and the world ranking name they already have, which change
/// the step names, and whether they have played games.
pub(super) struct TeamPlayerChange<'a> {
    pub(super) team_id: &'a TeamId,
    pub(super) player_id: &'a TeamPlayerId,
    pub(super) name: &'a str,
    pub(super) said: &'a PlayerSaid,
    existing: Option<&'a str>,
    what: &'a str,
    has_games: bool,
}

impl TeamPlayerChange<'_> {
    /// The change asked of `tournament` as whoever asks, and refused as it is.
    ///
    /// # Panics
    ///
    /// Where the domain panics on the change, which `Tournament::update_team_player`,
    /// `Tournament::archive_team_player`, `Tournament::restore_team_player`,
    /// `Tournament::anonymise_team_player` and `Tournament::move_team_player` each say never
    /// happens in practice.
    fn ask(&self, tournament: &mut Tournament, by: &Asker, at: ReadOnlyDate) -> Result<(), String> {
        let Self {
            team_id,
            player_id,
            name,
            said,
            existing,
            what,
            has_games,
        } = *self;
        let outcome = match what {
            // An update says the ranking
            // name it is given, and
            // otherwise the one the player
            // has.
            "updated" => tournament.update_team_player(
                team_id,
                player_id,
                &TeamPlayerDetails {
                    name: said.name.as_deref().unwrap_or(name),
                    world_ranking_name: said.world_ranking_name.as_deref().or(existing),
                    world_ranking_player_id: said.world_ranking_player_id.as_deref(),
                },
                by,
                at,
            ),
            "archived" => tournament.archive_team_player(team_id, player_id, has_games, by, at),
            "restored" => tournament.restore_team_player(team_id, player_id, by, at),
            "anonymised" => tournament.anonymise_team_player(team_id, player_id, by, at),
            "moved up" => tournament.move_team_player(team_id, player_id, Direction::Up, by, at),
            _ => tournament.move_team_player(team_id, player_id, Direction::Down, by, at),
        };
        outcome.map_err(code_of)
    }
}
