//! The players the world rankings know, in a table for each sport
//! (`postgres/world_ranking_players.feature`): each kept by the number the rankings give them, and
//! brought up to date with the rankings' list.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListRefused, ListedPlayer, WorldRankingSport,
};
use croquetscores_application::ports::world_rankings::world_ranking_players::{
    KeptWorldRankingPlayer, KnownByName, RenamedWorldRankingPlayer, WorldRankingPlayerNames,
    WorldRankingPlayerOffered, WorldRankingPlayers, WorldRankingPlayersKept,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use sqlx::AssertSqlSafe;

use crate::database::unit_of_work::UnitOfWork;
use crate::world_rankings::ids::look_for_ids_again;

// Statements here are built with `AssertSqlSafe`, since a table's name cannot be a bound value. That is
// safe because every name in one comes from the functions below, chosen by the sport's enum, and
// none from anything a caller or a reader typed.
// Written out rather than made from the sport, so that nothing a caller says is ever part of a
// statement.
const fn table_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_players",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_players",
    }
}

// The column each table keeps the site's own identifier in.
const fn identifier_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_id",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_id",
    }
}

/// The players, on the connection of the request being served.
#[derive(Debug)]
pub struct PostgresWorldRankingPlayers {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresWorldRankingPlayers {
    /// The players kept over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }

    // The same for both sports, so that two keepings of one sport at once are one after the other.
    async fn keep_by_number(
        &self,
        sport: WorldRankingSport,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
        // Nobody given is no list the rankings would send, and would archive everybody kept (an
        // empty list is one nobody is different from), so nothing is done.
        if players.is_empty() {
            return Ok(Vec::new());
        }
        let table = table_of(sport);
        let identifier = identifier_of(sport);
        // Golf croquet's players are told apart by their country as well as their name, so a name
        // taken is a name taken in that country. Association croquet's are told apart by name
        // alone, and have a country all the same.
        let countries: Vec<Option<&str>> = players
            .iter()
            .map(|player| player.country.as_deref())
            .collect();
        let numbers: Vec<i32> = players
            .iter()
            .map(|player| player.world_ranking_id)
            .collect();
        let names: Vec<&str> = players.iter().map(|player| player.name.as_str()).collect();
        sqlx::query(AssertSqlSafe(format!(
            "lock table {table} in share row exclusive mode"
        )))
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        // A name is one player's, so a name on the list that another number holds is refused
        // before anything is written, whether that player is listed or archived: the table would
        // refuse it anyway, with nothing to say what was wrong, and a swap of names in one list is
        // refused with the rest rather than guessed at.
        let taken: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
            "select kept.name
               from unnest($1::integer[], $2::text[], $3::text[])
                    as given (world_ranking_id, name, country)
               join {table} kept
                 on kept.name = given.name
                and kept.world_ranking_id <> given.world_ranking_id
                {}
              order by kept.name",
            if sport == WorldRankingSport::GolfCroquet {
                "and kept.country = given.country"
            } else {
                ""
            }
        )))
        .bind(&numbers)
        .bind(&names)
        .bind(&countries)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        if !taken.is_empty() {
            return Err(Box::new(ListRefused::name_taken(
                format!(
                    "The world rankings' {} list gives {} to a player other than the one the site keeps it for, so none of it was kept.",
                    sport.name(),
                    taken.join(", ")
                ),
                taken,
            )));
        }
        // Read before it is kept, which is when the old names are still there to compare.
        let renamed = self.renamed_by(sport, &numbers, &names).await?;
        // The identifier is made here, one for each player given, and kept only for those that are
        // new: a player kept before keeps the one they have.
        let identifiers: Vec<String> = players
            .iter()
            .map(|_| format!("{}-world-ranking-id/{}", sport.code(), uuid::Uuid::new_v4()))
            .collect();
        sqlx::query(AssertSqlSafe(format!(
            "insert into {table}
               ({identifier}, world_ranking_id, name, country, changed_at)
             select given.{identifier}, given.world_ranking_id, given.name,
                    given.country, to_timestamp($5 / 1000.0)
               from unnest($1::text[], $2::integer[], $3::text[], $4::text[])
                    as given ({identifier}, world_ranking_id, name, country)
             on conflict (world_ranking_id) do update
                set name = excluded.name,
                    country = excluded.country,
                    changed_at = excluded.changed_at,
                    archived_at = null
              where {table}.name is distinct from excluded.name
                 or {table}.country is distinct from excluded.country
                 or {table}.archived_at is not null"
        )))
        .bind(&identifiers)
        .bind(&numbers)
        .bind(&names)
        .bind(&countries)
        .bind(at.to_millis())
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        sqlx::query(AssertSqlSafe(format!(
            "update {table}
                set archived_at = to_timestamp($2 / 1000.0), changed_at = to_timestamp($2 / 1000.0)
              where archived_at is null
                and world_ranking_id <> all($1::integer[])"
        )))
        .bind(&numbers)
        .bind(at.to_millis())
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        // A player of a tournament whose name the rankings did not know, or whose name two players
        // now share, has the id looked for again by what the rankings now say.
        look_for_ids_again(self.unit_of_work.connection()?.get(), Some(sport), None).await?;
        Ok(renamed)
    }

    // Who the list renames: a player kept before under another name, by the number the rankings
    // keep for them, who keeps their identifier under the new one. Each is said with the players
    // of tournaments kept with their id, which the tournaments' players are kept with under the
    // same name as the rankings' table keeps it: read now, since keeping the list looks for every
    // tournament player's id again by the name they are known by, and the old name then finds
    // nobody (`postgres/world_ranking_players.feature`).
    async fn renamed_by(
        &self,
        sport: WorldRankingSport,
        numbers: &[i32],
        names: &[&str],
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
        let (table, identifier) = (table_of(sport), identifier_of(sport));
        let renamed: Vec<(String, String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "select kept.{identifier}, given.name, kept.name
               from unnest($1::integer[], $2::text[]) as given (world_ranking_id, name)
               join {table} kept using (world_ranking_id)
              where kept.name is distinct from given.name
              order by kept.{identifier}"
        )))
        .bind(numbers)
        .bind(names)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        if renamed.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<&str> = renamed.iter().map(|(id, _, _)| id.as_str()).collect();
        // Read in one go for every player renamed, since a list renames few. The column is not
        // indexed: keeping a list reads every tournament player again anyway.
        let known: Vec<(String, String, String)> = sqlx::query_as(AssertSqlSafe(format!(
            "select p.{identifier}, p.tournament_id, p.player_id
               from tournament_players p
              where p.{identifier} = any($1)
             union all
             select p.{identifier}, m.tournament_id, p.player_id
               from tournament_team_players p
               join tournament_teams m on m.team_id = p.team_id
              where p.{identifier} = any($1)
             order by 1, 2, 3"
        )))
        .bind(&ids)
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(renamed
            .into_iter()
            .map(|(id, name, was)| RenamedWorldRankingPlayer {
                known_by_name: known
                    .iter()
                    .filter(|(kept_with, _, _)| *kept_with == id)
                    .map(|(_, tournament_id, player_id)| KnownByName {
                        tournament_id: tournament_id.clone(),
                        player_id: player_id.clone(),
                    })
                    .collect(),
                id,
                name,
                was,
            })
            .collect())
    }
}

// Both sports' players are kept by the number the rankings give them, and a player who drops off a
// list is still one the site has met, so is archived rather than let go.
#[async_trait]
impl WorldRankingPlayers for PostgresWorldRankingPlayers {
    /// Keeps `players` as association croquet's list now has them, at `at`: one not kept before is
    /// added, one whose name has changed is renamed, one archived and listed again is no longer
    /// archived, and one kept and no longer listed is archived, unless it already was.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
    async fn keep_association_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
        self.keep_by_number(WorldRankingSport::AssociationCroquet, players, at)
            .await
    }

    /// Keeps `players` as golf croquet's list now has them, at `at`, as association croquet's are
    /// kept.
    ///
    /// # Panics
    ///
    /// Never in practice: the tables of countries make countries, as `Countries::there_are` says.
    async fn keep_golf_croquet(
        &self,
        players: &[ListedPlayer],
        at: ReadOnlyDate,
    ) -> Result<Vec<RenamedWorldRankingPlayer>, Failure> {
        self.keep_by_number(WorldRankingSport::GolfCroquet, players, at)
            .await
    }
}

