//! The steps of the tournament's features about its teams and their players: what a team is to be
//! added as or updated to, what happened to the stream's teams and their players, what is asked of
//! them, and what they are and what the tournament recorded of them.

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{
    Event, Number, TeamAdded, TeamMoved, TeamPlayerAdded, TeamPlayerMoved, TeamPlayersSpacedOut,
    TeamUpdated, TeamsSpacedOut,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::{given, then, when};

use super::{
    PlayerSaid, TeamSaid, Tournaments, code_of, direction_of, first_recorded_is, position_of,
    team_called, team_or_new, team_player_called, team_player_named, team_ref_of,
};

/// A team's short name where a scenario does not say it: the first three letters of its name in
/// capitals, so that a scenario about something else need not say it.
fn short_name_for(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

/// The team of `tournament` called `name`.
///
/// # Panics
///
/// Where `tournament` has no team called `name`.
fn team_named(tournament: &Tournament, name: &str) -> Team {
    team_called(tournament, name)
        .cloned()
        .unwrap_or_else(|| panic!("the tournament has no team {name}"))
}

/// The world ranking name a team's player of that name has, if any.
fn team_player_world_ranking_name(team: Option<&Team>, name: &str) -> Option<String> {
    team.and_then(|team| team_player_called(team, name))
        .and_then(|player| player.world_ranking_name().map(ToString::to_string))
}

/// The id of a team's player of that name, or a new id where there is none, as `team_or_new`
/// gives a team's.
fn team_player_or_new(team: Option<&Team>, name: &str) -> TeamPlayerId {
    team.and_then(|team| team_player_called(team, name))
        .map_or_else(TeamPlayerId::mint, |player| player.id().clone())
}

/// The team id written as `written`.
///
/// # Panics
///
/// Where `written` is not a team id.
fn team_id_of(written: &str) -> TeamId {
    TeamId::from_str(written).expect("a team id")
}

/// The team player id written as `written`.
///
/// # Panics
///
/// Where `written` is not a team player id.
fn team_player_id_of(written: &str) -> TeamPlayerId {
    TeamPlayerId::from_str(written).expect("a team player id")
}

/// Asks `tournament` to add the team `name` as `said` says, its short name made from its name where
/// `said` gives none.
///
/// # Panics
///
/// Where `said` gives an id that is not a team id, or the domain panics on adding the team, which
/// `Tournament::add_team` says never happens in practice.
fn add_team_now(
    tournament: &mut Tournament,
    name: &str,
    said: &TeamSaid,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let id = said.id.as_deref().map_or_else(TeamId::mint, team_id_of);
    let short = said.short.clone().unwrap_or_else(|| short_name_for(name));
    tournament
        .add_team(
            &id,
            &TeamDetails {
                name,
                short_name: &short,
                flag: said.flag.as_deref(),
            },
            by,
            at,
        )
        .map_err(code_of)
}

/// The team `team` said again with what the scenario's update changes, and otherwise what it is.
///
/// # Panics
///
/// Where the domain panics on updating the team, which `Tournament::update_team` says never happens
/// in practice.
fn update_team_now(
    tournament: &mut Tournament,
    team: &Team,
    said: &TeamSaid,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let name = said.name.clone().unwrap_or_else(|| team.name().to_string());
    let short = said
        .short
        .clone()
        .unwrap_or_else(|| team.short_name().to_string());
    let flag = said
        .flag
        .clone()
        .or_else(|| team.flag().map(ToString::to_string));
    tournament
        .update_team(
            team.id(),
            &TeamDetails {
                name: &name,
                short_name: &short,
                flag: flag.as_deref(),
            },
            by,
            at,
        )
        .map_err(code_of)
}

/// Asks `tournament` to add the player `name` to `team`, with the id `id` where there is one.
///
/// # Panics
///
/// Where `id` is not a team player id, or the domain panics on adding the player, which
/// `Tournament::add_team_player` says never happens in practice.
fn add_team_player_now(
    tournament: &mut Tournament,
    team: &Team,
    name: &str,
    id: Option<&str>,
    said: &PlayerSaid,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let id = id.map_or_else(TeamPlayerId::mint, team_player_id_of);
    tournament
        .add_team_player(
            team.id(),
            &id,
            &TeamPlayerDetails {
                name,
                world_ranking_name: said.world_ranking_name.as_deref(),
                world_ranking_player_id: said.world_ranking_player_id.as_deref(),
            },
            by,
            at,
        )
        .map_err(code_of)
}

impl Tournaments {
    /// The team called `name` of the tournament the stream makes.
    ///
    /// # Panics
    ///
    /// Where the stream makes no tournament, or the tournament has no team called `name`.
    fn team_of(&mut self, name: &str) -> Team {
        let tournament = self.rebuilt().expect("a stream that makes a tournament");
        team_named(&tournament, name)
    }
}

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
struct TeamPlayerChange<'a> {
    team_id: &'a TeamId,
    player_id: &'a TeamPlayerId,
    name: &'a str,
    said: &'a PlayerSaid,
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

// What its teams are -------------------------------------------------------------------------

/// Checks that the tournament has the team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no team called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has the team {string}")]
fn the_tournament_has_the_team(world: &mut Tournaments, name: String) {
    team_named(world.tournament(), &name);
}

/// Checks that the tournament has no team called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has a team called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has no team {string}")]
fn the_tournament_has_no_team(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .teams()
            .iter()
            .all(|team| team.name().to_string() != name)
    );
}

/// Checks which of the tournament's teams comes in the place `ordinal` names.
///
/// # Panics
///
/// Where the scenario has no tournament, or the team in that place is not `name` or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's (first|second|third|fourth|fifth) team is "([^"]*)"$"#)]
fn the_tournaments_nth_team_is(world: &mut Tournaments, ordinal: String, name: String) {
    let teams = world.tournament().teams();
    assert_eq!(
        teams
            .get(position_of(&ordinal))
            .map(|team| team.name().to_string()),
        Some(name)
    );
}

/// Checks that the tournament's team `name` is archived, or with `not`, that it is not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is archived
/// where the step says it is not, or not where it says it is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's team "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_team_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        team_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

/// Checks the short name of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is not known for
/// short as `short`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} is known for short as {string}")]
fn the_tournaments_team_is_known_for_short_as(
    world: &mut Tournaments,
    name: String,
    short: String,
) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .short_name()
            .to_string(),
        short
    );
}

