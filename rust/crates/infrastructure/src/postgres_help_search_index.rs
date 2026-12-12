//! The help as it is searched, kept in Postgres (postgres_help_search_index.feature).
//!
//! It is the table the TypeScript site keeps it in, made the same way, so that either site finds
//! the help the other made and does not make it again.

use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::help_search_index::{
    HelpPageToSearch, HelpSearchIndex, HelpSearchResult, MOST_HELP_SEARCH_RESULTS,
};
use sqlx::Row;

use crate::unit_of_work::UnitOfWork;

// Held while the index is replaced, so that two replacings take turns. A number as unlikely to be
// anybody else's as the migrations' lock is, since advisory locks share one namespace; the
// TypeScript site's, so that a replacing by either site waits for the other's.
const REPLACING_LOCK: i64 = 8_246_114;

/// The index, on the connection of the request being served.
#[derive(Debug)]
pub struct PostgresHelpSearchIndex {
    unit_of_work: Arc<UnitOfWork>,
}

impl PostgresHelpSearchIndex {
    /// The index kept over `unit_of_work`.
    #[must_use]
    pub fn new(unit_of_work: Arc<UnitOfWork>) -> Self {
        Self { unit_of_work }
    }
}

#[async_trait]
impl HelpSearchIndex for PostgresHelpSearchIndex {
    /// What the pages kept were made from, if any have been kept and are all still kept: an index
    /// that has lost some has no fingerprint, so that it is made again.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn fingerprint(&self) -> Result<Option<String>, Failure> {
        // Only where the pages are as many as they were made, so that an index that has lost some
        // is not taken for the help it was made from.
        Ok(sqlx::query_scalar(
            "select fingerprint from help_search_state
              where page_count = (select count(*) from help_search_pages)",
        )
        .fetch_optional(self.unit_of_work.connection()?.get())
        .await?)
    }

    // The caller's transaction is what makes this whole: a reader searching meanwhile finds all of
    // the old pages until it commits, and all of the new ones after.
    /// Keeps `pages` and nothing else, as made from `fingerprint`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn replace(&self, pages: &[HelpPageToSearch], fingerprint: &str) -> Result<(), Failure> {
        let column = |of: fn(&HelpPageToSearch) -> &str| pages.iter().map(of).collect::<Vec<_>>();
        let headings: Vec<String> = pages.iter().map(|page| page.headings.join("\n")).collect();
        sqlx::query("select pg_advisory_xact_lock($1)")
            .bind(REPLACING_LOCK)
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        sqlx::query("delete from help_search_pages")
            .execute(self.unit_of_work.connection()?.get())
            .await?;
        sqlx::query(
            "insert into help_search_pages (language_tag, name, title, headings, body, rules)
             select tag, name, title, headings, body, rules::regconfig
               from unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[])
                 as given (tag, name, title, headings, body, rules)",
        )
        .bind(column(|page| &page.tag))
        .bind(column(|page| &page.name))
        .bind(column(|page| &page.title))
        // One line to a heading, which is as good as any separator to a search that reads words.
        .bind(&headings)
        .bind(column(|page| &page.text))
        .bind(column(|page| &page.rules))
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        sqlx::query(
            "insert into help_search_state (fingerprint, page_count) values ($1, $2)
               on conflict (only_row) do update
                 set fingerprint = excluded.fingerprint,
                     page_count = excluded.page_count",
        )
        .bind(fingerprint)
        .bind(i32::try_from(pages.len())?)
        .execute(self.unit_of_work.connection()?.get())
        .await?;
        Ok(())
    }

    /// The pages of the language with `tag` that have any of the words `query` names, best first,
    /// no more than [`MOST_HELP_SEARCH_RESULTS`].
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn search(
        &self,
        tag: &str,
        rules: &str,
        query: &str,
    ) -> Result<Vec<HelpSearchResult>, Failure> {
        // Nothing to look for matches nothing, and is not worth the trip.
        if query.is_empty() {
            return Ok(Vec::new());
        }
        // Normalised so that a score is between 0 and 1: rank / (rank + 1), which is flag 32. Ranked
        // by the weights of the document, so that a title outranks a heading and a heading a
        // paragraph. Ranked and cut to the most first, and only then given a snippet: making one is
        // the dear part, and a broad question matches many pages of which only the best are shown.
        // The score is a real in Postgres and read as a double, which only Rust's reading takes; it
        // differs from the TypeScript site's in its last digits, and nothing compares across them.
        let rows = sqlx::query(
            "with asked as (select to_tsquery($2::regconfig, $3) as query),
                  best as (
                    select name, title, headings, body,
                           ts_rank_cd(document, asked.query, 32) as score
                      from help_search_pages, asked
                     where language_tag = $1 and document @@ asked.query
                     order by score desc, name
                     limit $4)
             select best.name, best.title, best.score::float8 as score,
                    ts_headline($2::regconfig, best.title || E'\\n' || best.headings || E'\\n' || best.body,
                      asked.query,
                      'StartSel=\u{E000}, StopSel=\u{E001}, MaxWords=35, MinWords=15, MaxFragments=1')
                      as snippet
               from best, asked
              order by best.score desc, best.name",
        )
        .bind(tag)
        .bind(rules)
        .bind(query)
        .bind(i64::from(MOST_HELP_SEARCH_RESULTS))
        .fetch_all(self.unit_of_work.connection()?.get())
        .await?;
        rows.iter()
            .map(|row| {
                Ok(HelpSearchResult {
                    name: row.try_get("name")?,
                    title: row.try_get("title")?,
                    score: row.try_get("score")?,
                    snippet: row.try_get("snippet")?,
                })
            })
            .collect()
    }
}
