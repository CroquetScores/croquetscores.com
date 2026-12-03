//! The part each account has in each tournament (`tournaments_by_account.feature`), kept in step
//! with every append, so that what a key may do in a tournament is asked of a row and not of the
//! tournament's events (#699).
//!
//! What a tournament is, archived or not, is held once for every read model of tournaments, by the
//! tournaments read model, and what is kept here is only who has a part in it: a tournament changed
//! is one row changed there, and an account made a manager has nothing to copy from anybody else's
//! row.
//!
//! The TypeScript site asks this read model for the admin's lists of an account's tournaments as
//! well. Each says whether a tournament counts towards the world rankings, which its competitions
//! say, and the tournaments read model holds no competitions in the Rust port yet, so the lists
//! come with the operation that lists them.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::tournaments_of_account::{
    PartInTournament, PartInTournamentOfAccount, TournamentsByAccount as Asked,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;

use crate::unit_of_work::UnitOfWork;

/// The read model, on the connection of the unit of work the request runs in, so that what a
/// command appends is projected in its transaction and rolled back with it.
pub struct TournamentsByAccount {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentsByAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsByAccount")
            .finish_non_exhaustive()
    }
}

fn millis_of(occurred_at: &str) -> Result<i64, Failure> {
    Ok(ReadOnlyDate::from_iso_string(occurred_at)
        .map_err(|failure| failure.code())?
        .to_millis())
}

// What an event of a tournament says of who has a part in it: the account given a part, with the
// moment it was given, or the account taken off a part. Nothing else a tournament records does.
enum Change<'event> {
    TakesPart(&'event str, PartInTournament, &'event str),
    TakesNoPart(&'event str, PartInTournament),
}

fn change_of(event: &Event) -> Option<Change<'_>> {
    match event {
        Event::TournamentCreated(created) => Some(Change::TakesPart(
            &created.created_by,
            PartInTournament::Manager,
            &created.occurred_at,
        )),
        // A scorer made a manager stops being a scorer, as the tournament has it, and nothing
        // records that apart: so this takes the place of whatever part the account had.
        Event::ManagerAdded(added) => Some(Change::TakesPart(
            &added.account,
            PartInTournament::Manager,
            &added.occurred_at,
        )),
        // Written over whatever part the account had, a manager's too, as the TypeScript site writes
        // it, though the tournament keeps an account that manages it as a manager whatever it is
        // made besides: the table is one, which either site may make again, so both write the same
        // rows. Neither site records making a manager a scorer, which each refuses, so only an event
        // kept before that refusal, or brought over, could say it; mending it is for both at once.
        Event::ScorerAdded(added) => Some(Change::TakesPart(
            &added.account,
            PartInTournament::Scorer,
            &added.occurred_at,
        )),
        Event::ManagerRemoved(removed) => Some(Change::TakesNoPart(
            &removed.account,
            PartInTournament::Manager,
        )),
        Event::ScorerRemoved(removed) => Some(Change::TakesNoPart(
            &removed.account,
            PartInTournament::Scorer,
        )),
        _ => None,
    }
}

impl TournamentsByAccount {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    /// Empties its table, so that every stream can be handed to it again.
    ///
    /// # Errors
    ///
    /// The database's failure.
    pub async fn clear(&self) -> Result<(), Failure> {
        sqlx::query("truncate tournaments_by_account")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        Ok(())
    }

    /// Makes the rows of `stream` again from `events`, its events in the order they were kept. Each
    /// tournament is one stream and nothing in one tournament's rows depends on another's, so the
    /// streams can come in any order.
    ///
    /// # Errors
    ///
    /// As projecting them does.
    pub async fn rebuild_from_stream(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        self.keep(stream, events).await
    }

    // Each written so that writing it twice leaves what writing it once did, which is what makes
    // projecting the same events again change nothing.
    async fn keep(&self, stream: &str, events: &[Event]) -> Result<(), Failure> {
        for change in events.iter().filter_map(change_of) {
            match change {
                Change::TakesPart(account, part, occurred_at) => {
                    // Only a change of part is a change of the row. Its moment is no later than
                    // now, as a read model's moments never are, since an event can say anything.
                    sqlx::query(
                        "insert into tournaments_by_account
                           (tournament_id, account_id, part, changed_at)
                         values ($1, $2, $3, least(to_timestamp($4 / 1000.0), now()))
                         on conflict (tournament_id, account_id) do update
                           set part = excluded.part,
                               changed_at = case
                                 when tournaments_by_account.part <> excluded.part
                                   then excluded.changed_at
                                 else coalesce(tournaments_by_account.changed_at,
                                               excluded.changed_at)
                               end",
                    )
                    .bind(stream)
                    .bind(account)
                    .bind(part.code())
                    .bind(millis_of(occurred_at)?)
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
                // Only where the account has that part: taking somebody off the scorers leaves them
                // as they are if they have since been made a manager.
                Change::TakesNoPart(account, part) => {
                    sqlx::query(
                        "delete from tournaments_by_account
                          where tournament_id = $1 and account_id = $2 and part = $3",
                    )
                    .bind(stream)
                    .bind(account)
                    .bind(part.code())
                    .execute(self.unit_of_work.connection()?.get())
                    .await?;
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Projection<Event> for TournamentsByAccount {
    async fn project(
        &self,
        stream: &str,
        _first_event: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.keep(stream, events).await
    }
}

#[async_trait]
impl Asked for TournamentsByAccount {
    // From the tournament held once, joined to the account's own row where it has one, so that an
    // account with none is found as neither and a tournament there is not as none.
    async fn part_in(
        &self,
        tournament: &str,
        account: &AccountId,
    ) -> Result<Option<PartInTournamentOfAccount>, Failure> {
        let row: Option<(bool, Option<String>)> = sqlx::query_as(
            "select t.archived, a.part
               from tournaments t
               left join tournaments_by_account a
                 on a.tournament_id = t.tournament_id and a.account_id = $2
              where t.tournament_id = $1",
        )
        .bind(tournament)
        .bind(account.value())
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?;
        row.map(|(archived, part)| {
            let part = match part.as_deref() {
                None => PartInTournament::Neither,
                Some("manager") => PartInTournament::Manager,
                Some("scorer") => PartInTournament::Scorer,
                Some(other) => {
                    return Err(Failure::from(format!(
                        "The part {other} is not one an account has in a tournament."
                    )));
                }
            };
            Ok(PartInTournamentOfAccount { part, archived })
        })
        .transpose()
    }
}