/// Checks the flag of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team flies no flag,
/// or another than `flag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} flies the flag {string}")]
fn the_tournaments_team_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the slug of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's slug is not
/// `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the slug {string}")]
fn the_tournaments_team_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(team_named(world.tournament(), &name).slug().as_str(), slug);
}

/// Checks the order of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's order is not
/// `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the order {int}")]
fn the_tournaments_team_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(team_named(world.tournament(), &name).order(), order);
}

/// Checks that the tournament's team `name` has no players.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has a player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the tournament's team {string} has no players")]
fn the_tournaments_team_has_no_players(world: &mut Tournaments, name: String) {
    assert!(team_named(world.tournament(), &name).players().is_empty());
}

/// Checks that the tournament's team `name` has the player `player`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has no player
/// called `player`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the player {string}")]
#[then(expr = "the team {string} has the player {string}")]
fn the_team_has_the_player(world: &mut Tournaments, name: String, player: String) {
    team_player_named(&team_named(world.tournament(), &name), &player);
}

/// Checks that the tournament's team `name` has no player called `player`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has a player
/// called `player`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} has no player {string}")]
fn the_team_has_no_player(world: &mut Tournaments, name: String, player: String) {
    let team = team_named(world.tournament(), &name);
    assert!(
        team.players()
            .iter()
            .all(|found| found.name().to_string() != player)
    );
}

