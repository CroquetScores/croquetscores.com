//! Everything forgotten between scenarios: what the specs of the website wrote, taken out of the
//! database they share, and what is kept across scenarios left as it is.

use axum::response::IntoResponse;
use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::Response;
use croquetscores_application::mediator::failure::Failure;
use sqlx::{AssertSqlSafe, PgPool};

use super::clock::SettableClock;
use super::event_store::ReadsRefusable;
use super::reader_check::StandInReaderCheck;
use super::world_ranking_countries::ListedCountries;
use crate::serving::admin_page::AdminBuild;
use crate::serving::errors::Failed;

// Forgets what the site kept, then puts the clock back, the stand-in for the services back as it
// was made, the world rankings' lists back to naming no country, the build back to the one the
// admin was built to, and lets the API read the events again, in that order: a scenario begins by
// having the site forget what the last one left, the time it set, the services it took down, the
// countries it listed, the deploy it said happened and what it refused included. What else other
// parts of the control can change comes to this one with the rules that say it.
pub(super) async fn forget(
    pool: PgPool,
    clock: SettableClock,
    reads: Option<Arc<dyn ReadsRefusable>>,
    stand_in: Option<Arc<StandInReaderCheck>>,
    listed: Option<Arc<ListedCountries>>,
    build: Arc<AdminBuild>,
) -> Response {
    if let Err(failure) = forget_everything(&pool).await {
        return Failed(failure).into_response();
    }
    clock.reset();
    if let Some(stand_in) = stand_in {
        stand_in.reset();
    }
    if let Some(listed) = listed {
        listed.reset();
    }
    build.forget_deploying_again();
    if let Some(reads) = reads {
        reads.refuse(false);
    }
    StatusCode::NO_CONTENT.into_response()
}

// What a scenario leaves behind and the next must not find: everything the site keeps, but for the
// record of which migrations were run, without which the next start would run them again, and the
// help's search index, which is a copy of files and is not made again for each scenario.
const KEPT_ACROSS_SCENARIOS: [&str; 3] = [
    "schema_migrations",
    "help_search_pages",
    "help_search_state",
];

// Left alone as well, on purpose: a table whose name begins with `import` is what the import keeps,
// and is never emptied, by anything but the import (AI.md section 9).
const NEVER_TOUCHED: &str = "import";

// Whether the table called `name` is emptied when the site forgets.
pub(super) fn forgotten(name: &str) -> bool {
    !KEPT_ACROSS_SCENARIOS.contains(&name) && !name.starts_with(NEVER_TOUCHED)
}

// Only a site given the token has a control to ask this of, and a site refuses a token over any
// database the specs did not make (config.rs), so the database emptied here is one the specs made.
//
// Every name is one Postgres gave, read from pg_tables, and is quoted as a name is, so nothing
// written by a caller reaches the statement. One statement, so that no table waits on another's
// foreign key. Without a cascade: every table the forgetting empties is in the statement already,
// so a cascade could only reach a table it leaves alone, such as one the import keeps, and a
// statement that would have to empty one of those fails instead.
async fn forget_everything(pool: &PgPool) -> Result<(), Failure> {
    let names: Vec<String> =
        sqlx::query_scalar("select tablename::text from pg_tables where schemaname = 'public'")
            .fetch_all(pool)
            .await?;
    let tables: Vec<String> = names
        .iter()
        .filter(|name| forgotten(name))
        .map(|name| format!("public.\"{}\"", name.replace('"', "\"\"")))
        .collect();
    if tables.is_empty() {
        return Ok(());
    }
    let truncate = format!("truncate {} restart identity", tables.join(", "));
    sqlx::query(AssertSqlSafe(truncate)).execute(pool).await?;
    Ok(())
}
