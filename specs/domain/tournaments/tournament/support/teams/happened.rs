//! The steps of the tournament's features about its teams, in `support/teams.rs`: what happened
//! to the stream's teams and their players before the scenario's command.

use croquetscores_domain::events::{
    Event, Number, TeamAdded, TeamMoved, TeamPlayerAdded, TeamPlayerMoved, TeamPlayersSpacedOut,
    TeamUpdated, TeamsSpacedOut,
};
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::team::Team;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use cucumber::given;

use super::{TeamSaid, Tournaments, code_of, team_player_named};

use super::{add_team_now, add_team_player_now, short_name_for, team_named, update_team_now};

#[given(expr = "the team is to be known for short as {string}")]
fn the_team_is_to_be_known_for_short_as(world: &mut Tournaments, short: String) {
    world.team.short = Some(short);
}

#[given(expr = "the team is to fly the flag {string}")]
fn the_team_is_to_fly_the_flag(world: &mut Tournaments, flag: String) {
    world.team.flag = Some(flag);
}

#[given(expr = "the team id {string}")]
fn the_team_id(world: &mut Tournaments, id: String) {
    world.team.id = Some(id);
}

/// Adds the team `name` to the tournament the stream makes, as the scenario said it is to be.
///
/// # Panics
///
/// Where the scenario gave the team an id that is not a team id, or as `Tournaments::happened`
/// says: where the stream makes no tournament, or the team is refused; or where the domain panics
/// on adding it, which `Tournament::add_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was added to it")]
fn the_team_was_added_to_it(world: &mut Tournaments, name: String) {
    let said = std::mem::take(&mut world.team);
    world.happened(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

/// Adds the team `name` to the tournament the stream makes, known by `id`.
///
/// # Panics
///
/// Where `id` is not a team id, or as `Tournaments::happened` says: where the stream makes no
/// tournament, or the team is refused; or where the domain panics on adding it, which
/// `Tournament::add_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was added to it as {string}")]
fn the_team_was_added_to_it_as(world: &mut Tournaments, name: String, id: String) {
    let mut said = std::mem::take(&mut world.team);
    said.id = Some(id);
    world.happened(|tournament, by, at| add_team_now(tournament, &name, &said, by, at));
}

/// A team kept as adding it would not have made it: its order is given, and it is the last.
///
/// # Panics
///
/// Where the scenario named no account or no moment, or the first three letters of `name` have no
/// letter or digit to make a slug of.
#[given(expr = "the team {string} was kept as added as {string}")]
fn the_team_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = world.kept_by();
    let short = short_name_for(&name);
    let slug = Slug::from_name(&short)
        .expect("a short name makes a slug")
        .to_string();
    world.push_kept(Event::TeamAdded(TeamAdded {
        created_by: by,
        occurred_at: at,
        team_id: id,
        name,
        short_name: short,
        flag: None,
        slug,
        order: Number::from(30_000),
    }));
}

/// Archives the team `name` of the tournament the stream makes.
///
/// # Panics
///
/// Where the tournament has no team called `name`, or as `Tournaments::happened` says: where the
/// stream makes no tournament, or archiving it is refused; or where the domain panics on archiving
/// it, which `Tournament::archive_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was archived")]
fn the_team_was_archived(world: &mut Tournaments, name: String) {
    world.happened(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament.archive_team(&id, by, at).map_err(code_of)
    });
}

/// Restores the team `name` of the tournament the stream makes.
///
/// # Panics
///
/// Where the tournament has no team called `name`, or as `Tournaments::happened` says: where the
/// stream makes no tournament, or restoring it is refused; or where the domain panics on restoring
/// it, which `Tournament::restore_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was restored")]
fn the_team_was_restored(world: &mut Tournaments, name: String) {
    world.happened(|tournament, by, at| {
        let id = team_named(tournament, &name).id().clone();
        tournament.restore_team(&id, by, at).map_err(code_of)
    });
}

/// Keeps the team `name` as moved to the order `order`, as nothing asked of the tournament would.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no team called `name`, or the scenario named no
/// account or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was moved to the order {int}")]
fn the_team_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let team = world.team_of(&name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamMoved(TeamMoved {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        order: Number::from(order),
    }));
}