/// Checks the id of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is not known by
/// `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} is known by {string}")]
fn the_tournaments_team_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(team_named(world.tournament(), &name).id().value(), id);
}

/// Checks the order of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's order is not `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the order (\d+)$"#)]
fn the_player_of_the_team_has_the_order(
    world: &mut Tournaments,
    name: String,
    team: String,
    order: i64,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

/// Checks the slug of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's slug is not `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_player_of_the_team_has_the_slug(
    world: &mut Tournaments,
    name: String,
    team: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}

/// Checks the id of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is not known by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is known by "([^"]*)"$"#)]
fn the_player_of_the_team_is_known_by(
    world: &mut Tournaments,
    name: String,
    team: String,
    id: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).id().value(), id);
}

/// Checks the world ranking name of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player has no world ranking name, or another than `known`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the world ranking name "([^"]*)"$"#
)]
fn the_player_of_the_team_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    team: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the player `name` of the team `team` is archived, or with `not`, that they are not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is archived where the step says they are not, or not where it says they
/// are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (not )?archived$"#)]
fn the_player_of_the_team_is_archived(
    world: &mut Tournaments,
    name: String,
    team: String,
    not: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

/// Checks which of the players of the tournament's team `name` comes in the place `ordinal` names.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's player in that
/// place is not `player` or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (?:tournament's )?team "([^"]*)"'s (first|second|third) player is "([^"]*)"$"#
)]
fn the_teams_nth_player_is(world: &mut Tournaments, name: String, ordinal: String, player: String) {
    let team = team_named(world.tournament(), &name);
    let players = team.players();
    assert_eq!(
        players
            .get(position_of(&ordinal))
            .map(|found| found.name().to_string()),
        Some(player)
    );
}

/// Checks the world ranking name of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player has no world ranking name, or another than `known`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the world ranking name "([^"]*)"$"#)]
fn the_teams_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    team: String,
    name: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the player `name` of the team `team` is tied to the world ranking player `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is tied to another world ranking player or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the team "([^"]*)"'s player "([^"]*)" is tied to the world ranking player "([^"]*)"$"#
)]
fn the_teams_player_is_tied_to(world: &mut Tournaments, team: String, name: String, id: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name).world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks that the player `name` of the team `team` is tied to no world ranking player.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" is tied to no world ranking player$"#)]
fn the_teams_player_is_tied_to_nobody(world: &mut Tournaments, team: String, name: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name).world_ranking_player_id(),
        None
    );
}

/// Checks that the player `name` of the team `team` is archived, or with `not`, that they are not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is archived where the step says they are not, or not where it says they
/// are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" is (not )?archived$"#)]
fn the_teams_player_is_archived(world: &mut Tournaments, team: String, name: String, not: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

/// Checks the order of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's order is not `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the order (\d+)$"#)]
fn the_teams_player_has_the_order(world: &mut Tournaments, team: String, name: String, order: i64) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

/// Checks the slug of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's slug is not `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_teams_player_has_the_slug(
    world: &mut Tournaments,
    team: String,
    name: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}

// What it recorded, and what the teams are ---------------------------------------------------

/// Steps that each check the first thing the tournament recorded is an event of the kind it names.
macro_rules! first_recorded_team {
    ($($text:literal => $function:ident, $kind:ident;)+) => {$(
        /// That the first thing the tournament recorded is an event of the kind the step names.
        ///
        /// # Panics
        ///
        /// Where the scenario has no tournament, or the first thing it recorded is not an event of
        /// that kind, or it recorded nothing.
        #[then($text)]
        fn $function(world: &mut Tournaments) {
            first_recorded_is(world, |event| matches!(event, Event::$kind(_)));
        }
    )+};
}

