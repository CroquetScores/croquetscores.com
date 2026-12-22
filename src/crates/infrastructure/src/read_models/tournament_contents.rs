//! What is in each tournament, kept as the tournament's events say, so that the API and the pages
//! ask nothing of the events (`read_models/tournament_contents.feature`).
//!
//! Its players, its teams and their players, what the tournament's pages show of it beside what
//! the tournaments' read model holds, and what each of its competitions is called and is, written
//! to the row the tournaments' read model has made of the competition, which is projected before
//! this is. What is kept of how a competition is played, and of its games, comes with the pages
//! that read them.
//!
//! It answers what the public API asks of a tournament and of one of its competitions
//! (`TournamentContents` of the application), from these tables and the tournaments' read model.
//!
//! Written event by event from the tournament's own stream, so that an event changes only the rows
//! it is about, and no stream has to come before another when the read model is made again. Each
//! event is written so that writing it twice leaves what writing it once did.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournament_contents::{
    CompetitionForApps, CompetitionHead, CompetitionOfApps, PlayerForApps, TeamForApps,
    TeamPlayerForApps, TournamentContents as Asked, TournamentForAppsRead,
};
use croquetscores_application::ports::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::events::{Maybe, Number};
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::{Slug, by_name};
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use croquetscores_domain::tournaments::orders::ORDER_STEP;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::test_group::TestGroup;
use sqlx::PgConnection;

use crate::database::batching_connection::Value;
use crate::database::unit_of_work::UnitOfWork;
use crate::read_models::competition_standings::{StandingsToMake, stand_competition};
use crate::world_rankings::ids::{Known, ids_among, known_by_name, look_for_ids_again};

/// The read model.
pub struct TournamentContents {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentContents {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentContents")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_str(occurred_at)
        .map_err(as_refusal)?
        .to_millis())
}

