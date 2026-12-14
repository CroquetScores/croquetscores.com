//! A tournament as its page in the admin shows it to those who run it, and the reader's part in it
//! (`tournament_page.feature`).

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_domain::accounts::account::AccountState;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::{TournamentError, TournamentState};

use crate::aggregate_repository::AggregateRepository;
use crate::event_store::EventStore;
use crate::failure::{Failure, as_refusal};
use crate::operations::tournaments::tournament_operations::{
    TournamentAddresses, reader_as, tournament_at_address, unless_archived,
};
use crate::query::Query;
use crate::query_handler::QueryHandler;

/// The tournament found at `address`, now or before, as its page in the admin shows it to the
/// account the reader is signed in to. It names that account and never one the reader chose.
///
/// Only its managers and scorers, and world ranking officers of its sport, have anything to do
/// there, so anybody else is refused with `Tournament.NotAManager`; an archived tournament can only
/// be restored, and is refused with `Tournament.Archived`, to a scorer as to a manager; and an
/// address no tournament has been found at is refused as changing one that is not there is, with
/// `UpdateTournament.NoSuchTournament`. Whether the reader has a part in it is asked first, so that
/// somebody with none is not told whether it is archived.
#[derive(Debug)]
pub struct TournamentPage {
    /// The account the reader is signed in to, from the session, as its id is written.
    pub account: String,
    /// Where the tournament is found, now or before: `2026/ac/spring-open`.
    pub address: String,
}

/// The reader's part in a tournament, which is what its page offers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartInTournament {
    /// One of its managers, or an administrator, who is offered all its tabs.
    Manager,
    /// One of its scorers, who is offered its competitions alone.
    Scorer,
    /// A world ranking officer of its sport with no other part in it, who is offered its players
    /// alone, whose world ranking names it may change.
    RankingOfficer,
}

/// A tournament as its page shows it to the reader, and the reader's part in it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a field to each thing the page offers or leaves out"
)]
pub struct TournamentAsPaged {
    /// Its id, as it is written.
    pub id: String,
    /// Where it is found now, as "2026/ac/spring-open".
    pub address: String,
    /// What it is called.
    pub name: String,
    /// The reader's part in it.
    pub part: PartInTournament,
    /// Whether the reader may change its players' world ranking names, as a manager and a world
    /// ranking officer of its sport may.
    pub may_change_world_ranking_names: bool,
    /// Whether the reader may write to its managers, as an administrator and a world ranking
    /// officer of its sport may, and so is offered the Managers tab to do it from, whatever part it
    /// has in the tournament.
    pub may_write_to_managers: bool,
    /// Whether it is played by teams, which have tests where a Standard tournament's players have
    /// competitions, and so other tabs.
    pub played_by_teams: bool,
    /// Its sport, by its code, where its players are asked the name the world rankings know them
    /// by, which only a sport with world rankings has, so that what is typed can be found among
    /// that sport's world ranking players. Nothing where they are not asked.
    pub world_ranking_sport: Option<String>,
    /// The most hoops a game of its sport is played to unless a competition says otherwise, which a
    /// competition's dialog begins on.
    pub usual_maximum_hoops: u32,
    /// Its sport, by its code, as "ac".
    pub sport: String,
    /// Whether it counts towards the world rankings, and so has the rankings file its Rankings tab
    /// leads to.
    pub counts_towards_world_rankings: bool,
    /// Whether the reader may delete it, telling its managers, as only an administrator may.
    pub may_delete: bool,
}

impl Query for TournamentPage {
    type Answer = TournamentAsPaged;
}

/// What asking for a tournament's page is done by.
pub struct TournamentPageHandler<E: EventStore<Event = Event>> {
    tournaments: Arc<AggregateRepository<TournamentState, E>>,
    addresses: Arc<dyn TournamentAddresses>,
    accounts: Arc<AggregateRepository<AccountState, E>>,
}

impl<E: EventStore<Event = Event>> std::fmt::Debug for TournamentPageHandler<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentPageHandler")
            .finish_non_exhaustive()
    }
}

impl<E: EventStore<Event = Event>> TournamentPageHandler<E> {
    /// Showing the pages of the tournaments kept in `tournaments`, found by `addresses`, to the
    /// accounts kept in `accounts`.
    #[must_use]
    pub fn new(
        tournaments: Arc<AggregateRepository<TournamentState, E>>,
        addresses: Arc<dyn TournamentAddresses>,
        accounts: Arc<AggregateRepository<AccountState, E>>,
    ) -> Self {
        Self {
            tournaments,
            addresses,
            accounts,
        }
    }
}

#[async_trait]
impl<E: EventStore<Event = Event>> QueryHandler for TournamentPageHandler<E> {
    type Query = TournamentPage;

    /// Answers the query.
    ///
    /// # Panics
    ///
    /// Never in practice: only where `Tournament::address`, `Tournament::format`,
    /// `Tournament::name`, `Tournament::sport`, `Tournament::may_change_world_ranking_names` or
    /// `Tournament::may_write_to_managers` does, and each says why it does not.
    async fn handle(&self, query: &TournamentPage) -> Result<TournamentAsPaged, Failure> {
        let tournament =
            tournament_at_address(&self.tournaments, &*self.addresses, &query.address).await?;
        let reader = reader_as(&self.accounts, &query.account).await?;
        let may_change_world_ranking_names = tournament.may_change_world_ranking_names(&reader);
        // A manager's part is the widest, so it is asked first: a scorer or a world ranking
        // officer who also manages the tournament is offered everything a manager is.
        let part = if tournament.may_manage(&reader) {
            PartInTournament::Manager
        } else if tournament.scores(reader.account()) {
            PartInTournament::Scorer
        } else if may_change_world_ranking_names {
            PartInTournament::RankingOfficer
        } else {
            return Err(as_refusal(TournamentError::NotAManager).into());
        };
        unless_archived(&tournament)?;
        let sport = tournament.sport();
        Ok(TournamentAsPaged {
            id: tournament.id().value().to_owned(),
            address: tournament.address().to_string(),
            name: tournament.name().to_string(),
            part,
            may_change_world_ranking_names,
            may_write_to_managers: tournament.may_write_to_managers(&reader),
            played_by_teams: tournament.format().is_team_format(),
            world_ranking_sport: sport.has_world_rankings().then(|| sport.code().to_owned()),
            usual_maximum_hoops: sport.usual_maximum_hoops(),
            sport: sport.code().to_owned(),
            counts_towards_world_rankings: sport.counts_towards_world_rankings(),
            may_delete: matches!(reader, Asker::Administrator(_)),
        })
    }
}
