//! The players the world rankings know, said to be there by the test control, as the
//! `addWorldRankingPlayer`, `archiveWorldRankingPlayer` and `renumberWorldRankingPlayer` of
//! `server.ts` are for the TypeScript site: put in a sport's table as an import would have left
//! them, archived as the import archives a player the rankings no longer list, and given another
//! number as the rankings give one when they find two players of one name. So the API's lists of
//! the players and their games (`api/v1/world_ranking_players.rs`) have something to list that no
//! scenario has to bring over from the rankings' site. What a sport's table holds is told as plain
//! data too, as `keptWorldRankingPlayers` tells it, so that a scenario can say what was kept.
//!
//! Part of the test control, and guarded as it is: put among the control's own routes
//! (`test_control.rs`), which answer only to the token.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use croquetscores_application::failure::Failure;
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgPool};

use crate::requested_at::{Clock, moment_of};
use crate::test_control::{asked_in, body_of, refused};

// Statements here are built with `AssertSqlSafe`, since a table's name cannot be a bound value.
// Every name in one is written out below and chosen by the sport's enum, so nothing a caller sends
// is ever part of a statement.
const fn table_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_players",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_players",
    }
}

const fn identifier_of(sport: WorldRankingSport) -> &'static str {
    match sport {
        WorldRankingSport::AssociationCroquet => "ac_world_ranking_id",
        WorldRankingSport::GolfCroquet => "gc_world_ranking_id",
    }
}

/// The control's routes that say what the rankings hold, beneath the control's prefix, which the
/// control puts among its own (`test_control.rs`), so that they answer only to its token.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub(crate) fn routes(pool: &PgPool, clock: &Clock) -> Router {
    let (adding, added_at) = (pool.clone(), clock.clone());
    let listing = pool.clone();
    let (archiving, archived_at) = (pool.clone(), clock.clone());
    let (renumbering, renumbered_at) = (pool.clone(), clock.clone());
    Router::new()
        .route(
            "/__test/world-ranking-players",
            get(move |request: Request| list(listing.clone(), request))
                .post(move |request: Request| add(adding.clone(), added_at.clone(), request)),
        )
        .route(
            "/__test/world-ranking-players/archive",
            post(move |request: Request| archive(archiving.clone(), archived_at.clone(), request)),
        )
        .route(
            "/__test/world-ranking-players/renumber",
            post(move |request: Request| {
                renumber(renumbering.clone(), renumbered_at.clone(), request)
            }),
        )
}

const NOT_WRITABLE: &str = "TestControl.NotWritable";

// A player as a sport's table holds them: their name, the site's id for them, the rankings'
// number, their country where one is kept, and when they changed and were archived, written.
type HeldPlayer = (String, String, i64, Option<String>, String, Option<String>);

// The sport `"sport"` names by its code, or association croquet's where it names none and
// `defaulted` says that is what nothing means, as the TypeScript control reads it.
fn sport_in(said: &Value, defaulted: bool) -> Option<WorldRankingSport> {
    match said.get("sport") {
        None if defaulted => Some(WorldRankingSport::AssociationCroquet),
        Some(Value::String(code)) => code.parse::<WorldRankingSport>().ok(),
        _ => None,
    }
}

// The moment `"at"` names, as the TypeScript control reads it, or the moment the site believes it
// is where it names none or one that is not a moment. The harness sends the moment the scenario set
// up at with every call here, so that a scenario that asks what changed since that moment is not
// told of the few milliseconds since.
fn at_of(said: &Value, clock: &Clock) -> String {
    said.get("at")
        .and_then(Value::as_str)
        .and_then(|written| written.parse::<jiff::Timestamp>().ok())
        .and_then(|moment| ReadOnlyDate::from_millis(moment.as_millisecond()).ok())
        .unwrap_or_else(|| moment_of(&clock()))
        .to_iso_string()
}

// A number the rankings give a player, where `"name"` holds a whole number. Nothing where it holds
// nothing, and refused where it holds anything else.
fn number_in(said: &Value, name: &str) -> Result<Option<i64>, ()> {
    match said.get(name) {
        None => Ok(None),
        Some(value) => value.as_i64().map(Some).ok_or(()),
    }
}

