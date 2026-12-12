//! The part each account has in each tournament (`tournaments_by_account.feature`), kept in step
//! with every append, so that the admin can list a reader's tournaments and the years they are in
//! without replaying every tournament there is, and what a key may do in a tournament is asked of
//! a row and not of the tournament's events (#699).
//!
//! What a tournament is, archived or not, and its competitions, are held once for every read model
//! of tournaments, by the tournaments read model, and what is kept here is only who has a part in
//! it: a tournament changed is one row changed there, and an account made a manager has nothing to
//! copy from anybody else's row.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournaments_of_account::{
    PartInList, PartInTournament, PartInTournamentOfAccount, TournamentOfAccount,
    TournamentsByAccount as Asked,
};
use croquetscores_application::projection::Projection;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::events::Event;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::website::Website;
use sqlx::AssertSqlSafe;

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
        .map_err(as_refusal)?
        .to_millis())
}

// A tournament as a list selects it, by the names `COLUMNS` gives its columns.
#[derive(sqlx::FromRow)]
struct Row {
    tournament_id: String,
    name: String,
    starts: String,
    finishes: String,
    address: String,
    archived: bool,
    country: String,
    region: Option<String>,
    world_rankings: bool,
    national: bool,
    international: bool,
    part: Option<String>,
}

// What each list selects of a tournament, from the tournaments read model as `d`, with the
// account's part as `part`: the days as text, since a day is what is kept, and whether a
// competition of it in use counts, asked of its competitions as it is listed, since each
// competition says for itself. The statements that name them are built with `AssertSqlSafe`, from
// these columns and conditions written here, and bind every value.
const COLUMNS: &str = "d.tournament_id, d.name,
       to_char(d.starts, 'YYYY-MM-DD') as starts,
       to_char(d.finishes, 'YYYY-MM-DD') as finishes,
       d.address, d.archived, d.country, d.region,
       exists (select 1 from competitions c
                where c.tournament_id = d.tournament_id
                  and c.world_rankings and not c.archived) as world_rankings,
       d.national, d.international";

// Archived ones after the rest, the newest first, and those starting on the same day by name.
const ORDER: &str = "order by d.archived, d.starts desc, d.name";

// Each as the part its row says, or as `otherwise` where it says none: every tournament is one an
// administrator's list holds as managed, and one an account has no part in is one whose rankings a
// world ranking officer looks after.
fn listed(rows: Vec<Row>, otherwise: PartInList) -> Result<Vec<TournamentOfAccount>, Failure> {
    rows.into_iter()
        .map(|row| {
            let part = match row.part.as_deref() {
                None => otherwise,
                Some("manager") => PartInList::Manager,
                Some("scorer") => PartInList::Scorer,
                Some(other) => {
                    return Err(Failure::from(format!(
                        "The part {other} is not one an account has in a tournament."
                    )));
                }
            };
            Ok(TournamentOfAccount {
                id: row.tournament_id,
                name: row.name,
                starts: row.starts,
                finishes: row.finishes,
                address: row.address,
                archived: row.archived,
                country: row.country,
                region: row.region,
                world_rankings: row.world_rankings,
                national: row.national,
                international: row.international,
                part,
            })
        })
        .collect()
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
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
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
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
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
    /// Writes what `events` mean for the read model, the first of them being event `first_event` of
    /// `stream`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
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
    /// The part `account` has in the tournament `tournament`, as its id is written, and whether it
    /// is archived; nothing where there is no such tournament, which is what an id that is no
    /// tournament's is too.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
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

    /// Those `account` manages or scores on `website` starting in `year`: the newest first, those
    /// starting on the same day by name, and archived ones after all the rest.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn tournaments_of(
        &self,
        account: &AccountId,
        website: Website,
        year: i32,
    ) -> Result<Vec<TournamentOfAccount>, Failure> {
        let sql = format!(
            "select {COLUMNS}, a.part
               from tournaments_by_account a
               join tournaments d using (tournament_id)
              where a.account_id = $1 and d.website = $2
                and extract(year from d.starts) = $3
              {ORDER}"
        );
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(account.value())
            .bind(website.host())
            .bind(year)
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        // Every row here is one of the account's own, with a part, so nothing stands in for none.
        listed(rows, PartInList::Manager)
    }

    /// The years `account` has a tournament starting in on `website`, the newest first, each once.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn years_of(&self, account: &AccountId, website: Website) -> Result<Vec<i32>, Failure> {
        Ok(sqlx::query_scalar(
            "select distinct extract(year from d.starts)::int as year
               from tournaments_by_account a
               join tournaments d using (tournament_id)
              where a.account_id = $1 and d.website = $2
              order by year desc",
        )
        .bind(account.value())
        .bind(website.host())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }

    // From the tournaments alone, which hold each tournament once whoever has a part in it, so
    // that a tournament with several is listed once.
    /// Every tournament on `website` starting in `year`, each once and each as one managed, in the
    /// order `tournaments_of` keeps: for an administrator, who may do to every tournament what its
    /// managers may.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn every_tournament(
        &self,
        website: Website,
        year: i32,
    ) -> Result<Vec<TournamentOfAccount>, Failure> {
        let sql = format!(
            "select {COLUMNS}, null::text as part
               from tournaments d
              where d.website = $1 and extract(year from d.starts) = $2
              {ORDER}"
        );
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(year)
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        listed(rows, PartInList::Manager)
    }

    /// The years any tournament on `website` starts in, the newest first, each once.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn every_year(&self, website: Website) -> Result<Vec<i32>, Failure> {
        Ok(sqlx::query_scalar(
            "select distinct extract(year from starts)::int as year
               from tournaments
              where website = $1
              order by year desc",
        )
        .bind(website.host())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }

    // From the tournaments, as every tournament is, joined to the account's own row where it has
    // one. The sport is the second part of the address, as the TypeScript site asks it, since the
    // two sites answer the same lists from the same tables.
    /// For a world ranking officer: those on `website` starting in `year` that `account` manages or
    /// scores, as `tournaments_of` answers them, and every one of a sport whose code is among
    /// `sports`, as a world ranking officer holds them, besides, as one whose rankings it looks
    /// after, in the order `tournaments_of` keeps.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn tournaments_of_ranking_officer(
        &self,
        account: &AccountId,
        website: Website,
        year: i32,
        sports: &[String],
    ) -> Result<Vec<TournamentOfAccount>, Failure> {
        let sql = format!(
            "select {COLUMNS}, a.part
               from tournaments d
               left join tournaments_by_account a
                 on a.tournament_id = d.tournament_id and a.account_id = $1
              where d.website = $2 and extract(year from d.starts) = $3
                and (a.part is not null or split_part(d.address, '/', 2) = any($4))
              {ORDER}"
        );
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(account.value())
            .bind(website.host())
            .bind(year)
            .bind(sports)
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        listed(rows, PartInList::RankingOfficer)
    }

    /// The years of the tournaments `tournaments_of_ranking_officer` answers, the newest first,
    /// each once.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn years_of_ranking_officer(
        &self,
        account: &AccountId,
        website: Website,
        sports: &[String],
    ) -> Result<Vec<i32>, Failure> {
        Ok(sqlx::query_scalar(
            "select distinct extract(year from d.starts)::int as year
               from tournaments d
               left join tournaments_by_account a
                 on a.tournament_id = d.tournament_id and a.account_id = $1
              where d.website = $2
                and (a.part is not null or split_part(d.address, '/', 2) = any($3))
              order by year desc",
        )
        .bind(account.value())
        .bind(website.host())
        .bind(sports)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }
}