// What is typed, written so that a pattern reads it as itself: a backslash, a percent sign and an
// underscore would otherwise stand for something else. Not put into lower case here: Postgres does
// that to the pattern and the names alike, so that the two are lowered the same way whatever the
// database's collation.
pub(crate) fn literally(typed: &str) -> String {
    let mut written = String::with_capacity(typed.len());
    for character in typed.chars() {
        if matches!(character, '\\' | '%' | '_') {
            written.push('\\');
        }
        written.push(character);
    }
    written
}

// A word can begin anywhere in a name, which no index of the name as a whole can find.
#[async_trait]
impl WorldRankingPlayerNames for PostgresWorldRankingPlayers {
    /// `sport`'s players in whose names `typed` begins a word, whatever its case, in alphabetical
    /// order of their names and then of their countries, no more than `most` of them.
    async fn beginning(
        &self,
        sport: WorldRankingSport,
        typed: &str,
        most: usize,
    ) -> Result<Vec<WorldRankingPlayerOffered>, Failure> {
        let pattern = literally(typed);
        // Every player, rather than every distinct name: two golf croquet players of one name are
        // two players, and a manager has to be able to see that there are two. Ordered by the country after
        // the name, and by the site's own identifier after that, so that the same two are always
        // offered the same way round.
        let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(AssertSqlSafe(format!(
            "select {}, name, country from {}
              where lower(name) like lower($1) escape '\\'
                 or lower(name) like lower($2) escape '\\'
                 or lower(name) like lower($3) escape '\\'
              order by name, country nulls first, {}
              limit $4",
            identifier_of(sport),
            table_of(sport),
            identifier_of(sport)
        )))
        .bind(format!("{pattern}%"))
        .bind(format!("% {pattern}%"))
        .bind(format!("%-{pattern}%"))
        .bind(i64::try_from(most).unwrap_or(i64::MAX))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        Ok(rows
            .into_iter()
            .map(|(id, name, country)| WorldRankingPlayerOffered { id, name, country })
            .collect())
    }

    /// Whether `name` is one of `sport`'s players, spelled exactly so.
    async fn has(&self, sport: WorldRankingSport, name: &str) -> Result<bool, Failure> {
        let found = sqlx::query_scalar(AssertSqlSafe(format!(
            "select exists (select 1 from {} where name = $1)",
            table_of(sport)
        )))
        .bind(name)
        .fetch_one(self.unit_of_work.connection()?.get())
        .await?;
        Ok(found)
    }
}

// A row of a sport's players, its moments in milliseconds.
type KeptRow = (String, i64, String, Option<String>, i64, Option<i64>);

// A few thousand rows at most, so all of them are read and the page is cut from them, as a year's
// tournaments are. Ordered by name and then by number, which together are unique where a name alone
// is not (two golf croquet players of one name in different countries), so that two reads in a row
// put the players in the same order and a page never repeats or skips one. The moments are read as
// milliseconds, as a moment is held, and the microseconds Postgres keeps dropped rather than
// rounded, so that an app is told the moment it was told before.
#[async_trait]
impl WorldRankingPlayersKept for PostgresWorldRankingPlayers {
    /// Every player kept for `sport`, archived or not, in the order of their names and then of
    /// their numbers, and only those that changed after `changed_since` where one is given.
    async fn changed_after(
        &self,
        sport: WorldRankingSport,
        changed_since: Option<ReadOnlyDate>,
    ) -> Result<Vec<KeptWorldRankingPlayer>, Failure> {
        let rows: Vec<KeptRow> = sqlx::query_as(AssertSqlSafe(format!(
            "select {}, world_ranking_id::bigint, name, country,
                    floor(extract(epoch from changed_at) * 1000)::bigint,
                    floor(extract(epoch from archived_at) * 1000)::bigint
               from {}
              where $1::bigint is null or changed_at > to_timestamp($1 / 1000.0)
              order by name, world_ranking_id",
            identifier_of(sport),
            table_of(sport)
        )))
        .bind(changed_since.map(ReadOnlyDate::to_millis))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.into_iter()
            .map(
                |(id, world_ranking_id, name, country, changed_at, archived_at)| {
                    Ok(KeptWorldRankingPlayer {
                        id,
                        world_ranking_id,
                        name,
                        country,
                        changed_at: ReadOnlyDate::from_millis(changed_at)?,
                        archived_at: archived_at.map(ReadOnlyDate::from_millis).transpose()?,
                    })
                },
            )
            .collect()
    }
}
