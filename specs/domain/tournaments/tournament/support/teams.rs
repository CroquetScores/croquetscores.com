//! The steps of the tournament's features about its teams and their players: what a team is to be
//! added as or updated to, what happened to the stream's teams and their players, what is asked of
//! them, and what they are and what the tournament recorded of them.

// The steps of each part of what is said, kept apart so that each can be read alone.
#[path = "teams/are.rs"]
mod are;
#[path = "teams/asked.rs"]
mod asked;
#[path = "teams/happened.rs"]
mod happened;
#[path = "teams/recorded.rs"]
mod recorded;

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::then;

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
