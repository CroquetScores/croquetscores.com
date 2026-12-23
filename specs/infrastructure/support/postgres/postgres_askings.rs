//! What stands behind the password reset askings' feature: "a record of password reset askings" is
//! the one kept in Postgres, on a database of the scenario's own. The world and the steps are the
//! application's (`specs/application/support/ports/accounts/counting_askings.rs`).
use std::sync::Arc;

use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::password_reset_askings::PostgresPasswordResetAskings;
use cucumber::given;

use crate::counting_askings::Asking;
use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;

/// What the infrastructure stood up behind the world, besides the record: the database it is kept
/// in.
pub struct Kept {
    database: Option<ScenarioDatabase>,
}

impl Kept {
    /// Takes the database out, for what drops it once the scenario is over; nothing is left behind
    /// to be dropped twice.
    pub fn take_database(&mut self) -> Option<ScenarioDatabase> {
        self.database.take()
    }
}

/// Stands up a record of password reset askings kept in Postgres, on a database of the scenario's
/// own, once a scenario.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given(expr = "a record of password reset askings")]
async fn a_record(world: &mut Asking) {
    // Once a scenario, so that a database stood up is always the one dropped when it is over.
    if world.behind.0.is_some() {
        return;
    }
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.askings = Some(Opaque(Arc::new(PostgresPasswordResetAskings::new(
        Arc::clone(&unit_of_work),
    ))));
    world.transactions = Some(Opaque(unit_of_work));
    world.behind.put(Kept {
        database: Some(database),
    });
}