// What an event says of a player made into what the tournament makes of it: a name written as the
// domain writes it, a handicap as it keeps one, and the name the world rankings know them by,
// which is their name where none was given. So what is kept is what the tournament says, and not
// what was typed. Their place and their address are not asked of what is made here.
fn player_of(id: &str, details: &TournamentPlayerDetails<'_>) -> Result<TournamentPlayer, Failure> {
    let id = TournamentPlayerId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(TournamentPlayer::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

// The same of a team, and of a team's player.
fn team_of(id: &str, details: &TeamDetails<'_>) -> Result<Team, Failure> {
    let id = TeamId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(Team::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

fn team_player_of(id: &str, details: &TeamPlayerDetails<'_>) -> Result<TeamPlayer, Failure> {
    let id = TeamPlayerId::from_str(id).map_err(as_refusal)?;
    let anywhere = Slug::from_str("anywhere").map_err(as_refusal)?;
    Ok(TeamPlayer::new(id, details, anywhere, 1.0).map_err(as_refusal)?)
}

const TEAM_MOVED: &str = "update tournament_teams
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where team_id = $1";
const TEAM_PLAYER_MOVED: &str = "update tournament_team_players
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where player_id = $1";
const PLAYER_MOVED: &str = "update tournament_players
    set position = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
  where player_id = $1";
const ANONYMISE_PLAYER: &str = "update tournament_players
    set name = $2, world_ranking_name = $2, slug = $3,
        ac_world_ranking_id = null, gc_world_ranking_id = null, world_ranking_player_id = null,
        changed_at = least(to_timestamp($4 / 1000.0), now())
  where player_id = $1";
const ANONYMISE_TEAM_PLAYER: &str = "update tournament_team_players
    set name = $2, world_ranking_name = $2, slug = $3,
        ac_world_ranking_id = null, gc_world_ranking_id = null, world_ranking_player_id = null,
        changed_at = least(to_timestamp($4 / 1000.0), now())
  where player_id = $1";
// The table of competitions keeps its moment in the tournaments' read model.
const COMPETITION_MOVED: &str = "update competitions set position = $2 where competition_id = $1";

// Kept as the domain writes it, which is not always as the event wrote it, so that the name a
// page shows and its slug are what the tournament says they are.
fn group_name(group: Option<&str>) -> Result<Option<String>, Failure> {
    let Some(group) = group else {
        return Ok(None);
    };
    Ok(TestGroup::new(group)
        .map_err(as_refusal)?
        .map(|group| group.as_str().to_owned()))
}

fn competition_name(name: &str) -> Result<String, Failure> {
    Ok(CompetitionName::new(name).map_err(as_refusal)?.to_string())
}

// An order as the table keeps it: a whole number, which an event may write as 15000.0. A
// fraction is refused, as the table refuses it, and as the competitions' games refuse one,
// rather than cut to the order of another.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the order is whole, checked first; one past what the table holds stops at its end"
)]
fn position(order: &Number) -> Result<i64, Failure> {
    order
        .as_i64()
        .or_else(|| {
            order
                .as_f64()
                .filter(|order| order.fract() == 0.0)
                .map(|order| order as i64)
        })
        .ok_or_else(|| format!("{order} is not a whole order.").into())
}

// A count as the table keeps it: whole, and small, since a count of games or hoops is. One that is
// neither is not rounded or cut to fit, since it would say a different rule from the one written.
fn count(written: &Number) -> Result<i32, Failure> {
    written
        .as_i64()
        .and_then(|count| i32::try_from(count).ok())
        .ok_or_else(|| format!("{written} is not a count.").into())
}

// What a competition is played as, which every event that adds or updates one says.
// A competition made each kind, emptied of the shape of every other kind before its own is written
// (`project_rules`). A Swiss keeps no best-of, as one added keeps none.
const MADE_BLOCK: &str = "update competitions
    set name = $2, kind = $3, draw_places = null, draw_rounds = null, placed_by_order = null
  where competition_id = $1";
const MADE_KNOCKOUT: &str = "update competitions
    set name = $2, kind = $3, best_of = null, rounds = null, tie_break = null
  where competition_id = $1";
const MADE_SWISS: &str = "update competitions
    set name = $2, kind = $3, best_of = null, rounds = null, tie_break = null,
        draw_places = null, draw_rounds = null, placed_by_order = null
  where competition_id = $1";

// The name the world rankings know a player by: the one they were given, or their own.
fn player_ranked_as(player: &TournamentPlayer) -> String {
    player
        .world_ranking_name()
        .map_or_else(|| player.name().to_string(), ToString::to_string)
}

fn team_player_ranked_as(player: &TeamPlayer) -> String {
    player
        .world_ranking_name()
        .map_or_else(|| player.name().to_string(), ToString::to_string)
}

// What the world ranking ids of a tournament's players are looked for by: the tournament's sport and
// country, as the tournaments' read model holds them, and the rankings' players of that sport with
// the names the events say. Read once for the events handed over together, the first time a player
// is kept, rather than once for each player, since a read sends the writes kept back before it, and
// a read for each player sent a tournament's players' writes a few at a time
// (`read_models/rebuild.feature`). None of them is written while the events are written: the
// tournament's sport and country are written by the tournaments' read model, which is handed them
// first, and the rankings' players by nothing that projects.
struct Looking {
    // Every name the events say a player is known by in the world rankings.
    names: HashSet<String>,
    // What was read, once it has been.
    read: Option<Read>,
    // What each team is called, its short name first, as the events have said so far: a team's
    // players are told apart by it, and it is written here, so what is written is what is read.
    teams: HashMap<String, Vec<String>>,
}

struct Read {
    sport: Option<String>,
    country: Option<String>,
    known: HashMap<String, Vec<Known>>,
}

impl Looking {
    // A player whose event cannot be read is left out, and is refused where it is written, as it
    // was.
    fn for_events(events: &[Event]) -> Self {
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
    async fn ids_of(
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
    async fn team_called(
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

struct Rules<'a> {
    competition: &'a str,
    maximum_hoops: &'a Maybe<Number>,
    advantage: Option<bool>,
}

impl TournamentContents {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its tables, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's own failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        StandingsToMake::forget(&self.unit_of_work).await?;
        self.unit_of_work
            .write(
                "truncate tournament_players, tournament_teams, tournament_team_players",
                &[],
            )
            .await?;
        Ok(())
    }

    /// Makes the standings every stream said were to be made, once they are all handed over
    /// (`StandingsToMake`).
    ///
    /// # Errors
    ///
    /// The database's own failure, or a competition that cannot be stood.
    pub async fn finish_rebuild(&self) -> Result<(), Failure> {
        StandingsToMake::make_all(&self.unit_of_work).await
    }

    /// Makes the rows of the tournament `stream` again from `events`, its events in the order they
    /// were kept. A tournament's rows depend on its own stream, and on the tournaments' read
    /// model, which is made again before this is.
    ///
    /// The standings of its blocks and Swisses are noted, to be made by `finish_rebuild`.
    ///
    /// # Errors
    ///
    /// As projecting them does, and where it was not emptied first in this transaction.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
    /// Nor where `CompetitionName::new`, `Team::new` or `TournamentPlayer::new` does, and each says
    /// why it does not.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.project_events(stream, events, true).await
    }

    async fn project_events(
        &self,
        stream: &str,
        events: &[Event],
        rebuilding: bool,
    ) -> Result<(), Failure> {
        // Only a tournament's own stream says what is in it.
        if !stream.starts_with("tournament/") {
            return Ok(());
        }
        let mut looking = Looking::for_events(events);
        for event in events {
            match event {
                // The sport or the country it is played in may be what is new, and a player's
                // world ranking id is looked for by both.
                Event::TournamentCreated(created) => {
                    self.keep_header(
                        stream,
                        created.subtitle.as_deref(),
                        &created.format,
                        created.level_tests_drawn,
                    )
                    .await?;
                    let mut connection = self.unit_of_work.connection_after_sending().await?;
                    look_for_ids_again(connection.get(), None, Some(stream)).await?;
                }
                Event::TournamentUpdated(updated) => {
                    self.keep_header(
                        stream,
                        updated.subtitle.as_deref(),
                        &updated.format,
                        updated.level_tests_drawn,
                    )
                    .await?;
                    let mut connection = self.unit_of_work.connection_after_sending().await?;
                    look_for_ids_again(connection.get(), None, Some(stream)).await?;
                }
                _ => {
                    self.project_players(stream, event, &mut looking).await?;
                    self.project_teams(stream, event, &mut looking).await?;
                }
            }
            self.project_competitions(event).await?;
            self.project_rules(event).await?;
            // What a block is played as changes its places, which are kept
            // (`competition_standings.rs`), so they are worked out again; and a Swiss is not known
            // to be one until its tournament says so. Where the competition's own events have not
            // been projected yet there is nothing to work them out of, and the last of them will.
            let stood = match event {
                Event::BlockAdded(added) => Some((&added.competition_id, &added.occurred_at)),
                Event::BlockUpdated(updated) => {
                    Some((&updated.competition_id, &updated.occurred_at))
                }
                Event::SwissAdded(added) => Some((&added.competition_id, &added.occurred_at)),
                Event::SwissUpdated(updated) => {
                    Some((&updated.competition_id, &updated.occurred_at))
                }
                // A competition made another kind has the standings of its new kind, and one made
                // a knockout has none, so whatever it had is taken away.
                Event::CompetitionMadeBlock(made) => {
                    Some((&made.competition_id, &made.occurred_at))
                }
                Event::CompetitionMadeKnockout(made) => {
                    Some((&made.competition_id, &made.occurred_at))
                }
                Event::CompetitionMadeSwiss(made) => {
                    Some((&made.competition_id, &made.occurred_at))
                }
                _ => None,
            };
            if let Some((competition, occurred_at)) = stood {
                let at = millis_of(occurred_at)?;
                if rebuilding {
                    StandingsToMake::note(&self.unit_of_work, competition, at).await?;
                } else {
                    stand_competition(&self.unit_of_work, competition, at).await?;
                }
            }
        }
        Ok(())
    }

    // What the tournament's pages show of it that the tournaments' read model does not hold.
    async fn keep_header(
        &self,
        stream: &str,
        subtitle: Option<&str>,
        format: &str,
        level_tests_drawn: Option<bool>,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                "update tournaments set subtitle = $2, format = $3, level_tests_drawn = $4
              where tournament_id = $1",
                &[
                    stream.into(),
                    subtitle.into(),
                    format.into(),
                    level_tests_drawn.unwrap_or(false).into(),
                ],
            )
            .await?;
        Ok(())
    }

    // Each player is written alone, as their event says, so that a tournament with many players
    // changes one row for each event rather than every one of them.
    async fn project_players(
        &self,
        stream: &str,
        event: &Event,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        match event {
            Event::TournamentPlayerAdded(added) => {
                let player = player_of(
                    &added.player_id,
                    &TournamentPlayerDetails {
                        name: &added.name,
                        representing: added.representing.as_deref(),
                        handicap: added.handicap.as_deref(),
                        flag: added.flag.as_deref(),
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_player(
                    stream,
                    &player,
                    Some((&added.slug, position(&added.order)?)),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TournamentPlayerUpdated(_) | Event::TournamentPlayerUpdatedV2(_) => {
                if let Some((id, details, at)) = player_updated(event) {
                    let player = player_of(id, &details)?;
                    self.keep_player(stream, &player, None, at, looking).await?;
                }
            }
            // An archived player is put last, and one restored keeps the order they were put
            // there with, so only archiving says where they are.
            Event::TournamentPlayerArchived(archived) => {
                self.write_moved(
                    "update tournament_players
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where player_id = $1",
                    &archived.player_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerRestored(restored) => {
                self.write_moment(
                    "update tournament_players
                        set archived = false,
                            changed_at = least(to_timestamp($2 / 1000.0), now())
                      where player_id = $1",
                    &restored.player_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerAnonymised(anonymised) => {
                self.anonymise(
                    ANONYMISE_PLAYER,
                    &anonymised.player_id,
                    anonymised.name.as_deref(),
                    &anonymised.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayerMoved(moved) => {
                self.write_moved(
                    PLAYER_MOVED,
                    &moved.player_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TournamentPlayersSpacedOut(spaced) => {
                for (place, player) in (1..).zip(&spaced.player_ids) {
                    self.write_moved(
                        PLAYER_MOVED,
                        player,
                        place * ORDER_STEP,
                        &spaced.occurred_at,
                    )
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // Each team and team player is written alone, as its event says, so that a tournament with
    // many teams changes one row for each event rather than every one of them.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn project_teams(
        &self,
        stream: &str,
        event: &Event,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        match event {
            Event::TeamAdded(added) => {
                let team = team_of(
                    &added.team_id,
                    &TeamDetails {
                        name: &added.name,
                        short_name: &added.short_name,
                        flag: added.flag.as_deref(),
                    },
                )?;
                self.keep_team(
                    stream,
                    &team,
                    Some(position(&added.order)?),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamUpdated(updated) => {
                let team = team_of(
                    &updated.team_id,
                    &TeamDetails {
                        name: &updated.name,
                        short_name: &updated.short_name,
                        flag: updated.flag.as_deref(),
                    },
                )?;
                self.keep_team(stream, &team, None, &updated.occurred_at, looking)
                    .await?;
            }
            Event::TeamArchived(archived) => {
                self.write_moved(
                    "update tournament_teams
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where team_id = $1",
                    &archived.team_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TeamRestored(restored) => {
                self.write_moment(
                    "update tournament_teams
                        set archived = false, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where team_id = $1",
                    &restored.team_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TeamMoved(moved) => {
                self.write_moved(
                    TEAM_MOVED,
                    &moved.team_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TeamsSpacedOut(spaced) => {
                for (place, team) in (1..).zip(&spaced.team_ids) {
                    self.write_moved(TEAM_MOVED, team, place * ORDER_STEP, &spaced.occurred_at)
                        .await?;
                }
            }
            Event::TeamPlayerAdded(added) => {
                let player = team_player_of(
                    &added.player_id,
                    &TeamPlayerDetails {
                        name: &added.name,
                        world_ranking_name: added.world_ranking_name.as_deref(),
                        world_ranking_player_id: added.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &added.team_id,
                    &player,
                    Some((&added.slug, position(&added.order)?)),
                    &added.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamPlayerUpdated(updated) => {
                let player = team_player_of(
                    &updated.player_id,
                    &TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &updated.team_id,
                    &player,
                    None,
                    &updated.occurred_at,
                    looking,
                )
                .await?;
            }
            // The same update, whoever caused it (`follow_world_ranking_rename.feature`).
            Event::TeamPlayerUpdatedV2(updated) => {
                let player = team_player_of(
                    &updated.player_id,
                    &TeamPlayerDetails {
                        name: &updated.name,
                        world_ranking_name: updated.world_ranking_name.as_deref(),
                        world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
                    },
                )?;
                self.keep_team_player(
                    stream,
                    &updated.team_id,
                    &player,
                    None,
                    &updated.occurred_at,
                    looking,
                )
                .await?;
            }
            Event::TeamPlayerArchived(archived) => {
                self.write_moved(
                    "update tournament_team_players
                        set archived = true, position = $2,
                            changed_at = least(to_timestamp($3 / 1000.0), now())
                      where player_id = $1",
                    &archived.player_id,
                    position(&archived.order)?,
                    &archived.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerRestored(restored) => {
                self.write_moment(
                    "update tournament_team_players
                        set archived = false, changed_at = least(to_timestamp($2 / 1000.0), now())
                      where player_id = $1",
                    &restored.player_id,
                    &restored.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerAnonymised(anonymised) => {
                self.anonymise(
                    ANONYMISE_TEAM_PLAYER,
                    &anonymised.player_id,
                    None,
                    &anonymised.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayerMoved(moved) => {
                self.write_moved(
                    TEAM_PLAYER_MOVED,
                    &moved.player_id,
                    position(&moved.order)?,
                    &moved.occurred_at,
                )
                .await?;
            }
            Event::TeamPlayersSpacedOut(spaced) => {
                for (place, player) in (1..).zip(&spaced.player_ids) {
                    self.write_moved(
                        TEAM_PLAYER_MOVED,
                        player,
                        place * ORDER_STEP,
                        &spaced.occurred_at,
                    )
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // The team as it is now. Its place is only said when it is added, or moved, so an update keeps
    // the one it has. What a team is called is what its players are told apart by, so their world
    // ranking ids are looked for again.
    async fn keep_team(
        &self,
        stream: &str,
        team: &Team,
        position: Option<i64>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let (name, short_name) = (team.name().to_string(), team.short_name().to_string());
        self.unit_of_work
            .write(
                "insert into tournament_teams
               (team_id, tournament_id, name, short_name, position, changed_at, flag)
             values ($1, $2, $3, $4, $5, least(to_timestamp($6 / 1000.0), now()), $7)
             on conflict (team_id) do update
               set name = excluded.name, short_name = excluded.short_name,
                   changed_at = excluded.changed_at, flag = excluded.flag",
                &[
                    team.id().value().into(),
                    stream.into(),
                    (&name).into(),
                    (&short_name).into(),
                    position.unwrap_or(ORDER_STEP).into(),
                    millis_of(occurred_at)?.into(),
                    team.flag().map(ToString::to_string).into(),
                ],
            )
            .await?;
        looking
            .teams
            .insert(team.id().value().to_owned(), vec![short_name, name]);
        let mut connection = self.unit_of_work.connection_after_sending().await?;
        look_for_ids_again(connection.get(), None, Some(stream)).await?;
        Ok(())
    }

    // The team's player as they are now. Their slug and place are only said when they are added,
    // so an update keeps the ones they have. Their world ranking id is looked for by what they and
    // their team are called, in the tournament's sport and country.
    async fn keep_team_player(
        &self,
        stream: &str,
        team: &str,
        player: &TeamPlayer,
        added: Option<(&str, i64)>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let name = player.name().to_string();
        let world_ranking_name = team_player_ranked_as(player);
        // In the sport and country of the tournament whose events these are, since a tournament's
        // events name only its own teams.
        let (ac, gc) = match looking.team_called(&self.unit_of_work, team).await? {
            Some(called) => {
                looking
                    .ids_of(&self.unit_of_work, stream, &world_ranking_name, &called)
                    .await?
            }
            // A team that is not kept is in no tournament, so has no sport to look in.
            None => (None, None),
        };
        self.unit_of_work
            .write(
                "insert into tournament_team_players
               (player_id, team_id, name, world_ranking_name, position, changed_at, slug,
                ac_world_ranking_id, gc_world_ranking_id, world_ranking_player_id)
             values ($1, $2, $3, $4, $5, least(to_timestamp($6 / 1000.0), now()), $7, $8, $9,
                     $10)
             on conflict (player_id) do update
               set name = excluded.name,
                   world_ranking_name = excluded.world_ranking_name,
                   changed_at = excluded.changed_at,
                   slug = coalesce(tournament_team_players.slug, excluded.slug),
                   ac_world_ranking_id = excluded.ac_world_ranking_id,
                   gc_world_ranking_id = excluded.gc_world_ranking_id,
                   world_ranking_player_id = excluded.world_ranking_player_id",
                &[
                    player.id().value().into(),
                    team.into(),
                    (&name).into(),
                    (&world_ranking_name).into(),
                    (added.map_or(ORDER_STEP, |(_, position)| position)).into(),
                    millis_of(occurred_at)?.into(),
                    (added.map(|(slug, _)| slug)).into(),
                    ac.into(),
                    gc.into(),
                    player.world_ranking_player_id().into(),
                ],
            )
            .await?;
        Ok(())
    }

    // The player `player` called, known in the world rankings and found by what an anonymised
    // player is, or called and known by `called` where a pair has one side anonymised, written by
    // `sql`, given the row's id, the name, the slug and the event's moment, in that order. Their slug is written over, as nothing else that changes a player writes
    // over it, since the slug was made of the name. They are no longer one of the world rankings'
    // players, since the rankings know them by the name taken away.
    async fn anonymise(
        &self,
        sql: &'static str,
        player: &str,
        called: Option<&str>,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        let uuid = uuid_of(player);
        let name = called.map_or_else(|| anonymised_name_of(uuid), str::to_owned);
        self.unit_of_work
            .write(
                sql,
                &[
                    player.into(),
                    name.into(),
                    anonymised_slug_of(uuid).into(),
                    millis_of(occurred_at)?.into(),
                ],
            )
            .await?;
        Ok(())
    }

    // `sql`, given the row's id, a place and the event's moment, in that order.
    async fn write_moved(
        &self,
        sql: &'static str,
        id: &str,
        position: i64,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(
                sql,
                &[id.into(), position.into(), millis_of(occurred_at)?.into()],
            )
            .await?;
        Ok(())
    }

    // `sql`, given the row's id and the event's moment, in that order.
    async fn write_moment(
        &self,
        sql: &'static str,
        id: &str,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        self.unit_of_work
            .write(sql, &[id.into(), millis_of(occurred_at)?.into()])
            .await?;
        Ok(())
    }

    // Written to the row of the competition the tournaments' read model made, and never inserted
    // here, so that a competition is kept once whichever read model of it is told first.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn project_competitions(&self, event: &Event) -> Result<(), Failure> {
        match event {
            Event::BlockAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "block",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            Event::KnockoutAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "knockout",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            Event::SwissAdded(added) => {
                self.competition_added(
                    &added.competition_id,
                    &added.name,
                    "swiss",
                    &added.slug,
                    &added.order,
                )
                .await?;
            }
            // A test is called by its teams' short names as they are now, which the view of the
            // competitions' names makes, so it keeps no name of its own.
            Event::TestAdded(added) => {
                self.competition_written(
                    "update competitions
                            set name = null, kind = 'test', slug = $4, position = $5,
                                first_team_id = $2, second_team_id = $3, group_name = $6
                          where competition_id = $1",
                    &[
                        (&added.competition_id).into(),
                        (&added.first_team_id).into(),
                        (&added.second_team_id).into(),
                        (&added.slug).into(),
                        position(&added.order)?.into(),
                        group_name(added.group.as_deref())?.into(),
                    ],
                )
                .await?;
            }
            Event::BlockUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            Event::KnockoutUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            Event::SwissUpdated(updated) => {
                self.competition_renamed(&updated.competition_id, &updated.name)
                    .await?;
            }
            // A competition made another kind keeps its slug and its place, and nothing of the
            // shape of the kind it was: what the kind it is made does not say is left empty, as it
            // is of a competition added as that kind.
            Event::CompetitionMadeBlock(made) => {
                self.competition_made(&made.competition_id, &made.name, "block", MADE_BLOCK)
                    .await?;
            }
            Event::CompetitionMadeKnockout(made) => {
                self.competition_made(&made.competition_id, &made.name, "knockout", MADE_KNOCKOUT)
                    .await?;
            }
            Event::CompetitionMadeSwiss(made) => {
                self.competition_made(&made.competition_id, &made.name, "swiss", MADE_SWISS)
                    .await?;
            }
            Event::TestUpdated(updated) => {
                self.competition_written(
                    "update competitions
                            set first_team_id = $2, second_team_id = $3, group_name = $4
                          where competition_id = $1",
                    &[
                        (&updated.competition_id).into(),
                        (&updated.first_team_id).into(),
                        (&updated.second_team_id).into(),
                        group_name(updated.group.as_deref())?.into(),
                    ],
                )
                .await?;
            }
            // An archived competition is given a number after its name, so that the name can be
            // used again, and goes after the rest.
            Event::CompetitionArchived(archived) => {
                self.competition_written(
                    "update competitions set position = $2, name = coalesce($3, name)
                          where competition_id = $1",
                    &[
                        (&archived.competition_id).into(),
                        position(&archived.order)?.into(),
                        archived
                            .name
                            .as_deref()
                            .map(competition_name)
                            .transpose()?
                            .into(),
                    ],
                )
                .await?;
            }
            Event::CompetitionMoved(moved) => {
                self.competition_written(
                    COMPETITION_MOVED,
                    &[
                        (&moved.competition_id).into(),
                        position(&moved.order)?.into(),
                    ],
                )
                .await?;
            }
            Event::CompetitionsSpacedOut(spaced) => {
                for (place, competition) in (1..).zip(&spaced.competition_ids) {
                    self.competition_written(
                        COMPETITION_MOVED,
                        &[competition.into(), (place * ORDER_STEP).into()],
                    )
                    .await?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    // What a competition is played as: the most hoops a game is played to, and Advantage Golf
    // Croquet, which every competition says; what each match is the best of, which a block and a
    // test say; a block's rounds and tie break, which its placings are worked out by; a knockout's
    // draw; and how many matches a test is expected to have.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each kind of event, read best side by side"
    )]
    async fn project_rules(&self, event: &Event) -> Result<(), Failure> {
        let (rules, best_of) = match event {
            Event::BlockAdded(added) => {
                self.block_rules(&added.competition_id, &added.rounds, &added.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    Some(&added.best_of),
                )
            }
            Event::BlockUpdated(updated) => {
                self.block_rules(&updated.competition_id, &updated.rounds, &updated.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    Some(&updated.best_of),
                )
            }
            Event::KnockoutAdded(added) => {
                self.draw_kept(
                    &added.competition_id,
                    &added.places,
                    &added.rounds,
                    Some(added.losers_of_competition_id.is_some()),
                )
                .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    None,
                )
            }
            Event::KnockoutUpdated(updated) => {
                self.draw_kept(
                    &updated.competition_id,
                    &updated.places,
                    &updated.rounds,
                    None,
                )
                .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    None,
                )
            }
            Event::SwissAdded(added) => (
                Rules {
                    competition: &added.competition_id,
                    maximum_hoops: &added.maximum_hoops,
                    advantage: added.advantage,
                },
                None,
            ),
            Event::SwissUpdated(updated) => (
                Rules {
                    competition: &updated.competition_id,
                    maximum_hoops: &updated.maximum_hoops,
                    advantage: updated.advantage,
                },
                None,
            ),
            Event::CompetitionMadeBlock(made) => {
                self.block_rules(&made.competition_id, &made.rounds, &made.tie_break)
                    .await?;
                (
                    Rules {
                        competition: &made.competition_id,
                        maximum_hoops: &made.maximum_hoops,
                        advantage: Some(made.advantage),
                    },
                    Some(&made.best_of),
                )
            }
            // Taking nobody's losers, since only a knockout added as a losers knockout does.
            Event::CompetitionMadeKnockout(made) => {
                self.draw_kept(
                    &made.competition_id,
                    &made.places,
                    &made.rounds,
                    Some(false),
                )
                .await?;
                (
                    Rules {
                        competition: &made.competition_id,
                        maximum_hoops: &made.maximum_hoops,
                        advantage: Some(made.advantage),
                    },
                    None,
                )
            }
            Event::CompetitionMadeSwiss(made) => (
                Rules {
                    competition: &made.competition_id,
                    maximum_hoops: &made.maximum_hoops,
                    advantage: Some(made.advantage),
                },
                None,
            ),
            Event::TestAdded(added) => {
                self.test_rules(&added.competition_id, &added.expected_matches)
                    .await?;
                (
                    Rules {
                        competition: &added.competition_id,
                        maximum_hoops: &added.maximum_hoops,
                        advantage: added.advantage,
                    },
                    Some(&added.best_of),
                )
            }
            Event::TestUpdated(updated) => {
                self.test_rules(&updated.competition_id, &updated.expected_matches)
                    .await?;
                (
                    Rules {
                        competition: &updated.competition_id,
                        maximum_hoops: &updated.maximum_hoops,
                        advantage: updated.advantage,
                    },
                    Some(&updated.best_of),
                )
            }
            _ => return Ok(()),
        };
        // Said as no most is kept as said, with no most; never said is left to the tournament's
        // sport, which the page knows and the table does not.
        let (maximum_hoops, said) = match rules.maximum_hoops {
            Maybe::Absent => (None, false),
            Maybe::Null => (None, true),
            Maybe::Value(most) => (Some(count(most)?), true),
        };
        self.competition_written(
            "update competitions
                    set maximum_hoops = $2, maximum_hoops_said = $3, advantage = $4,
                        best_of = coalesce($5, best_of)
                  where competition_id = $1",
            &[
                rules.competition.into(),
                maximum_hoops.into(),
                said.into(),
                rules.advantage.unwrap_or(false).into(),
                best_of.map(count).transpose()?.into(),
            ],
        )
        .await
    }

    async fn block_rules(
        &self,
        competition: &str,
        rounds: &Number,
        tie_break: &str,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set rounds = $2, tie_break = $3 where competition_id = $1",
            &[competition.into(), count(rounds)?.into(), tie_break.into()],
        )
        .await
    }

    // A knockout's draw, which its matches are played out against: its places and what each round
    // is the best of, and, when it is added, whether its places are filled by order, as a losers
    // knockout's are, which an update does not change.
    async fn draw_kept(
        &self,
        competition: &str,
        places: &Number,
        rounds: &[Number],
        placed_by_order: Option<bool>,
    ) -> Result<(), Failure> {
        let rounds = rounds
            .iter()
            .map(count)
            .collect::<Result<Vec<i32>, Failure>>()?;
        self.competition_written(
            "update competitions
                    set draw_places = $2, draw_rounds = $3,
                        placed_by_order = coalesce($4, placed_by_order)
                  where competition_id = $1",
            &[
                competition.into(),
                count(places)?.into(),
                rounds.into(),
                placed_by_order.into(),
            ],
        )
        .await
    }

    async fn test_rules(
        &self,
        competition: &str,
        expected_matches: &Number,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set expected_matches = $2 where competition_id = $1",
            &[competition.into(), count(expected_matches)?.into()],
        )
        .await
    }

    async fn competition_added(
        &self,
        competition: &str,
        name: &str,
        kind: &str,
        slug: &str,
        order: &Number,
    ) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set name = $2, kind = $3, slug = $4, position = $5
                  where competition_id = $1",
            &[
                competition.into(),
                competition_name(name)?.into(),
                kind.into(),
                slug.into(),
                position(order)?.into(),
            ],
        )
        .await
    }

    // `sql` is one of `MADE_BLOCK`, `MADE_KNOCKOUT` and `MADE_SWISS`, given the competition, its
    // name and its kind, in that order.
    async fn competition_made(
        &self,
        competition: &str,
        name: &str,
        kind: &str,
        sql: &'static str,
    ) -> Result<(), Failure> {
        self.competition_written(
            sql,
            &[
                competition.into(),
                competition_name(name)?.into(),
                kind.into(),
            ],
        )
        .await
    }

    async fn competition_renamed(&self, competition: &str, name: &str) -> Result<(), Failure> {
        self.competition_written(
            "update competitions set name = $2 where competition_id = $1",
            &[competition.into(), competition_name(name)?.into()],
        )
        .await
    }

    // Writes what an event says of a competition to the row the tournaments' read model has made
    // of it, which is why that is projected first. A row that is not there says it was not, and is
    // not skipped in silence: the competition would never be shown, and nothing would say why.
    //
    // While the read models are made again the write is kept back, and a row that is not there is
    // said when it is sent.
    async fn competition_written(&self, sql: &str, values: &[Value]) -> Result<(), Failure> {
        self.unit_of_work
            .write_to_one_row(
                sql,
                values,
                Box::new(|| {
                    "A competition has no row to write to: TournamentContents is projected after Tournaments."
                        .into()
                }),
            )
            .await
    }

    // The player as they are now. Their slug and order are only said when they are added, and the
    // slug is what their page is found by whatever they are renamed, so an update keeps the ones
    // they have, and the order is changed only by the events that move them. Their
    // world ranking id is looked for by what they are now, in the tournament's sport and country
    // as the tournaments' read model holds them.
    async fn keep_player(
        &self,
        stream: &str,
        player: &TournamentPlayer,
        added: Option<(&str, i64)>,
        occurred_at: &str,
        looking: &mut Looking,
    ) -> Result<(), Failure> {
        let name = player.name().to_string();
        let world_ranking_name = player_ranked_as(player);
        let represents: Vec<String> = player
            .representing()
            .map(str::to_owned)
            .into_iter()
            .collect();
        let (ac, gc) = looking
            .ids_of(&self.unit_of_work, stream, &world_ranking_name, &represents)
            .await?;
        // Every moment is never later than now, as a read model's moments never are, since an
        // event can say anything.
        self.unit_of_work
            .write(
                "insert into tournament_players
               (player_id, tournament_id, name, world_ranking_name, handicap, representing, flag,
                slug, changed_at, ac_world_ranking_id, gc_world_ranking_id, position,
                world_ranking_player_id)
             values ($1, $2, $3, $4, $5::numeric, $6, $7, $8,
                     least(to_timestamp($9 / 1000.0), now()), $10, $11, $12, $13)
             on conflict (player_id) do update
               set changed_at = excluded.changed_at,
                   name = excluded.name,
                   world_ranking_name = excluded.world_ranking_name,
                   handicap = excluded.handicap,
                   representing = excluded.representing,
                   flag = excluded.flag,
                   slug = coalesce(tournament_players.slug, excluded.slug),
                   ac_world_ranking_id = excluded.ac_world_ranking_id,
                   gc_world_ranking_id = excluded.gc_world_ranking_id,
                   world_ranking_player_id = excluded.world_ranking_player_id",
                &[
                    player.id().value().into(),
                    stream.into(),
                    (&name).into(),
                    (&world_ranking_name).into(),
                    player.handicap().into(),
                    player.representing().into(),
                    player.flag().map(ToString::to_string).into(),
                    (added.map(|(slug, _)| slug)).into(),
                    millis_of(occurred_at)?.into(),
                    ac.into(),
                    gc.into(),
                    (added.map_or(ORDER_STEP, |(_, position)| position)).into(),
                    player.world_ranking_player_id().into(),
                ],
            )
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for TournamentContents {
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
    /// Nor where `CompetitionName::new`, `Team::new` or `TournamentPlayer::new` does, and each says
    /// why it does not.
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, events, false).await
    }
}

// Where a competition's page is on the public site. A test has its own part of the tournament's
// address, as its page does.
fn address_of(tournament: &str, kind: &str, slug: &str) -> String {
    let part = if kind == "test" {
        "tests"
    } else {
        "competitions"
    };
    format!("{tournament}/{part}/{slug}")
}

fn moment(millis: i64) -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(millis).map_err(as_refusal)?)
}

type TournamentRow = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    bool,
    bool,
    i64,
);

// A player in use: their id, name, world ranking name, handicap, what they represent, and their
// order as the tournament keeps it, which a player added by a build from before it was kept has
// none of.
type PlayerRow = (
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
);

// A tournament's address, and a competition of it where it has the one asked for.
type CompetitionRow = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<bool>,
    Option<i64>,
);

// Every team's players are read at once and shared out, so that a tournament of many teams is two
// questions of the database rather than one for each team.
async fn teams_for_apps(
    connection: &mut PgConnection,
    tournament: &str,
) -> Result<Vec<TeamForApps>, Failure> {
    let teams: Vec<(String, String, String)> = sqlx::query_as(
        "select team_id, name, short_name from tournament_teams
          where tournament_id = $1 and not archived
          order by position, team_id",
    )
    .bind(tournament)
    .fetch_all(&mut *connection)
    .await?;
    let team_players: Vec<(String, String, String, String)> = sqlx::query_as(
        "select p.player_id, p.team_id, p.name, p.world_ranking_name
           from tournament_team_players p
           join tournament_teams t on t.team_id = p.team_id
          where t.tournament_id = $1 and not p.archived",
    )
    .bind(tournament)
    .fetch_all(&mut *connection)
    .await?;

    Ok(teams
        .into_iter()
        .map(|(id, name, short_name)| {
            let mut players: Vec<TeamPlayerForApps> = team_players
                .iter()
                .filter(|(_, team, _, _)| *team == id)
                .map(|(id, _, name, world_ranking_name)| TeamPlayerForApps {
                    id: id.clone(),
                    name: name.clone(),
                    world_ranking_name: world_ranking_name.clone(),
                })
                .collect();
            players.sort_by(|one, other| by_name(&one.name, &other.name));
            TeamForApps {
                id,
                name,
                short_name,
                players,
            }
        })
        .collect())
}

#[async_trait]
impl Asked for TournamentContents {
    /// The tournament `tournament`, by its id as it is written, of the website `website`, with its
    /// competitions in use, its players and its teams; nothing where there is none there, or it is
    /// archived, and nothing for what is no id at all.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `by_name` does, and it says why it does not.
    async fn tournament(
        &self,
        website: &str,
        tournament: &str,
    ) -> Result<Option<TournamentForAppsRead>, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // The days as text, since a day is what is kept, and the moments in milliseconds.
        let row: Option<TournamentRow> = sqlx::query_as(
            "select t.tournament_id, t.name, to_char(t.starts, 'YYYY-MM-DD'),
                    to_char(t.finishes, 'YYYY-MM-DD'), t.country, t.region, t.sport, t.address,
                    t.national, t.international,
                    round(extract(epoch from t.changed_at) * 1000)::bigint
               from tournaments t
              where t.tournament_id = $1 and t.website = $2 and not t.archived",
        )
        .bind(tournament)
        .bind(website)
        .fetch_optional(&mut *connection.get())
        .await?;
        let Some((
            id,
            name,
            starts,
            finishes,
            country,
            region,
            sport,
            address,
            national,
            international,
            changed_at,
        )) = row
        else {
            return Ok(None);
        };

        // A test's name is its teams' short names as they are now, which the view makes. A row
        // with no kind is one the tournaments' read model made that nothing has said what is yet.
        let competitions: Vec<(String, String, String, String, i64)> = sqlx::query_as(
            "select c.competition_id, n.name, c.kind, c.slug,
                    round(extract(epoch from c.changed_at) * 1000)::bigint
               from competitions c
               join competition_names n on n.competition_id = c.competition_id
              where c.tournament_id = $1 and not c.archived and c.kind is not null
              order by c.position, c.competition_id",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;
        let mut players: Vec<PlayerRow> = sqlx::query_as(
            "select player_id, name, world_ranking_name, trim_scale(handicap)::text,
                    representing, position::bigint
               from tournament_players
              where tournament_id = $1 and not archived",
        )
        .bind(tournament)
        .fetch_all(&mut *connection.get())
        .await?;

        let competitions = competitions
            .into_iter()
            .map(|(id, name, kind, slug, changed_at)| {
                Ok(CompetitionForApps {
                    address: address_of(&address, &kind, &slug),
                    id,
                    name,
                    kind,
                    changed_at: moment(changed_at)?,
                })
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        // In the tournament's order, with a player kept with none after those kept with one, and
        // by name in the order a reader looks for one in a list where two have the same order,
        // which the tournament never gives but nothing here can rule out. The place is counted
        // among the players in use, so an archived player takes none.
        players.sort_by(|one, other| {
            (one.5.is_none(), one.5)
                .cmp(&(other.5.is_none(), other.5))
                .then_with(|| by_name(&one.1, &other.1))
        });
        let players: Vec<PlayerForApps> = (1..)
            .zip(players)
            .map(
                |(position, (id, name, world_ranking_name, handicap, representing, _))| {
                    PlayerForApps {
                        id,
                        name,
                        world_ranking_name,
                        handicap,
                        representing,
                        position,
                    }
                },
            )
            .collect();
        let teams = teams_for_apps(connection.get(), tournament).await?;

        Ok(Some(TournamentForAppsRead {
            id,
            name,
            starts,
            finishes,
            country,
            region,
            sport,
            address,
            national,
            international,
            changed_at: moment(changed_at)?,
            competitions,
            players,
            teams,
        }))
    }

    /// The competition `competition` of the tournament `tournament` of the website `website`, not
    /// archived, or why there is none.
    async fn competition(
        &self,
        website: &str,
        tournament: &str,
        competition: &str,
    ) -> Result<CompetitionOfApps, Failure> {
        let mut connection = self.unit_of_work.connection()?;
        // The tournament first and the competition joined to it, so that a tournament with no such
        // competition is told apart from no tournament at all.
        let row: Option<CompetitionRow> = sqlx::query_as(
            "select t.address, c.competition_id, n.name, c.kind, c.slug, c.archived,
                    round(extract(epoch from c.changed_at) * 1000)::bigint
               from tournaments t
               left join competitions c
                 on c.competition_id = $3 and c.tournament_id = t.tournament_id
               left join competition_names n on n.competition_id = c.competition_id
              where t.tournament_id = $1 and t.website = $2 and not t.archived",
        )
        .bind(tournament)
        .bind(website)
        .bind(competition)
        .fetch_optional(&mut *connection.get())
        .await?;
        let Some((address, id, name, kind, slug, archived, changed_at)) = row else {
            return Ok(CompetitionOfApps::NoTournament);
        };
        let (Some(id), Some(name), Some(kind), Some(slug), Some(false), Some(changed_at)) =
            (id, name, kind, slug, archived, changed_at)
        else {
            return Ok(CompetitionOfApps::NoCompetition);
        };
        Ok(CompetitionOfApps::Competition {
            address: address_of(&address, &kind, &slug),
            head: CompetitionHead {
                id,
                name,
                kind,
                changed_at: moment(changed_at)?,
            },
        })
    }
}

// The player a tournament's event adds or updates, and what it says they are: read before any of
// the events is written as well as when each is, so that every name the world rankings are asked
// for is known before the first player is kept (`Looking`).
fn tournament_player_said(event: &Event) -> Option<(&str, TournamentPlayerDetails<'_>)> {
    match event {
        Event::TournamentPlayerAdded(added) => Some((
            added.player_id.as_str(),
            TournamentPlayerDetails {
                name: &added.name,
                representing: added.representing.as_deref(),
                handicap: added.handicap.as_deref(),
                flag: added.flag.as_deref(),
                world_ranking_name: added.world_ranking_name.as_deref(),
                world_ranking_player_id: added.world_ranking_player_id.as_deref(),
            },
        )),
        _ => player_updated(event).map(|(id, details, _)| (id, details)),
    }
}

// The same of a team's player.
fn team_player_said(event: &Event) -> Option<(&str, TeamPlayerDetails<'_>)> {
    let (id, name, world_ranking_name, world_ranking_player_id) = match event {
        Event::TeamPlayerAdded(added) => (
            &added.player_id,
            &added.name,
            &added.world_ranking_name,
            &added.world_ranking_player_id,
        ),
        Event::TeamPlayerUpdated(updated) => (
            &updated.player_id,
            &updated.name,
            &updated.world_ranking_name,
            &updated.world_ranking_player_id,
        ),
        Event::TeamPlayerUpdatedV2(updated) => (
            &updated.player_id,
            &updated.name,
            &updated.world_ranking_name,
            &updated.world_ranking_player_id,
        ),
        _ => return None,
    };
    Some((
        id.as_str(),
        TeamPlayerDetails {
            name,
            world_ranking_name: world_ranking_name.as_deref(),
            world_ranking_player_id: world_ranking_player_id.as_deref(),
        },
    ))
}

// Either version of a player's update, which differ only in whether an account caused it
// (`follow_world_ranking_rename.feature`): the player's id, what they now are, and when.
fn player_updated(event: &Event) -> Option<(&str, TournamentPlayerDetails<'_>, &str)> {
    let (id, details, at) = match event {
        Event::TournamentPlayerUpdated(updated) => (
            updated.player_id.as_str(),
            TournamentPlayerDetails {
                name: &updated.name,
                representing: updated.representing.as_deref(),
                handicap: updated.handicap.as_deref(),
                flag: updated.flag.as_deref(),
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            },
            updated.occurred_at.as_str(),
        ),
        Event::TournamentPlayerUpdatedV2(updated) => (
            updated.player_id.as_str(),
            TournamentPlayerDetails {
                name: &updated.name,
                representing: updated.representing.as_deref(),
                handicap: updated.handicap.as_deref(),
                flag: updated.flag.as_deref(),
                world_ranking_name: updated.world_ranking_name.as_deref(),
                world_ranking_player_id: updated.world_ranking_player_id.as_deref(),
            },
            updated.occurred_at.as_str(),
        ),
        _ => return None,
    };
    Some((id, details, at))
}
