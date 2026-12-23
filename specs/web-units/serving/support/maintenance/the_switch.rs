//! The steps of `maintenance.feature`, in `serving/maintenance.steps.rs`: the switch.

use croquetscores_application::ports::database::database_access::DatabaseAccess;
use cucumber::given;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection};

use super::Maintained;

/// Turns database access off at the moment the server's clock reads, for `minutes`.
///
/// # Panics
///
/// Where the scenario has not built the application, the server's clock reads a moment the site
/// cannot hold, or the return `minutes` after it is one the site cannot hold.
#[given(expr = "database access is turned off for {int} minutes")]
async fn database_access_is_turned_off(world: &mut Maintained, minutes: u32) {
    let at = world.now();
    world
        .access
        .turn_off(f64::from(minutes), at, None)
        .await
        .expect("turned off");
}

#[given(expr = "database access is turned on")]
async fn database_access_is_turned_on(world: &mut Maintained) {
    world.access.turn_on().await.expect("turned on");
}

/// The database, taken away the way a database is lost: it stops accepting connections, and the
/// ones it has are ended. Done to the real database rather than to a stand-in, so that the site is
/// held to what Postgres says when it is down. Each scenario has a database of its own, so taking
/// it away is nobody else's loss, and it is dropped once the scenario is over all the same.
///
/// # Panics
///
/// Where the scenario has not built the application, the database's address cannot be found or
/// read, or the database server cannot be reached or will not close the database to connections or
/// end the ones it has.
#[given(expr = "the database cannot be reached")]
async fn the_database_cannot_be_reached(world: &mut Maintained) {
    let name = world.built().database().name().to_owned();
    // Asked of the server rather than of the scenario's database, which Postgres will not close to
    // connections from inside, at the database every server has.
    let server: PgConnectOptions = world
        .built()
        .database()
        .url()
        .parse()
        .expect("the database's address");
    let mut connection = PgConnection::connect_with(&server.database("postgres"))
        .await
        .expect("the server reached");
    // The name is the harness's own making, never anything a scenario says.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "alter database \"{name}\" with allow_connections false"
    )))
    .execute(&mut connection)
    .await
    .expect("the database closed to connections");
    sqlx::query("select pg_terminate_backend(pid) from pg_stat_activity where datname = $1")
        .bind(&name)
        .execute(&mut connection)
        .await
        .expect("the connections ended");
}
