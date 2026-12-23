//! What stands behind the failed sign ins' feature: "a record of failed sign ins" is the one kept
//! in Postgres, on a database of the scenario's own. The world and the steps are the application's
//! (`specs/application/support/ports/accounts/counting_sign_ins.rs`).
use std::sync::Arc;

use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::failed_sign_ins::PostgresFailedSignIns;
use cucumber::given;

use crate::counting_sign_ins::Counting;
use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;

/// What the infrastructure stood up behind the world, besides the record: the database it is kept
/// in.
pub struct Kept {
    pub database: Option<ScenarioDatabase>,
}

/// Stands the record of failed sign ins on Postgres, in a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given(expr = "a record of failed sign ins")]
async fn a_record(world: &mut Counting) {
    // Once a scenario, so that a database stood up is always the one dropped when it is over.
    if world.behind.0.is_some() {
        return;
    }
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.failed_sign_ins = Some(Opaque(Arc::new(PostgresFailedSignIns::new(Arc::clone(
        &unit_of_work,
    )))));
    world.transactions = Some(Opaque(unit_of_work));
    world.behind.put(Kept {
        database: Some(database),
    });
}
