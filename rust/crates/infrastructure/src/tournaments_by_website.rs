//! The tournaments of each website, asked across the sites (`tournaments_by_website.feature`).
//!
//! It keeps nothing of its own: the tournaments are held once for every list of them
//! (`tournaments`), and are put together when asked. The administrator's list of tournaments in
//! unlisted countries, the years of a website, the tournaments starting in some days, those at
//! some addresses, those about to start and those played lately, those starting in a year with when
//! each last changed, and a mark of each that says whether it has changed, are asked here so far;
//! the rest come with their own.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::failure::as_refusal;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    TournamentChanged, TournamentFingerprint, TournamentOfWebsite, TournamentsByWebsite as Asked,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_filter::TournamentFilter;
use croquetscores_domain::tournaments::value_objects::website::Website;

use sqlx::AssertSqlSafe;

use crate::unit_of_work::UnitOfWork;

/// The read model.
pub struct TournamentsByWebsite {
    unit_of_work: Arc<UnitOfWork>,
}

impl std::fmt::Debug for TournamentsByWebsite {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TournamentsByWebsite")
            .finish_non_exhaustive()
    }
}

impl TournamentsByWebsite {
    /// The read model over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    bool,
    bool,
);

// A row of a list, and when the tournament last changed, in milliseconds.
type ChangedRow = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    bool,
    bool,
    i64,
);

// The columns of a row of a list, the days as text, since a day is what is kept. The statements
// that name them are built with `AssertSqlSafe`, since they are put together from these columns and
// from the filter's conditions, which name only columns written here and bind every value.
const COLUMNS: &str = "t.tournament_id, t.name,
       to_char(t.starts, 'YYYY-MM-DD'), to_char(t.finishes, 'YYYY-MM-DD'),
       t.country, t.region, t.sport, t.address, t.national, t.international";

// What the filter narrows by, as conditions on the tournaments' table from the parameter numbered
// `first` on, and the values to bind to them in order. Each is left out where nothing was chosen,
// rather than written to match anything, so that the index on the website and the start is still
// of use.
fn narrowed_by(filter: &TournamentFilter, first: usize) -> (String, Vec<String>) {
    let chosen = [
        (
            "country",
            filter.country().map(|country| country.code().to_owned()),
        ),
        (
            "region",
            filter.region().map(|region| region.code().to_owned()),
        ),
        ("sport", filter.sport().map(|sport| sport.code().to_owned())),
    ];
    let mut conditions = String::new();
    let mut values = Vec::new();
    for (column, value) in chosen {
        let Some(value) = value else { continue };
        conditions.push_str(&format!(" and t.{column} = ${}", first + values.len()));
        values.push(value);
    }
    (conditions, values)
}

fn listed(rows: Vec<Row>) -> Vec<TournamentOfWebsite> {
    rows.into_iter()
        .map(
            |(
                id,
                name,
                starts,
                finishes,
                country,
                region,
                sport,
                address,
                national,
                international,
            )| {
                TournamentOfWebsite {
                    id,
                    name,
                    starts,
                    finishes,
                    country,
                    region,
                    sport,
                    address,
                    national,
                    international,
                }
            },
        )
        .collect()
}