first_recorded_team! {
    "the first thing it recorded is a team being added" => the_first_thing_it_recorded_is_a_team_added, TeamAdded;
    "the first thing it recorded is a team being updated" => the_first_thing_it_recorded_is_a_team_updated, TeamUpdated;
    "the first thing it recorded is a team being archived" => the_first_thing_it_recorded_is_a_team_archived, TeamArchived;
    "the first thing it recorded is a team being restored" => the_first_thing_it_recorded_is_a_team_restored, TeamRestored;
    "the first thing it recorded is a team being moved" => the_first_thing_it_recorded_is_a_team_moved, TeamMoved;
    "the first thing it recorded is the teams being spaced out" => the_first_thing_it_recorded_is_the_teams_spaced_out, TeamsSpacedOut;
    "the first thing it recorded is a player in a team being added" => the_first_thing_it_recorded_is_a_team_player_added, TeamPlayerAdded;
    "the first thing it recorded is a player being added to a team" => the_first_thing_it_recorded_is_a_player_added_to_a_team, TeamPlayerAdded;
    "the first thing it recorded is a player in a team being updated" => the_first_thing_it_recorded_is_a_team_player_updated, TeamPlayerUpdatedV2;
    "the first thing it recorded is a player in a team being archived" => the_first_thing_it_recorded_is_a_team_player_archived, TeamPlayerArchived;
    "the first thing it recorded is a player in a team being restored" => the_first_thing_it_recorded_is_a_team_player_restored, TeamPlayerRestored;
    "the first thing it recorded is a player in a team being moved" => the_first_thing_it_recorded_is_a_team_player_moved, TeamPlayerMoved;
    "the first thing it recorded is a player in a team being anonymised" => the_first_thing_it_recorded_is_a_team_player_anonymised, TeamPlayerAnonymised;
    "the first thing it recorded is a team's players being spaced out" => the_first_thing_it_recorded_is_the_team_players_spaced_out, TeamPlayersSpacedOut;
}

/// Checks that the first thing the tournament recorded is a player in a team being updated, in the
/// kind of update that can say no account caused it, and that it says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player in a team being updated, caused by no account")]
fn the_first_thing_it_recorded_is_a_team_player_updated_by_nobody(world: &mut Tournaments) {
    first_recorded_is(
        world,
        |event| matches!(event, Event::TeamPlayerUpdatedV2(updated) if updated.created_by.is_none()),
    );
}

/// Checks that the first thing the tournament recorded is a player in a team being updated, and
/// that it says the account `account` caused it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first thing it recorded is a player in a team being updated, caused by the account {string}"
)]
fn the_first_thing_it_recorded_is_a_team_player_updated_by(
    world: &mut Tournaments,
    account: String,
) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TeamPlayerUpdatedV2(updated)
            if updated.created_by.as_deref() == Some(account.as_str()))
    });
}

/// Checks that the second thing the tournament recorded is a team being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a team being moved.
#[then("the second thing it recorded is a team being moved")]
fn the_second_thing_it_recorded_is_a_team_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamMoved(_))),
        "{recorded:?}"
    );
}

/// Checks that the second thing the tournament recorded is a player in a team being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a player in a team
/// being moved.
#[then("the second thing it recorded is a player in a team being moved")]
fn the_second_thing_it_recorded_is_a_team_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamPlayerMoved(_))),
        "{recorded:?}"
    );
}

/// A number as it is written in what is kept: a whole one as a whole number, and any other as it
/// is.
///
/// # Panics
///
/// Where `written` is not a number, or is not a finite one.
fn kept_number(written: &str) -> Number {
    let value: f64 = written
        .parse()
        .unwrap_or_else(|_| panic!("{written} is no number"));
    if value.fract() == 0.0 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a kept order or number is a small whole number here, which an i64 holds exactly"
        )]
        Number::from(value as i64)
    } else {
        Number::from_f64(value).expect("a number")
    }
}

