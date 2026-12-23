//! What stands behind the aggregate repository's feature: "an aggregate repository of example
//! things" keeps them in the Postgres store, on a database of the scenario's own, written down as
//! "opened" and "renamed". The world and the steps are the application's
//! (`specs/application/support/things.rs`). Included by the steps of the feature.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::events::event_registry::{EventRegistry, KeptEvent};
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use cucumber::given;
use serde_json::json;

use crate::database::ScenarioDatabase;
use crate::things::{ThingEvent, Things};

/// How the example thing's events are kept: as "opened" and "renamed", saying the name and who
/// caused it and when.
struct ThingEvents;

fn unreadable(what: &str) -> Refused {
    Refused::new(
        "EventStore.UnknownEvent",
        format!("A kept event could not be read: {what}."),
    )
}

impl EventRegistry for ThingEvents {
    type Event = ThingEvent;

    fn write_down(&self, event: &ThingEvent) -> Result<KeptEvent, Refused> {
        let (kind, name, by, at) = match event {
            ThingEvent::Opened { name, by, at } => ("opened", name, by, at),
            ThingEvent::Renamed { name, by, at } => ("renamed", name, by, at),
        };
        Ok(KeptEvent {
            name: kind.to_owned(),
            data: json!({ "name": name, "createdBy": by.value(), "occurredAt": at.to_iso_string() }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<ThingEvent, Refused> {
        let text = |key: &str| {
            kept.data
                .get(key)
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| unreadable(key))
        };
        let name = text("name")?.to_owned();
        let by = AccountId::from_str(text("createdBy")?).map_err(|_| unreadable("createdBy"))?;
        let at =
            ReadOnlyDate::from_str(text("occurredAt")?).map_err(|_| unreadable("occurredAt"))?;
        match kept.name.as_str() {
            "opened" => Ok(ThingEvent::Opened { name, by, at }),
            "renamed" => Ok(ThingEvent::Renamed { name, by, at }),
            other => Err(unreadable(other)),
        }
    }
}

/// Stands the repository on the Postgres event store, in a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says.
#[given(expr = "an aggregate repository of example things")]
async fn the_repository(world: &mut Things) {
    // Once a scenario, so that a database stood up is always the one dropped when it is over.
    if world.behind.0.is_some() {
        return;
    }
    let database = ScenarioDatabase::create().await;
    let unit_of_work = Arc::new(UnitOfWork::new(database.pool()));
    world.stand_on(
        Arc::new(PostgresEventStore::new(
            Arc::clone(&unit_of_work),
            ThingEvents,
        )),
        unit_of_work,
    );
    world.behind.put(database);
}