fn answered(status: StatusCode, told: &Value) -> Response {
    (
        status,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        told.to_string(),
    )
        .into_response()
}

fn failed(failure: impl Into<Failure>) -> Response {
    crate::errors::Failed(failure.into()).into_response()
}

// The players a sport's table holds, the sport `?sport=…` names by its code, as
// `{"names": ["…"], "players": [{"name": "…", "id": "…", "worldRankingId": 11, "country": "nz",
// "changedAt": "…", "archivedAt": null}]}`, in the order of their names, as the TypeScript control
// tells them: the country left out where none is kept, and each moment written as the TypeScript
// control writes one, to the millisecond. A sport the rankings have no list of is refused.
async fn list(pool: PgPool, request: Request) -> Response {
    let Some(sport) = asked_in(&request, "sport")
        .parse::<WorldRankingSport>()
        .ok()
    else {
        return refused(NOT_WRITABLE);
    };
    let (table, id) = (table_of(sport), identifier_of(sport));
    let held: Vec<HeldPlayer> = match sqlx::query_as(AssertSqlSafe(format!(
        "select name, {id}, world_ranking_id::bigint, country,
                    {changed}, {archived}
               from {table} order by name",
        changed = iso_of("changed_at"),
        archived = iso_of("archived_at"),
    )))
    .fetch_all(&pool)
    .await
    {
        Ok(held) => held,
        Err(failure) => return failed(failure),
    };
    let names: Vec<&str> = held.iter().map(|(name, ..)| name.as_str()).collect();
    let players: Vec<Value> = held
        .iter()
        .map(|(name, id, number, country, changed_at, archived_at)| {
            let mut player = serde_json::json!({
                "name": name,
                "id": id,
                "worldRankingId": number,
                "changedAt": changed_at,
                "archivedAt": archived_at,
            });
            if let (Some(country), Value::Object(fields)) = (country, &mut player) {
                fields.insert("country".to_owned(), Value::from(country.as_str()));
            }
            player
        })
        .collect();
    answered(
        StatusCode::OK,
        &serde_json::json!({ "names": names, "players": players }),
    )
}