/// Keeps the tournament's teams as spaced out, in the order they are in.
///
/// # Panics
///
/// Where the stream makes no tournament, or the scenario named no account or no moment.
#[given("the teams were spaced out")]
fn the_teams_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let mut all: Vec<Team> = tournament.teams().into_iter().cloned().collect();
    all.sort_by_key(Team::order);
    let team_ids = all.iter().map(|team| team.id().to_string()).collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamsSpacedOut(TeamsSpacedOut {
        created_by: by,
        occurred_at: at,
        team_ids,
    }));
}

/// Updates the team `name` of the tournament the stream makes to be called `called`.
///
/// # Panics
///
/// Where the tournament has no team called `name`, or as `Tournaments::happened` says: where the
/// stream makes no tournament, or the update is refused; or where the domain panics on updating it,
/// which `Tournament::update_team` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was updated to be called {string}")]
fn the_team_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let said = TeamSaid {
        name: Some(called),
        ..TeamSaid::default()
    };
    world.happened(|tournament, by, at| {
        let team = team_named(tournament, &name);
        update_team_now(tournament, &team, &said, by, at)
    });
}

/// A team's update kept as nothing asked of the tournament would have kept it: its short name and
/// flag are what it has.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no team called `name`, or the scenario named no
/// account or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team {string} was kept as updated to be called {string}")]
fn the_team_was_kept_as_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    called: String,
) {
    let team = world.team_of(&name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamUpdated(TeamUpdated {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        name: called,
        short_name: team.short_name().to_string(),
        flag: team.flag().map(ToString::to_string),
    }));
}

#[given(expr = "the update calls the team {string}")]
fn the_update_calls_the_team(world: &mut Tournaments, name: String) {
    world.team_update.name = Some(name);
}

#[given(expr = "the update has the team known for short as {string}")]
fn the_update_has_the_team_known_for_short_as(world: &mut Tournaments, short: String) {
    world.team_update.short = Some(short);
}

/// Adds the player `name` to the team `team` of the tournament the stream makes.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no team called `team`, the scenario named no
/// account or no moment, or the player is refused; or where the domain panics on adding them, which
/// `Tournament::add_team_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was added to the team {string}")]
fn the_player_was_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let said = world.player.clone();
    let team = world.team_of(&team);
    let by = world.by();
    let at = world.at();
    let tournament = world.rebuilt();
    let mut tournament = tournament.expect("a stream that makes a tournament");
    let made = add_team_player_now(&mut tournament, &team, &name, None, &said, &by, at);
    made.expect("a team player that can be added");
    world.later.extend(tournament.hand_over());
}

/// Says the rankings knew the player called `name` of the team called `team` by name as the
/// world ranking player renamed.
///
/// # Panics
///
/// Where the stream makes no tournament, or it has no such team or player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the rankings knew the player {string} of the team {string} by name as the world ranking player renamed"
)]
fn the_rankings_knew_the_team_player_by_name(world: &mut Tournaments, name: String, team: String) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let id = team_player_named(&team_named(&tournament, &team), &name)
        .id()
        .value()
        .to_owned();
    world.known_by_name.push(id);
}

/// Adds the player `name` to the team `team` of the tournament the stream makes, known by `id`.
///
/// # Panics
///
/// Where the tournament has no team called `team` or `id` is not a team player id, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or the player is refused; or
/// where the domain panics on adding them, which `Tournament::add_team_player` says never happens
/// in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was added to the team {string} as {string}")]
fn the_player_was_added_to_the_team_as(
    world: &mut Tournaments,
    name: String,
    team: String,
    id: String,
) {
    let said = world.player.clone();
    world.happened(|tournament, by, at| {
        let team = team_named(tournament, &team);
        add_team_player_now(tournament, &team, &name, Some(&id), &said, by, at)
    });
}

/// A player kept as adding them to a team keeps it: an order given, and a slug made from the name.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no team called `team`, the scenario named no
/// account or no moment, or `name` has no letter or digit to make a slug of.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} was kept as added to the team {string}")]
fn the_player_was_kept_as_added_to_the_team(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let (by, at) = world.kept_by();
    let slug = Slug::from_name(&name)
        .expect("a name makes a slug")
        .to_string();
    world.push_kept(Event::TeamPlayerAdded(TeamPlayerAdded {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_id: TeamPlayerId::mint().to_string(),
        name,
        slug,
        world_ranking_name: None,
        world_ranking_player_id: None,
        order: Number::from(50_000),
    }));
}

#[given(expr = "the team player id {string}")]
fn the_team_player_id(world: &mut Tournaments, id: String) {
    world.team_player.id = Some(id);
}

