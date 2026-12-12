//! What stands behind the projecting store's feature: "an event store with projections" stands in
//! front of the Postgres store, on a database of the scenario's own, and "a place to keep notes" is
//! a table of it, which a projection writes to on the connection the append is made on. The world
//! and the steps are the application's (`specs/rust/application/support/projecting.rs`). Included
//! by the steps of the feature.
use std::sync::Arc;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::projection::Projection;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres_event_store::PostgresEventStore;
use croquetscores_infrastructure::unit_of_work::UnitOfWork;
use cucumber::given;
use serde_json::json;

use crate::database::ScenarioDatabase;
use crate::opaque::Opaque;
use crate::projecting::{Appending, CAUSED_BY, ExampleEvent, HAPPENED_AT, Notes};

struct ExampleEvents;

impl EventRegistry for ExampleEvents {
    type Event = ExampleEvent;

    fn write_down(&self, event: &ExampleEvent) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: "example".to_owned(),
            data: json!({ "called": event.called, "createdBy": CAUSED_BY, "occurredAt": HAPPENED_AT }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<ExampleEvent, Refused> {
        let called = kept.data.get("called").and_then(serde_json::Value::as_str);
        match (kept.name.as_str(), called) {
            ("example", Some(called)) => Ok(ExampleEvent {
                called: called.to_owned(),
            }),
            _ => Err(Refused::new(
                "EventStore.UnknownEvent",
                format!("An event kept as \"{}\" could not be read.", kept.name),
            )),
        }
    }
}

// It asks for the connection rather than being handed one, as every real projection will: so what
// it writes is in the transaction the append is in.
struct WritesNote {
    note: String,
    unit_of_work: Arc<UnitOfWork>,
}

#[async_trait]
impl Projection<ExampleEvent> for WritesNote {
    /// Writes the projection's note, in the transaction the append is in.
    ///
    /// # Panics
    ///
    /// Never in practice, as `Connection::get` says: a request being served holds its transaction
    /// until it is over.
    async fn project(
        &self,
        _stream: &str,
        _first_event: u64,
        _events: &[ExampleEvent],
    ) -> Result<(), Failure> {
        let mut connection = self.unit_of_work.connection()?;
        sqlx::query("insert into notes (note) values ($1)")
            .bind(&self.note)
            .execute(connection.get())
            .await?;
        Ok(())
    }
}

/// What the infrastructure stood up behind the world: the database the store keeps its events, and
/// the notes, in.
pub struct Kept {
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Arc<UnitOfWork>,
}

/// The notes table, on the scenario's database.
struct NotesTable {
    unit_of_work: Arc<UnitOfWork>,
    url: String,
}

#[async_trait]
impl Notes for NotesTable {
    fn writes(&self, note: &str) -> Box<dyn Projection<ExampleEvent>> {
        Box::new(WritesNote {
            note: note.to_owned(),
            unit_of_work: Arc::clone(&self.unit_of_work),
        })
    }

    // Asked on a connection of its own, as everybody else would see it, and not on the one that
    // wrote.
    /// Every note kept, in order.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be reached, or does not answer.
    async fn kept(&self) -> Vec<String> {
        let mut connection = <sqlx::PgConnection as sqlx::Connection>::connect(&self.url)
            .await
            .expect("a connection");
        sqlx::query_scalar("select note from notes order by note")
            .fetch_all(&mut connection)
            .await
            .expect("the notes")
    }
}

/// Stands up the Postgres event store on a database of the scenario's own, once a scenario.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given(expr = "an event store with projections")]
async fn the_event_store(world: &mut Appending) {
    // Once a scenario, so that a database stood up is always the one dropped when it is over.
    if world.behind.0.is_some() {
        return;
    }
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.underlying = Some(Opaque(Arc::new(PostgresEventStore::new(
        Arc::clone(&unit_of_work),
        ExampleEvents,
    ))));
    world.transactions = Some(Opaque(Arc::clone(&unit_of_work) as _));
    world.behind.put(Kept {
        database: Some(database),
        unit_of_work,
    });
}

/// Makes the notes table on the scenario's database, and the notes the projections write to it.
///
/// # Panics
///
/// Where the event store has not been stood up, or where the database cannot be reached or does not
/// make the table.
#[given(expr = "a place to keep notes")]
async fn a_place_to_keep_notes(world: &mut Appending) {
    let kept = world.behind.get::<Kept>();
    let database = kept.database.as_ref().expect("There is no database.");
    sqlx::raw_sql("create table notes (note text not null)")
        .execute(&mut database.connect().await)
        .await
        .expect("the notes table");
    let notes = NotesTable {
        unit_of_work: Arc::clone(&kept.unit_of_work),
        url: database.url(),
    };
    world.notes = Some(Opaque(Arc::new(notes)));
}