/// What was kept of a team, written over after the fact.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or its last event has no `thing` of a team to write over; or
/// where an order is not a number, as `kept_number` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the last thing kept has the team (short name|name|id|flag|slug|order|moment) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamAdded(event), "id") => event.team_id = kept,
        (Event::TeamAdded(event), "name") => event.name = kept,
        (Event::TeamAdded(event), "short name") => event.short_name = kept,
        (Event::TeamAdded(event), "flag") => event.flag = Some(kept),
        (Event::TeamAdded(event), "slug") => event.slug = kept,
        (Event::TeamAdded(event), "order") => event.order = number(),
        (Event::TeamAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamUpdated(event), "id") => event.team_id = kept,
        (Event::TeamUpdated(event), "name") => event.name = kept,
        (Event::TeamUpdated(event), "short name") => event.short_name = kept,
        (Event::TeamUpdated(event), "flag") => event.flag = Some(kept),
        (Event::TeamUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamArchived(event), "order") => event.order = number(),
        (Event::TeamArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamRestored(event), "moment") => event.occurred_at = kept,
        (Event::TeamMoved(event), "order") => event.order = number(),
        (Event::TeamMoved(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// What was kept of a team player, written over after the fact.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or its last event has no `thing` of a team player to write over;
/// or where an order is not a number, as `kept_number` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the last thing kept has the team player (id|name|slug|order|moment|world ranking name) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team_player(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamPlayerAdded(event), "id") => event.player_id = kept,
        (Event::TeamPlayerAdded(event), "name") => event.name = kept,
        (Event::TeamPlayerAdded(event), "slug") => event.slug = kept,
        (Event::TeamPlayerAdded(event), "order") => event.order = number(),
        (Event::TeamPlayerAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerAdded(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerUpdated(event), "name") => event.name = kept,
        (Event::TeamPlayerUpdatedV2(event), "name") => event.name = kept,
        (Event::TeamPlayerUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerUpdatedV2(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerUpdated(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerUpdatedV2(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerArchived(event), "order") => event.order = number(),
        (Event::TeamPlayerArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerMoved(event), "order") => event.order = number(),
        (Event::TeamPlayerMoved(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerRestored(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team player to say of {other:?}"),
    }
    world.kept = Some(stream);
}

// What was kept of a team the tournament does not have, or of a player whose team it does not
// have, as nothing asked would have kept it.
/// Writes the last thing kept over to be of a team the tournament does not have.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or the last thing kept is not of a team; or where it is the
/// teams being spaced out and names no team.
#[given("the last thing kept is of a team the tournament does not have")]
fn the_last_thing_kept_is_of_a_team_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamUpdated(event) => event.team_id = nobody,
        Event::TeamArchived(event) => event.team_id = nobody,
        Event::TeamRestored(event) => event.team_id = nobody,
        Event::TeamMoved(event) => event.team_id = nobody,
        Event::TeamsSpacedOut(event) => event.team_ids[0] = nobody,
        other => panic!("not what is kept of a team: {other:?}"),
    }
    world.kept = Some(stream);
}

/// Writes the last thing kept over to be of a player whose team the tournament does not have.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// or where the stream holds nothing, or the last thing kept is not of a team player.
#[given("the last thing kept is of a team player the team does not have")]
fn the_last_thing_kept_is_of_a_team_player_the_team_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamPlayerUpdated(event) => event.team_id = nobody,
        Event::TeamPlayerUpdatedV2(event) => event.team_id = nobody,
        Event::TeamPlayerArchived(event) => event.team_id = nobody,
        Event::TeamPlayerRestored(event) => event.team_id = nobody,
        Event::TeamPlayerMoved(event) => event.team_id = nobody,
        Event::TeamPlayersSpacedOut(event) => event.team_id = nobody,
        Event::TeamPlayerAdded(event) => event.team_id = nobody,
        other => panic!("not what is kept of a team player: {other:?}"),
    }
    world.kept = Some(stream);
}
