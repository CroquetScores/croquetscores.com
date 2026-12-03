//! The names a search of a website finds, kept in step with every append, so that a search finds
//! them without replaying every tournament there is (`search_by_website.feature`).
//!
//! Only the players are kept here so far: each with their name as a search looks in it, and the
//! person they are, which tells one person's places in many tournaments from another's. The rest
//! of each player is the tournament's (`every_player`, over `tournament_contents.rs`). The names of
//! the tournaments and the competitions, which the TypeScript site keeps beside them, come with the
//! searches that find them.
//!
//! It also answers what players represent, as the player dialog offers it
//! (`representing_matching.feature`), from these players joined to the tournament's.
//!
//! Each event is written so that writing it twice leaves what writing it once did.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::players_representing::PlayersRepresenting;
use croquetscores_application::projection::Projection;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::{Slug, SlugError, folded_for_search, trim};
use croquetscores_domain::tournaments::value_objects::pair_name::pair_members;

use crate::postgres_world_ranking_players::literally;
use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct SearchByWebsite {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for SearchByWebsite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SearchByWebsite")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(|failure| failure.code())?
        .to_millis())
}

// A name with no letter or digit makes no address. A slug that reading back refuses is a fault in
// the site, as the TypeScript site's `canMakeASlug` holds, and is not passed over as none.
fn slug_of(name: &str) -> Result<Option<String>, Failure> {
    match Slug::from_name(name) {
        Ok(slug) => Ok(Some(slug.as_str().to_owned())),
        Err(SlugError::Empty) => Ok(None),
        Err(SlugError::Malformed) => Err(format!(
            "The address made of {name:?} is not one that reading it back accepts."
        )
        .into()),
    }
}

// What makes two players one person is the address their world ranking name makes, as a
// tournament's players are told apart by theirs. A name that makes none, as one of nothing but
// punctuation, is the player's own name's address instead, which every player's name can make.
//
// A doubles pair is a player like any other, written with whichever of its two first, so "Sam &
// Alex" and "Alex & Sam" would be two people by their names. The pair's address is made of the two
// players' addresses in alphabetical order, so that it is the same whichever way round it was
// written, with two hyphens between them. A slug never has two hyphens together, so no player's
// address can be a pair's.
//
// The order is the TypeScript site's, which compares UTF-16 code units, so that both sites make
// the one person of a pair whose letters lie on either side of the surrogates.
fn person_of(world_ranking_name: &str, name: &str) -> Result<String, Failure> {
    let known = if slug_of(world_ranking_name)?.is_some() {
        world_ranking_name
    } else {
        name
    };
    if let Some((first, second)) = pair_members(known)
        && let (Some(first), Some(second)) = (slug_of(&first)?, slug_of(&second)?)
    {
        let mut members = [first, second];
        members.sort_by(|one, other| one.encode_utf16().cmp(other.encode_utf16()));
        return Ok(members.join("--"));
    }
    slug_of(known)?.ok_or_else(|| format!("No address can be made of the player {name:?}.").into())
}

impl SearchByWebsite {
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
        sqlx::query("truncate search_by_website_players")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of the stream `stream` again from `events`, its events in the order they
    /// were kept. Nothing one stream writes depends on another's having been written first.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(
        &self,
        _stream: &str,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(events).await
    }

    async fn project_events(&self, events: &[Event]) -> Result<(), Failure> {
        for event in events {
            match event {
                Event::TournamentPlayerAdded(added) => {
                    self.player_kept(
                        &added.player_id,
                        &added.name,
                        added.world_ranking_name.as_deref(),
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::TournamentPlayerUpdated(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                Event::TeamPlayerAdded(added) => {
                    self.player_kept(
                        &added.player_id,
                        &added.name,
                        added.world_ranking_name.as_deref(),
                        &added.occurred_at,
                    )
                    .await?;
                }
                Event::TeamPlayerUpdated(updated) => {
                    self.player_kept(
                        &updated.player_id,
                        &updated.name,
                        updated.world_ranking_name.as_deref(),
                        &updated.occurred_at,
                    )
                    .await?;
                }
                // Whether the player is archived is the tournament's to say; what is the search's
                // is when the row last changed.
                Event::TournamentPlayerArchived(archived) => {
                    self.player_changed(&archived.player_id, &archived.occurred_at)
                        .await?;
                }
                Event::TournamentPlayerRestored(restored) => {
                    self.player_changed(&restored.player_id, &restored.occurred_at)
                        .await?;
                }
                Event::TeamPlayerArchived(archived) => {
                    self.player_changed(&archived.player_id, &archived.occurred_at)
                        .await?;
                }
                Event::TeamPlayerRestored(restored) => {
                    self.player_changed(&restored.player_id, &restored.occurred_at)
                        .await?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    // Added and updated are one upsert, so that projecting either twice leaves what projecting it
    // once did. No moment is later than now, as a read model's moments never are, since an event can
    // say anything.
    async fn player_kept(
        &self,
        player: &str,
        name: &str,
        world_ranking_name: Option<&str>,
        occurred_at: &str,
    ) -> Result<(), Failure> {
        // A blank one is none, as the domain reads it.
        let known = world_ranking_name
            .filter(|ranked| !trim(ranked).is_empty())
            .unwrap_or(name);
        sqlx::query(
            "insert into search_by_website_players (player_id, folded_name, person, changed_at)
             values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
             on conflict (player_id) do update
               set folded_name = excluded.folded_name,
                   person = excluded.person,
                   changed_at = excluded.changed_at",
        )
        .bind(player)
        .bind(folded_for_search(known))
        .bind(person_of(known, name)?)
        .bind(millis_of(occurred_at)?)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    async fn player_changed(&self, player: &str, occurred_at: &str) -> Result<(), Failure> {
        sqlx::query(
            "update search_by_website_players
                set changed_at = least(to_timestamp($2 / 1000.0), now())
              where player_id = $1",
        )
        .bind(player)
        .bind(millis_of(occurred_at)?)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for SearchByWebsite {
    async fn project(
        &self,
        _stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.project_events(events).await
    }
}

// What a player represents is the tournament's to keep, in `every_player`; what is the search's is
// the order the players were first kept in, which says which of two spellings that differ only in
// case was kept first.
#[async_trait]
impl PlayersRepresenting for SearchByWebsite {
    async fn beginning(&self, typed: &str, most: usize) -> Result<Vec<String>, Failure> {
        let pattern = literally(typed);
        let found = sqlx::query_scalar(
            "select representing
               from (select distinct on (lower(e.representing)) e.representing
                       from search_by_website_players p
                       join every_player e on e.player_id = p.player_id
                      where not e.archived
                        and e.representing is not null
                        and (lower(e.representing) like lower($1) escape '\\'
                          or lower(e.representing) like lower($2) escape '\\'
                          or lower(e.representing) like lower($3) escape '\\')
                      order by lower(e.representing), p.kept) as once
              order by representing
              limit $4",
        )
        .bind(format!("{pattern}%"))
        .bind(format!("% {pattern}%"))
        .bind(format!("%-{pattern}%"))
        .bind(i64::try_from(most).unwrap_or(i64::MAX))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(found)
    }
}