#[async_trait]
impl Asked for TournamentsByWebsite {
    /// Every tournament of every website, each with its sport, the soonest first and those starting
    /// on the same day by name.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn with_sports(&self) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(format!(
            "select {COLUMNS}
               from tournaments t
              where not t.archived
              order by t.starts, t.name"
        )))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(listed(rows))
    }

    // The moment is bound as milliseconds and made a moment as the games' read model makes the
    // ones it keeps, so that a game changed at `since` to the millisecond is with them.
    /// Those on `website` the filter lets through with a game in use, in a competition in use, last
    /// changed at `since` or after: the one played most lately first, and those last played at the
    /// same moment by name.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn played_since(
        &self,
        website: Website,
        since: ReadOnlyDate,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let (narrowed, values) = narrowed_by(filter, 3);
        let sql = format!(
            "select {COLUMNS}
               from tournaments t
               join competitions c
                 on c.tournament_id = t.tournament_id and not c.archived
               join competition_games g
                 on g.competition_id = c.competition_id and not g.archived
              where t.website = $1 and not t.archived
                {narrowed}
              group by t.tournament_id
             having max(g.changed_at) >= to_timestamp($2 / 1000.0)
              order by max(g.changed_at) desc, t.name"
        );
        let mut query = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(since.to_millis());
        for value in values {
            query = query.bind(value);
        }
        let rows: Vec<Row> = query
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        Ok(listed(rows))
    }

    /// Those on `website` the filter lets through starting from the day `first` to the day `last`,
    /// both written as the year, the month and the day, and both ends with them: the soonest first,
    /// and those starting on the same day by name.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn starting_between(
        &self,
        website: Website,
        first: &str,
        last: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let (narrowed, values) = narrowed_by(filter, 4);
        let sql = format!(
            "select {COLUMNS}
               from tournaments t
              where t.website = $1 and not t.archived
                and t.starts between $2::date and $3::date
                {narrowed}
              order by t.starts, t.name"
        );
        let mut query = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(first)
            .bind(last);
        for value in values {
            query = query.bind(value);
        }
        let rows: Vec<Row> = query
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        Ok(listed(rows))
    }

    // When each last changed is kept in the tournaments' table, the greater of its own events and
    // its competitions', so it is read from there and never from the events. Read as milliseconds,
    // as a moment is held, and the microseconds Postgres keeps dropped rather than rounded, as the
    // TypeScript site's driver drops them, so that both say the same moment to an app.
    /// As `starting_between`, each with when anything was last kept of it or of any of its
    /// competitions, and those starting on the same day with the same name by their ids, so that a
    /// list cut into pages cuts it in the same place each time.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn starting_between_with_change(
        &self,
        website: Website,
        first: &str,
        last: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentChanged>, Failure> {
        let (narrowed, values) = narrowed_by(filter, 4);
        let sql = format!(
            "select {COLUMNS}, floor(extract(epoch from t.changed_at) * 1000)::bigint
               from tournaments t
              where t.website = $1 and not t.archived
                and t.starts between $2::date and $3::date
                {narrowed}
              order by t.starts, t.name, t.tournament_id"
        );
        let mut query = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(first)
            .bind(last);
        for value in values {
            query = query.bind(value);
        }
        let rows: Vec<ChangedRow> = query
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        rows.into_iter()
            .map(
                |(
                    id,
                    name,
                    starts,
                    finishes,
                    country,
                    region,
                    sport,
                    address,
                    national,
                    international,
                    changed_at,
                )| {
                    Ok(TournamentChanged {
                        tournament: TournamentOfWebsite {
                            id,
                            name,
                            starts,
                            finishes,
                            country,
                            region,
                            sport,
                            address,
                            national,
                            international,
                        },
                        changed_at: ReadOnlyDate::from_millis(changed_at).map_err(as_refusal)?,
                    })
                },
            )
            .collect()
    }

    // Both ends count, since a tournament is played on its start day and on its finish day.
    /// Those on `website` the filter lets through that are played on some day from `first` to
    /// `last` and started no earlier than `started_from`, every day written as the year, the month
    /// and the day, and every end with them: the soonest started first, and those starting on the
    /// same day by name.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn underway_or_starting_between(
        &self,
        website: Website,
        first: &str,
        last: &str,
        started_from: &str,
        filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        let (narrowed, values) = narrowed_by(filter, 5);
        let sql = format!(
            "select {COLUMNS}
               from tournaments t
              where t.website = $1 and not t.archived
                and t.starts <= $3::date and t.finishes >= $2::date and t.starts >= $4::date
                {narrowed}
              order by t.starts, t.name"
        );
        let mut query = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(first)
            .bind(last)
            .bind(started_from);
        for value in values {
            query = query.bind(value);
        }
        let rows: Vec<Row> = query
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        Ok(listed(rows))
    }

    // Asked for in the order the addresses are given, which `unnest ... with ordinality` keeps,
    // since the order a device remembers them in is the order they are shown in.
    /// Those on `website`, none archived, found at `addresses` now, each written as
    /// `2026/ac/spring-open`, in the order the addresses are given.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn at_addresses(
        &self,
        website: Website,
        addresses: &[String],
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        if addresses.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!(
            "select {COLUMNS}
               from unnest($2::text[]) with ordinality as asked(address, place)
               join tournaments t on t.address = asked.address
              where t.website = $1 and not t.archived
              order by asked.place"
        );
        let rows: Vec<Row> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(website.host())
            .bind(addresses)
            .fetch_all(self.unit_of_work.connection()?.get())
            .await?;
        Ok(listed(rows))
    }

    // Read from the tournaments and not from `tournaments_by_address`, which keeps every address a
    // tournament has ever had: the tournaments hold only the one it has now, so each is read once.
    /// Where each tournament of `website`, none archived, is found now, each written as
    /// `2026/ac/spring-open`, in the order of the addresses.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn addresses_of(&self, website: Website) -> Result<Vec<String>, Failure> {
        Ok(sqlx::query_scalar(
            "select address from tournaments
              where website = $1 and not archived
              order by address",
        )
        .bind(website.host())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }

    /// What the tournaments of `website`, none archived, are called now, each name once, in the
    /// order of the names.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn names_of(&self, website: Website) -> Result<Vec<String>, Failure> {
        Ok(sqlx::query_scalar(
            "select distinct name from tournaments
              where website = $1 and not archived
              order by name",
        )
        .bind(website.host())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }

    /// The years `website` has a tournament starting in, of `sport` where one is given, the newest
    /// first, each once.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn years_of(&self, website: Website, sport: Option<Sport>) -> Result<Vec<i32>, Failure> {
        Ok(sqlx::query_scalar(
            "select distinct extract(year from starts)::int as year
               from tournaments
              where website = $1 and not archived
                and ($2::text is null or sport = $2)
              order by year desc",
        )
        .bind(website.host())
        .bind(sport.map(Sport::code))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?)
    }

    // The newest version kept of the tournament and of each of its competitions, all made into one,
    // so that anything kept of any of them changes the mark; read from the events themselves and
    // not from a moment, so that something kept late, or at the same moment as another, still
    // changes it.
    /// A mark for each tournament of `website`, none archived, that changes whenever anything is
    /// kept of the tournament or of any of its competitions, and not otherwise.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn fingerprints_of(
        &self,
        website: Website,
    ) -> Result<Vec<TournamentFingerprint>, Failure> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "with streams as (
               select t.tournament_id, t.tournament_id as stream_id
                 from tournaments t
                where t.website = $1 and not t.archived
               union all
               select c.tournament_id, c.competition_id
                 from competitions c
                 join tournaments t on t.tournament_id = c.tournament_id
                where t.website = $1 and not t.archived
             )
             select s.tournament_id,
                    md5(string_agg(s.stream_id || ':' || coalesce(v.version, 0),
                                   ',' order by s.stream_id)) as fingerprint
               from streams s
               left join lateral (
                 select max(e.version) as version from events e
                  where e.stream_id = s.stream_id
               ) v on true
              group by s.tournament_id
              order by s.tournament_id",
        )
        .bind(website.host())
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(rows
            .into_iter()
            .map(|(id, fingerprint)| TournamentFingerprint { id, fingerprint })
            .collect())
    }
}
