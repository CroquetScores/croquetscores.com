//! The tournaments following the rankings when a list kept renames a world ranking player that one
//! of their players is tied to, or was known by name as (`import_world_ranking_players.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::{
    RenameToFollow, TournamentId, TournamentState,
};

use serde_json::json;

use crate::aggregate_repository::AggregateRepository;
use crate::mediator::failure::Failure;
use crate::ports::events::event_store::EventStore;
use crate::ports::logs::error_log::ErrorLog;
use crate::ports::world_rankings::world_ranking_players::{
    RenamedWorldRankingPlayer, RenamesFollowed, TournamentsTiedTo,
};

/// The tournaments, found by the read models of their players and changed through their events.
pub struct FollowingRenames<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    tied: Arc<dyn TournamentsTiedTo>,
    errors: Arc<dyn ErrorLog>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for FollowingRenames<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FollowingRenames")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> FollowingRenames<E> {
    /// Following into `tournaments`, those `tied` says have a player tied to the player renamed,
    /// and saying to `errors` each that could not.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        tied: Arc<dyn TournamentsTiedTo>,
        errors: Arc<dyn ErrorLog>,
    ) -> Self {
        Self {
            tournaments,
            tied,
            errors,
        }
    }

    // One tournament, read, changed and saved.
    async fn follow_in(
        &self,
        written: &str,
        player: &RenamedWorldRankingPlayer,
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        let id = TournamentId::from_str(written)?;
        let Some(mut tournament) = self.tournaments.load(&id).await? else {
            return Ok(());
        };
        let known_by_name: Vec<String> = player
            .known_by_name
            .iter()
            .filter(|known| known.tournament_id == written)
            .map(|known| known.player_id.clone())
            .collect();
        tournament.follow_world_ranking_rename(
            &RenameToFollow {
                world_ranking_player_id: &player.id,
                was: &player.was,
                name: &player.name,
                known_by_name: &known_by_name,
            },
            at,
        );
        self.tournaments.save(&mut tournament).await
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> RenamesFollowed for FollowingRenames<E> {
    /// # Panics
    ///
    /// Never in practice, as `Tournament::follow_world_ranking_rename` says: a player changed in
    /// nothing but a world ranking name that is one is a player.
    // The read models say which tournaments to look in, and each tournament says, from its own
    // events, which of its players follow: a read model a moment behind finds a tournament that
    // then follows nobody, rather than changing a player who is no longer tied.
    async fn follow(
        &self,
        renamed: &[RenamedWorldRankingPlayer],
        at: ReadOnlyDate,
    ) -> Result<(), Failure> {
        for player in renamed {
            // A tournament with players both tied and known by name is reached both ways, and
            // following it twice would load and save it twice: once follows every player it has.
            let mut tournaments = self.tied.tournaments_tied_to(&player.id).await?;
            tournaments.extend(
                player
                    .known_by_name
                    .iter()
                    .map(|known| known.tournament_id.clone()),
            );
            tournaments.sort();
            tournaments.dedup();
            for written in tournaments {
                // Passed over, so that one tournament does not keep the new name from the list
                // and from every other (`import_world_ranking_players.feature`). An append the
                // store refuses is undone to its savepoint, so the transaction goes on.
                if let Err(failure) = self.follow_in(&written, player, at).await {
                    self.errors.error(
                        "A tournament did not follow a world ranking player's rename.",
                        &json!({
                            "tournamentId": written,
                            "worldRankingPlayerId": player.id,
                            "name": player.name,
                            "failure": failure.to_string(),
                        }),
                    );
                }
            }
        }
        Ok(())
    }
}
