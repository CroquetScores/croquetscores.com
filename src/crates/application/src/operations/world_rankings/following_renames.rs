//! The tournaments following the rankings when a list kept renames a world ranking player that one
//! of their players is tied to (`import_world_ranking_players.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{TournamentId, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::Failure;
use crate::world_ranking_players::{RenamedWorldRankingPlayer, RenamesFollowed, TournamentsTiedTo};

/// The tournaments, found by the read models of their players and changed through their events.
pub struct FollowingRenames<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    tied: Arc<dyn TournamentsTiedTo>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for FollowingRenames<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FollowingRenames")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> FollowingRenames<E> {
    /// Following into `tournaments`, those `tied` says have a player tied to the player renamed.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        tied: Arc<dyn TournamentsTiedTo>,
    ) -> Self {
        Self { tournaments, tied }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> RenamesFollowed for FollowingRenames<E> {
    // The read models say which tournaments to look in, and each tournament says, from its own
    // events, which of its players follow: a read model a moment behind finds a tournament that
    // then follows nobody, rather than changing a player who is no longer tied.
    async fn follow(
        &self,
        renamed: &[RenamedWorldRankingPlayer],
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        for player in renamed {
            for written in self.tied.tournaments_tied_to(&player.id).await? {
                let id = TournamentId::from_str(&written)?;
                let Some(mut tournament) = self.tournaments.load(&id).await? else {
                    continue;
                };
                tournament.follow_world_ranking_rename(&player.id, &player.name, at);
                self.tournaments.save(&mut tournament).await?;
            }
        }
        Ok(())
    }
}
