//! The server's log put where it is kept, for the features about reading and removing it. An entry
//! is written as the logger's stream writes one, a row for each, rather than by logging, since what
//! is held here is what happens to rows already kept. Included by the steps of the log's own
//! features and by what stands the application's server log up.
use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::json;
use sqlx::Row;

use crate::database::ScenarioDatabase;

// The numbers the logger writes its levels in. Written out here and not read from the adapter, so
// that an adapter that read them wrongly would not agree with the rows it is read from.
/// The number the logger writes the level `severity` in, where `severity` is none for Info.
///
/// # Panics
///
/// Where `severity` names no level.
fn level_named(severity: Option<&str>) -> i16 {
    match severity {
        None | Some("Info") => 30,
        Some("Trace") => 10,
        Some("Debug") => 20,
        Some("Warn") => 40,
        Some("Error") => 50,
        Some("Fatal") => 60,
        Some(other) => panic!("There is no severity called {other}."),
    }
}

/// Keeps an entry written at `written_at`, with the reference a reader was shown where it carried
/// one, as the whole line.
///
/// # Panics
///
/// Where `severity` names no level, or where the scenario's database cannot be reached or does not
/// keep the entry.
pub async fn keep_line(
    database: &ScenarioDatabase,
    written_at: ReadOnlyDate,
    message: &str,
    severity: Option<&str>,
    reference: Option<&str>,
) {
    let level = level_named(severity);
    let mut line = json!({ "level": level, "msg": message });
    if let Some(reference) = reference {
        line["correlationId"] = json!(reference);
    }
    sqlx::query(
        "insert into server_log (written_at, severity, message, details)
         values (to_timestamp($1 / 1000.0), $2, $3, $4)",
    )
    .bind(written_at.to_millis())
    .bind(level)
    .bind(message)
    .bind(line)
    .execute(&mut database.connect().await)
    .await
    .expect("the entry kept");
}

/// What every entry kept says, in no order.
///
/// # Panics
///
/// Where the scenario's database cannot be reached or read.
pub async fn messages_kept(database: &ScenarioDatabase) -> Vec<String> {
    sqlx::query("select message from server_log")
        .fetch_all(&mut database.connect().await)
        .await
        .expect("the entries")
        .iter()
        .map(|row| row.get("message"))
        .collect()
}