/// Archives the player `name` of the team `team` of the tournament the stream makes.
///
/// # Panics
///
/// Where the tournament has no team called `team` or the team no player called `name`, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or archiving them is
/// refused; or where the domain panics on archiving them, which `Tournament::archive_team_player`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} was archived")]
fn the_team_player_was_archived(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .archive_team_player(team.id(), player.id(), false, by, at)
            .map_err(code_of)
    });
}

/// Anonymises the player `name` of the team `team` of the tournament the stream makes.
///
/// # Panics
///
/// Where the tournament has no team called `team` or the team no player called `name`, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or anonymising them is
/// refused; or where the domain panics on anonymising them, which
/// `Tournament::anonymise_team_player` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} was anonymised")]
fn the_team_player_was_anonymised(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .anonymise_team_player(team.id(), player.id(), by, at)
            .map_err(code_of)
    });
}

/// Restores the player `name` of the team `team` of the tournament the stream makes.
///
/// # Panics
///
/// Where the tournament has no team called `team` or the team no player called `name`, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or restoring them is
/// refused; or where the domain panics on restoring them, which `Tournament::restore_team_player`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} was restored")]
fn the_team_player_was_restored(world: &mut Tournaments, name: String, team: String) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .restore_team_player(team.id(), player.id(), by, at)
            .map_err(code_of)
    });
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} has played games")]
fn the_team_player_has_played_games(world: &mut Tournaments, name: String, team: String) {
    world
        .team_players_with_games
        .insert(format!("{team}/{name}"));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} has played no games")]
fn the_team_player_has_played_no_games(world: &mut Tournaments, name: String, team: String) {
    world
        .team_players_with_games
        .remove(&format!("{team}/{name}"));
}

/// Updates the player `name` of the team `team` to be called `called`, with no world ranking name.
///
/// # Panics
///
/// Where the tournament has no team called `team` or the team no player called `name`, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or the update is refused; or
/// where the domain panics on updating them, which `Tournament::update_team_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} was updated to be called {string}")]
fn the_team_player_was_updated_to_be_called(
    world: &mut Tournaments,
    name: String,
    team: String,
    called: String,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .update_team_player(
                team.id(),
                player.id(),
                &TeamPlayerDetails {
                    name: &called,
                    world_ranking_name: None,
                    world_ranking_player_id: None,
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Updates the player `name` of the team `team` to be known in the world rankings as `known`.
///
/// # Panics
///
/// Where the tournament has no team called `team` or the team no player called `name`, or as
/// `Tournaments::happened` says: where the stream makes no tournament, or the update is refused; or
/// where the domain panics on updating them, which `Tournament::update_team_player` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    expr = "the player {string} of the team {string} was updated to be known in the world rankings as {string}"
)]
fn the_team_player_was_updated_to_be_known_as(
    world: &mut Tournaments,
    name: String,
    team: String,
    known: String,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    world.happened(|tournament, by, at| {
        tournament
            .update_team_player(
                team.id(),
                player.id(),
                &TeamPlayerDetails {
                    name: &name,
                    world_ranking_name: Some(&known),
                    world_ranking_player_id: None,
                },
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Keeps the player `name` of the team `team` as moved to the order `order`, as nothing asked of
/// the tournament would.
///
/// # Panics
///
/// Where the stream makes no tournament, it has no team called `team` or the team no player called
/// `name`, or the scenario named no account or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} of the team {string} was moved to the order {int}")]
fn the_team_player_was_moved_to_the_order(
    world: &mut Tournaments,
    name: String,
    team: String,
    order: i64,
) {
    let team = world.team_of(&team);
    let player = team_player_named(&team, &name);
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamPlayerMoved(TeamPlayerMoved {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_id: player.id().to_string(),
        order: Number::from(order),
    }));
}

/// Keeps the players of the team `team` as spaced out, in the order they are in.
///
/// # Panics
///
/// Where the stream makes no tournament or it has no team called `team`, or the scenario named no
/// account or no moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the players of the team {string} were spaced out")]
fn the_players_of_the_team_were_spaced_out(world: &mut Tournaments, team: String) {
    let team = world.team_of(&team);
    let mut players: Vec<TeamPlayer> = team.players().into_iter().cloned().collect();
    players.sort_by_key(TeamPlayer::order);
    let player_ids = players
        .iter()
        .map(|player| player.id().to_string())
        .collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::TeamPlayersSpacedOut(TeamPlayersSpacedOut {
        created_by: by,
        occurred_at: at,
        team_id: team.id().to_string(),
        player_ids,
    }));
}
