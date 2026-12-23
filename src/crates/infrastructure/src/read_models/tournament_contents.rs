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

// Each part of what is kept, and what is asked of it, in a module of its own.
mod asked;
mod competitions;
mod looking;
mod players;
mod teams;

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::failure::as_refusal;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};

use crate::database::unit_of_work::UnitOfWork;
use crate::read_models::competition_standings::{StandingsToMake, stand_competition};
use crate::world_rankings::ids::look_for_ids_again;
use looking::Looking;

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
