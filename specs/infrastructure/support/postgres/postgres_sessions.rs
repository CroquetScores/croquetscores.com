//! What stands behind the sessions' feature: "a store of sessions" is the one kept in Postgres, on
//! a database of the scenario's own, with each call made the way a request being served makes it.
//! The world and the steps every store is held to are the application's
//! (`specs/application/support/ports/accounts/keeping_sessions.rs`).
use std::sync::Arc;

use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::sessions::PostgresSessions;
use cucumber::given;

use crate::database::ScenarioDatabase;
use crate::keeping_sessions::KeepingSessions;
use crate::opaque::Opaque;

/// Stands up the store of sessions kept in Postgres, on a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given("a store of sessions")]
async fn a_store_of_sessions(world: &mut KeepingSessions) {
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.sessions = Some(Opaque(Arc::new(PostgresSessions::new(Arc::clone(
        &unit_of_work,
    )))));
    // The store asks for the connection of the request it is serving, which only a transaction of
    // the unit of work gives it.
    world.transactions = Some(Opaque(unit_of_work));
    world.behind.put(database);
}
