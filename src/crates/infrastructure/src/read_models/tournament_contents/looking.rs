//! What is in each tournament, as `read_models/tournament_contents.rs` keeps it: how the
//! world ranking ids of its players are looked for, once for the events handed over together.

use std::collections::{HashMap, HashSet};

use croquetscores_application::mediator::failure::Failure;
use croquetscores_domain::events::Event;

use crate::database::unit_of_work::UnitOfWork;
use crate::world_rankings::ids::{Known, ids_among, known_by_name};

use super::players::{player_of, player_ranked_as, tournament_player_said};
use super::teams::{team_player_of, team_player_ranked_as, team_player_said};

// What the world ranking ids of a tournament's players are looked for by: the tournament's sport and
// country, as the tournaments' read model holds them, and the rankings' players of that sport with
// the names the events say. Read once for the events handed over together, the first time a player
// is kept, rather than once for each player, since a read sends the writes kept back before it, and
// a read for each player sent a tournament's players' writes a few at a time
// (`read_models/rebuild.feature`). None of them is written while the events are written: the
// tournament's sport and country are written by the tournaments' read model, which is handed them
// first, and the rankings' players by nothing that projects.
pub(super) struct Looking {
    // Every name the events say a player is known by in the world rankings.
    names: HashSet<String>,
    // What was read, once it has been.
    read: Option<Read>,
    // What each team is called, its short name first, as the events have said so far: a team's
    // players are told apart by it, and it is written here, so what is written is what is read.
    pub(super) teams: HashMap<String, Vec<String>>,
}

struct Read {
    pub(super) sport: Option<String>,
    pub(super) country: Option<String>,
    known: HashMap<String, Vec<Known>>,
}

impl Looking {
    // A player whose event cannot be read is left out, and is refused where it is written, as it
    // was.
    pub(super) fn for_events(events: &[Event]) -> Self {
        let mut names = HashSet::new();
        for event in events {
            let ranked = if let Some((id, details)) = tournament_player_said(event) {
                player_of(id, &details)
                    .ok()
                    .map(|player| player_ranked_as(&player))
            } else if let Some((id, details)) = team_player_said(event) {
                team_player_of(id, &details)
                    .ok()
                    .map(|player| team_player_ranked_as(&player))
            } else {
                None
            };
            names.extend(ranked);
        }
        Self {
            names,
            read: None,
            teams: HashMap::new(),
        }
    }

    // The ids of the world ranking player of the tournament `stream`'s sport known as `name`, told
    // apart by what they represent or are called, as `ids_among` says.
    pub(super) async fn ids_of(
        &mut self,
        unit_of_work: &UnitOfWork,
        stream: &str,
        name: &str,
        represents: &[String],
    ) -> Result<(Option<String>, Option<String>), Failure> {
        let read = match &mut self.read {
            Some(read) => read,
            empty => {
                let mut connection = unit_of_work.connection_after_sending().await?;
                let held: Option<(String, Option<String>)> = sqlx::query_as(
                    "select sport, country from tournaments where tournament_id = $1",
                )
                .bind(stream)
                .fetch_optional(&mut *connection.get())
                .await?;
                let (sport, country) =
                    held.map_or((None, None), |(sport, country)| (Some(sport), country));
                let names: Vec<String> = self.names.iter().cloned().collect();
                let known = known_by_name(connection.get(), sport.as_deref(), &names).await?;
                empty.insert(Read {
                    sport,
                    country,
                    known,
                })
            }
        };
        // Every name is read with the first, so one that was not is one an event did not say,
        // which is looked for on its own rather than taken to be nobody.
        if !self.names.contains(name) {
            let mut connection = unit_of_work.connection_after_sending().await?;
            let found =
                known_by_name(connection.get(), read.sport.as_deref(), &[name.to_owned()]).await?;
            read.known.extend(found);
            self.names.insert(name.to_owned());
        }
        let known = read.known.get(name).map_or(&[][..], Vec::as_slice);
        Ok(ids_among(
            read.sport.as_deref(),
            known,
            represents,
            read.country.as_deref(),
        ))
    }

    // What the team `team` is called, its short name first, or nothing where it is not kept.
    pub(super) async fn team_called(
        &mut self,
        unit_of_work: &UnitOfWork,
        team: &str,
    ) -> Result<Option<Vec<String>>, Failure> {
        if !self.teams.contains_key(team) {
            let mut connection = unit_of_work.connection_after_sending().await?;
            let held: Option<(String, String)> =
                sqlx::query_as("select short_name, name from tournament_teams where team_id = $1")
                    .bind(team)
                    .fetch_optional(&mut *connection.get())
                    .await?;
            let Some((short_name, name)) = held else {
                return Ok(None);
            };
            self.teams.insert(team.to_owned(), vec![short_name, name]);
        }
        Ok(self.teams.get(team).cloned())
    }
}
