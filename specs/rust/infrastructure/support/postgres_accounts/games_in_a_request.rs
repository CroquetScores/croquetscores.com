//! The application's games, each asking a request of its own.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::games::{Games, GamesKeptByCompetitions};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{
    KnockoutRoundsPlayed, TestPlayed, TournamentId,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;

use crate::kept_accounts::Store;

/// The application's games, each asking a request of its own, as an operation's asking is part of
/// the request it serves.
pub(super) struct GamesInARequest {
    pub(super) games: GamesKeptByCompetitions<Arc<ProjectingEventStore<Store>>>,
    pub(super) unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Games for GamesInARequest {
    /// Whether `player` has played any game in use in `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn has_played(
        &self,
        tournament: &TournamentId,
        player: &TournamentPlayerId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.has_played(tournament, player))
            .await
    }

    /// Whether changing the knockout `competition` of `tournament` to a draw of `draw`'s shape
    /// moves a player who has played in it, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn moves_a_player_who_has_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
        draw: &KnockoutDraw,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| {
                self.games
                    .moves_a_player_who_has_played(tournament, competition, draw)
            })
            .await
    }

    /// Which rounds of the knockout `competition` of `tournament` have a match won by playing it,
    /// and which have any game in use, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn knockout_rounds_played(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<KnockoutRoundsPlayed, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.knockout_rounds_played(tournament, competition))
            .await
    }

    /// Whether the player of a team `player` has played any game in use in any of the tests of
    /// `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn team_player_has_played(
        &self,
        tournament: &TournamentId,
        player: &TeamPlayerId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.team_player_has_played(tournament, player))
            .await
    }

    /// Every player who has played any game in use in `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<std::collections::HashSet<TournamentPlayerId>, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.players_who_have_played(tournament))
            .await
    }

    /// Every player of a team who has played any game in use in any of the tests of `tournament`,
    /// asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn team_players_who_have_played(
        &self,
        tournament: &TournamentId,
    ) -> Result<std::collections::HashSet<TeamPlayerId>, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.team_players_who_have_played(tournament))
            .await
    }

    /// Whether the competition `competition` of `tournament` has any game kept, not only one in
    /// use, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn has_any_in(
        &self,
        tournament: &TournamentId,
        competition: &CompetitionId,
    ) -> Result<bool, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.has_any_in(tournament, competition))
            .await
    }

    /// What has been played in the test `test` of `tournament`, asked in a request of its own.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn played_in(
        &self,
        tournament: &TournamentId,
        test: &CompetitionId,
    ) -> Result<TestPlayed, Failure> {
        self.unit_of_work
            .in_transaction(|| self.games.played_in(tournament, test))
            .await
    }
}
