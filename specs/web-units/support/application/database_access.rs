//! The application the web crate's scenarios stand up, in `support/application.rs`: the database
//! taken away from the application and given back.

use crate::scenario_database::ScenarioDatabase;
use croquetscores_infrastructure::config::load_config;
use croquetscores_infrastructure::events::event_registry::EventRegistry;
use croquetscores_web::serving::server::build_application;
use sqlx::{AssertSqlSafe, Connection, PgConnection};

use super::Built;
use super::settings::the_settings_over;

// Asked of the server rather than of the scenario's database, which is the one being taken away:
// a database that has stopped accepting connections would not take the connection to say so. At
// the database the harness makes and drops every scenario's from.
/// Has the database server do `sql`.
///
/// # Panics
///
/// Where no `DATABASE_URL` is set and the repository's `.env` cannot be read or has none, as
/// `server_url` says; or where the database server cannot be reached, or will not do `sql`.
async fn through_the_server(sql: &str) {
    let mut connection = PgConnection::connect(&crate::scenario_database::server_url())
        .await
        .expect("the server reached");
    // The name in it is the harness's own making, never anything a scenario says.
    sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
        .execute(&mut connection)
        .await
        .unwrap_or_else(|failure| panic!("The server would not do {sql:?}: {failure}"));
    let _ = connection.close().await;
}

/// Has `database` refuse connections, and ends the ones it has. A connection the application's
/// pool held is found ended when it is next given out, and one opened in its place is refused, as
/// after an outage that has gone on for a while.
///
/// # Panics
///
/// As `through_the_server` does: where no `DATABASE_URL` is set and the repository's `.env` cannot
/// be read or has none, as `server_url` says; or where the database server cannot be reached, or
/// will not do what is asked of it.
pub async fn take_away(database: &ScenarioDatabase) {
    let name = database.name();
    through_the_server(&format!(
        "alter database \"{name}\" with allow_connections false; \
             select pg_terminate_backend(pid) from pg_stat_activity \
              where datname = '{name}' and pid <> pg_backend_pid()"
    ))
    .await;
}

/// Has `database` take connections again.
///
/// # Panics
///
/// As `through_the_server` does: where no `DATABASE_URL` is set and the repository's `.env` cannot
/// be read or has none, as `server_url` says; or where the database server cannot be reached, or
/// will not do what is asked of it.
pub async fn give_back(database: &ScenarioDatabase) {
    let name = database.name();
    through_the_server(&format!(
        "alter database \"{name}\" with allow_connections true"
    ))
    .await;
}

/// Starts the site over the database at `database_url`, given the test control's token `token`
/// among its settings, as a site is given it, and built as the site is built, and answers what its
/// settings were refused with if it would not start. Nothing is connected to, so the database need
/// not be there: what is said of it is what it is called. What is started is let go at once, since
/// a scenario that asks this is about whether the site starts and not about what it then answers.
///
/// # Panics
///
/// When the settings are taken and the site still cannot be built, since that is not the refusal
/// a scenario is asking about, and would otherwise pass for it.
#[allow(dead_code)]
pub fn start_over(database_url: &str, token: &str) -> Result<(), String> {
    let settings = the_settings_over(database_url, &[("TEST_CONTROL_TOKEN", token)]);
    let config = load_config(&settings).map_err(|refused| refused.to_string())?;
    build_application(config).expect("The application could not be built");
    Ok(())
}

impl<R: EventRegistry> Built<R> {
    /// Has the scenario's database refuse connections, and ends the ones it has.
    ///
    /// # Panics
    ///
    /// As `take_away` does: where the database server cannot be found or reached, or will not do
    /// what is asked of it.
    #[allow(dead_code)]
    pub async fn take_the_database_away(&self) {
        take_away(&self.database).await;
    }

    /// Has the scenario's database take connections again.
    ///
    /// # Panics
    ///
    /// As `give_back` does: where the database server cannot be found or reached, or will not do
    /// what is asked of it.
    #[allow(dead_code)]
    pub async fn give_the_database_back(&self) {
        give_back(&self.database).await;
    }
}
