//! What is in each tournament, kept as the tournament's events say, so that the API and the pages
//! ask nothing of the events (`tournament_contents.feature`).
//!
//! Only the tournament's players are kept here so far. Its teams and their players, and what the
//! TypeScript site keeps of its competitions, come with the operations that add them.
//!
//! Written event by event from the tournament's own stream, so that an event changes only the rows
//! it is about, and no stream has to come before another when the read model is made again. Each
//! event is written so that writing it twice leaves what writing it once did.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerId,
};

use crate::unit_of_work::UnitOfWork;
use crate::world_ranking_ids::{look_for_ids_again, world_ranking_ids_of};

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
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(|failure| failure.code())?
        .to_millis())
}

// What an event says of a player made into what the tournament makes of it: a name written as the
// domain writes it, a handicap as it keeps one, and the name the world rankings know them by,
// which is their name where none was given. So what is kept is what the tournament says, and not
// what was typed. Their place and their address are not asked of what is made here.
fn player_of(id: &str, details: &TournamentPlayerDetails<'_>) -> Result<TournamentPlayer, Failure> {
    let id = TournamentPlayerId::read(id).map_err(|failure| failure.code())?;
    let anywhere = Slug::read("anywhere").map_err(|failure| failure.code())?;
    Ok(TournamentPlayer::from(id, details, anywhere, 1.0).map_err(|failure| failure.code())?)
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
        sqlx::query("truncate tournament_players")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of the tournament `stream` again from `events`, its events in the order they
    /// were kept. A tournament's rows depend on its own stream, and on the tournaments' read
    /// model, which is made again before this is.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }

    async fn project_events(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        // Only a tournament's own stream says what is in it.
        if !stream.starts_with("tournament/") {
            return Ok(());
        }
        for event in events {
            match event {
                // The sport or the country it is played in may be what is new, and a player's
                // world ranking id is looked for by both.
                Event::TournamentCreated(_) | Event::TournamentUpdated(_) => {
                    let mut connection = self.unit_of_work.connection()?;
                    look_for_ids_again(connection.get(), None, Some(stream)).await?;
                }
                Event::TournamentPlayerAdded(added) => {
                    let player = player_of(
                        &added.player_id,
                        &TournamentPlayerDetails {
                            name: &added.name,
                            representing: added.representing.as_deref(),
                            handicap: added.handicap.as_deref(),
                            flag: added.flag.as_deref(),
                            world_ranking_name: added.world_ranking_name.as_deref(),
                        },
                    )?;
                    self.keep_player(stream, &player, Some(&added.slug), &added.occurred_at)
                        .await?;
                }
                Event::TournamentPlayerUpdated(updated) => {
                    let player = player_of(
                        &updated.player_id,
                        &TournamentPlayerDetails {
                            name: &updated.name,
                            representing: updated.representing.as_deref(),
                            handicap: updated.handicap.as_deref(),
                            flag: updated.flag.as_deref(),
                            world_ranking_name: updated.world_ranking_name.as_deref(),
                        },
                    )?;
                    self.keep_player(stream, &player, None, &updated.occurred_at)
                        .await?;
                }
                Event::TournamentPlayerArchived(archived) => {
                    self.set_archived(&archived.player_id, true, &archived.occurred_at)
                        .await?;
                }
                Event::TournamentPlayerRestored(restored) => {
                    self.set_archived(&restored.player_id, false, &restored.occurred_at)
                        .await?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    // The player as they are now. Their slug is only said when they are added, and is what their
    // page is found by whatever they are renamed, so an update keeps the one they have. Their
    // world ranking id is looked for by what they are now, in the tournament's sport and country
    // as the tournaments' read model holds them.
    async fn keep_player(
        &self,
        stream: &str,
        player: &TournamentPlayer,
        slug: Option<&str>,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        let name = player.name().to_string();
        let world_ranking_name = player
            .world_ranking_name()
            .map_or_else(|| name.clone(), ToString::to_string);
        let represents: Vec<String> = player
            .representing()
            .map(str::to_owned)
            .into_iter()
            .collect();
        let mut connection = self.unit_of_work.connection()?;
        let held: Option<(String, Option<String>)> =
            sqlx::query_as("select sport, country from tournaments where tournament_id = $1")
                .bind(stream)
                .fetch_optional(&mut *connection.get())
                .await?;
        let (sport, country) = held.map_or((None, None), |(sport, country)| (Some(sport), country));
        let (ac, gc) = world_ranking_ids_of(
            connection.get(),
            sport.as_deref(),
            &world_ranking_name,
            &represents,
            country.as_deref(),
        )
        .await?;
        // Every moment is never later than now, as a read model's moments never are, since an
        // event can say anything.
        sqlx::query(
            "insert into tournament_players
               (player_id, tournament_id, name, world_ranking_name, handicap, representing, flag,
                slug, changed_at, ac_world_ranking_id, gc_world_ranking_id)
             values ($1, $2, $3, $4, $5::numeric, $6, $7, $8,
                     least(to_timestamp($9 / 1000.0), now()), $10, $11)
             on conflict (player_id) do update
               set changed_at = excluded.changed_at,
                   name = excluded.name,
                   world_ranking_name = excluded.world_ranking_name,
                   handicap = excluded.handicap,
                   representing = excluded.representing,
                   flag = excluded.flag,
                   slug = coalesce(tournament_players.slug, excluded.slug),
                   ac_world_ranking_id = excluded.ac_world_ranking_id,
                   gc_world_ranking_id = excluded.gc_world_ranking_id",
        )
        .bind(player.id().value())
        .bind(stream)
        .bind(&name)
        .bind(&world_ranking_name)
        .bind(player.handicap())
        .bind(player.representing())
        .bind(player.flag().map(ToString::to_string))
        .bind(slug)
        .bind(millis_of(occurred_at)?)
        .bind(ac)
        .bind(gc)
        .execute(&mut *connection.get())
        .await?;
        Ok(())
    }

    async fn set_archived(
        &self,
        player: &str,
        archived: bool,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        sqlx::query(
            "update tournament_players
                set archived = $2, changed_at = least(to_timestamp($3 / 1000.0), now())
              where player_id = $1",
        )
        .bind(player)
        .bind(archived)
        .bind(millis_of(occurred_at)?)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for TournamentContents {
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(stream, events).await
    }
}
