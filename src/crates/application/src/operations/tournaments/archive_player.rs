//! Archiving one of a tournament's players (`archive_player.feature`).

use std::str::FromStr;
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::aggregate_root::AggregateRoot;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionState};
use croquetscores_domain::tournaments::tournament::TournamentState;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::aggregate_repository::AggregateRepository;
use crate::command::{Command, Stamp};
use crate::command_handler::CommandHandler;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::games::Games;
use crate::operations::competitions::competition_operations::told_of;
use crate::operations::tournaments::tournament_operations::{asked_by, tournament_for};

/// Archiving one of a tournament's players. It names the account the reader is signed in to, and
/// the tournament and the player by their ids.
#[derive(Debug)]
pub struct ArchivePlayer {
    stamp: Stamp,
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// The tournament, as its id is written.
    pub tournament: String,
    /// The tournament's player, as their id is written.
    pub player: String,
}

impl ArchivePlayer {
    /// An archiving of a tournament's player, asked for at `requested_at`.
    #[must_use]
    pub fn new(
        account: impl Into<String>,
        tournament: impl Into<String>,
        player: impl Into<String>,
        requested_at: ReadOnlyDate,
    ) -> Self {
        Self {
            stamp: Stamp::new(requested_at, None),
            account: account.into(),
            tournament: tournament.into(),
            player: player.into(),
        }
    }
}

impl Command for ArchivePlayer {
    type Answer = ();

    fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// What archiving a tournament's player is done by.
pub struct ArchivePlayerHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
    competitions: Arc<AggregateRepository<CompetitionState, E>>,
    games: Arc<dyn Games>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for ArchivePlayerHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArchivePlayerHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> ArchivePlayerHandler<E> {
    /// Archiving the players of the tournaments kept in `tournaments`, as the accounts kept in
    /// `accounts` ask, removing them from the competitions kept in `competitions`, with whether a
    /// player has played asked of `games`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
        competitions: Arc<AggregateRepository<CompetitionState, E>>,
        games: Arc<dyn Games>,
    ) -> Self {
        Self {
            tournaments,
            accounts,
            competitions,
            games,
        }
    }
}

/// Whether the player has played is the games' to say, since the tournament does not keep its
/// competitions' games. An archived player is in no competition, so they are removed from every one
/// they are in, archived competitions among them. It is one command, so the archiving and every
/// removal are kept in the one transaction, or none of them is.
///
/// Nothing ties a competition the player was not in to what is saved: a player entered in one
/// while this request is underway is appended to the competition, which this request does not
/// save, so neither request is refused and the player is archived while entered. The TypeScript's
/// handler is the same. Closing it would take the request's transaction serializable, or a lock
/// both requests take, which is a change to every command and not to this one. Nor are a
/// knockout's losers carried on after a player is taken out of it, as the TypeScript does not
/// carry them on either: a knockout with a game in use refuses the removal, so what a losers
/// knockout holds can change only where a player drawn against a bye is taken out, and it is
/// brought into step at the next change to its source.
#[async_trait]
impl<E: EventStore<Event = Event>> CommandHandler for ArchivePlayerHandler<E> {
    type Command = ArchivePlayer;

    /// Carries out the command.
    ///
    /// # Panics
    ///
    /// Where `EventStore::append_events` does, as it says an implementation may. Otherwise never in
    /// practice: only where `Competition::remove_archived_player` or `Tournament::archive_player`
    /// does, and each says why it does not.
    async fn handle(&self, command: &ArchivePlayer) -> Result<(), Failure> {
        let by = asked_by(&self.accounts, &command.account).await?;
        let mut tournament = tournament_for(
            &self.tournaments,
            &command.tournament,
            "ArchivePlayer.NoSuchTournament",
        )
        .await?;
        let player = TournamentPlayerId::from_str(&command.player).map_err(|failure| {
            Refused::new(
                failure.code(),
                "The player asked about is not a tournament player's id.",
            )
        })?;
        let has_played = self.games.has_played(tournament.id(), &player).await?;
        let at = command.stamp().requested_at();
        tournament
            .archive_player(&player, has_played, &by, at)
            .map_err(as_refusal)?;
        // Only once the tournament has archived them, so that a player it refuses is left in
        // every competition; and each competition is saved only once every one has removed them,
        // so that one refusing leaves the player in all of them.
        let mut removed_from = Vec::new();
        for found in tournament.competitions() {
            let id = found.reference.id();
            // A competition's stream begins with the first thing done to it, so one with none
            // has nobody in it to remove.
            let Some(kept) = self.competitions.load(id).await? else {
                continue;
            };
            let mut competition = Competition::from(kept);
            competition
                .remove_archived_player(&player, &told_of(&tournament, id)?, by.account(), at)
                .map_err(as_refusal)?;
            removed_from.push(AggregateRoot::from(competition));
        }
        self.tournaments.save(&mut tournament).await?;
        for competition in &mut removed_from {
            self.competitions.save(competition).await?;
        }
        Ok(())
    }
}