// The column `column`, a moment, written as the TypeScript control writes one, to the millisecond
// in UTC, or nothing where it holds none. Only ever given a name written out above.
fn iso_of(column: &str) -> String {
    format!(r#"to_char({column} at time zone 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"')"#)
}

// A player the rankings are said to hold, as `{"sport": "ac", "name": "Ann Archer",
// "worldRankingId": 11, "country": "nz"}` says, the number and the country where they are said.
// Answered with the id the site gave them.
//
// A name is one player's and so is a number, so a player given again is the same player or is
// refused, and not given two numbers or another player's: the same name and number again is the
// same player. Golf croquet's are told apart by their country as well, which a scenario that does
// not say is England, and the same name in another country is another player.
async fn add(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let (Some(sport), Some(name)) = (
        sport_in(&said, false),
        said.get("name").and_then(Value::as_str),
    ) else {
        return refused(NOT_WRITABLE);
    };
    let Ok(number) = number_in(&said, "worldRankingId") else {
        return refused(NOT_WRITABLE);
    };
    let country = match said.get("country") {
        None => None,
        Some(Value::String(country)) => Some(country.clone()),
        Some(_) => return refused(NOT_WRITABLE),
    };
    let from = match sport {
        WorldRankingSport::GolfCroquet => Some(country.unwrap_or_else(|| "england".to_owned())),
        WorldRankingSport::AssociationCroquet => country,
    };
    let (table, id) = (table_of(sport), identifier_of(sport));
    // Association croquet's are told apart by their names alone. The country is still named in its
    // statement, as always true, so that both sports' statements take the same three values.
    let same_country = match sport {
        WorldRankingSport::GolfCroquet => "and country = $3",
        WorldRankingSport::AssociationCroquet => "and ($3::text is null or $3::text is not null)",
    };
    let held: Vec<(String, String, i64)> = match sqlx::query_as(AssertSqlSafe(format!(
        "select {id}, name, world_ranking_id::bigint from {table}
          where ((name = $1 {same_country}) or world_ranking_id = $2::bigint)"
    )))
    .bind(name)
    .bind(number)
    .bind(from.as_deref())
    .fetch_all(&pool)
    .await
    {
        Ok(held) => held,
        Err(failure) => return failed(failure),
    };
    let named = held.iter().find(|(_, each, _)| each == name);
    if held.iter().any(|(_, each, _)| each != name)
        || named.is_some_and(|(_, _, kept)| number.is_some_and(|number| number != *kept))
    {
        return refused(NOT_WRITABLE);
    }
    if let Some((kept, _, _)) = named {
        return answered(StatusCode::CREATED, &serde_json::json!({ "id": kept }));
    }
    // The number the scenario said, or the next one, and an identifier of its own, which no
    // scenario that asks for a player by name is about. Changed when the site's clock says, not the
    // database's, since the scenarios that ask what changed since a moment move the site's.
    let made: Result<String, _> = sqlx::query_scalar(AssertSqlSafe(format!(
        "insert into {table} ({id}, world_ranking_id, name, changed_at, country)
         select '{}-world-ranking-id/' || gen_random_uuid(),
                coalesce($2::bigint,
                  (select coalesce(max(world_ranking_id), 0) + 1 from {table})),
                $1, $3::timestamptz, $4
         returning {id}",
        sport.code()
    )))
    .bind(name)
    .bind(number)
    .bind(at_of(&said, &clock))
    .bind(from.as_deref())
    .fetch_one(&pool)
    .await;
    match made {
        Ok(made) => answered(StatusCode::CREATED, &serde_json::json!({ "id": made })),
        Err(failure) => failed(failure),
    }
}

// The player of the sport, association croquet's unless it is said, that `"name"` names, listed by
// the rankings no more: archived once, as the import archives a player, so that the first moment
// stays and nothing changes when it is said again. Refused where there is no such player.
async fn archive(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let (Some(sport), Some(name)) = (
        sport_in(&said, true),
        said.get("name").and_then(Value::as_str),
    ) else {
        return refused(NOT_WRITABLE);
    };
    let archived = sqlx::query(AssertSqlSafe(format!(
        "update {}
            set archived_at = coalesce(archived_at, $2::timestamptz),
                changed_at = case when archived_at is null
                                  then $2::timestamptz else changed_at end
          where name = $1",
        table_of(sport)
    )))
    .bind(name)
    .bind(at_of(&said, &clock))
    .execute(&pool)
    .await;
    match archived {
        Ok(done) if done.rows_affected() == 1 => answered(StatusCode::OK, &serde_json::json!({})),
        Ok(_) => refused(NOT_WRITABLE),
        Err(failure) => failed(failure),
    }
}

// The player of the sport, association croquet's unless it is said, that `"name"` names, given the
// number `"worldRankingId"` says. Another player's number is refused here and not left to the
// table's constraint, which would answer as a failure of the site, and so is a player there is not.
async fn renumber(pool: PgPool, clock: Clock, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let (Some(sport), Some(name), Ok(Some(number))) = (
        sport_in(&said, true),
        said.get("name").and_then(Value::as_str),
        number_in(&said, "worldRankingId"),
    ) else {
        return refused(NOT_WRITABLE);
    };
    let table = table_of(sport);
    let taken: Result<Option<i32>, _> = sqlx::query_scalar(AssertSqlSafe(format!(
        "select 1 from {table} where world_ranking_id = $2::bigint and name <> $1"
    )))
    .bind(name)
    .bind(number)
    .fetch_optional(&pool)
    .await;
    match taken {
        Ok(None) => {}
        Ok(Some(_)) => return refused(NOT_WRITABLE),
        Err(failure) => return failed(failure),
    }
    let renumbered = sqlx::query(AssertSqlSafe(format!(
        "update {table} set world_ranking_id = $2::bigint, changed_at = $3::timestamptz
          where name = $1"
    )))
    .bind(name)
    .bind(number)
    .bind(at_of(&said, &clock))
    .execute(&pool)
    .await;
    match renumbered {
        Ok(done) if done.rows_affected() == 1 => answered(StatusCode::OK, &serde_json::json!({})),
        Ok(_) => refused(NOT_WRITABLE),
        Err(failure) => failed(failure),
    }
}
