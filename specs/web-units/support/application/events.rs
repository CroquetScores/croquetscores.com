//! The application the web crate's scenarios stand up, in `support/application.rs`: the example
//! events a scenario keeps, and what it projects them with.

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::events::event_registry::{EventRegistry, KeptEvent};
use serde_json::json;
use std::sync::{Arc, Mutex};

/// The example events the application is built with: one kind, kept under a name no event of the
/// site has, saying only what it is called. They mean nothing, which is the point: what is said of
/// keeping and projecting them is said of the application's store, whatever it keeps.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExampleEvents;

impl EventRegistry for ExampleEvents {
    type Event = String;

    fn write_down(&self, event: &String) -> Result<KeptEvent, Refused> {
        Ok(KeptEvent {
            name: "example".to_owned(),
            data: json!({ "called": event }),
        })
    }

    fn read_back(&self, kept: &KeptEvent) -> Result<String, Refused> {
        kept.data["called"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| Refused::new("EventStore.UnknownEvent", "An example with no name."))
    }
}

pub(super) type Projections = Arc<Mutex<Vec<Arc<dyn Projection<String>>>>>;

/// The scenario's projections, which the application's store is given once, when it is built, and
/// which hands each append to whatever the scenario has added since: a projection is said after the
/// application is built, as a Background, and a store's projections are fixed when it is made.
pub(super) struct TheScenarios(pub(super) Projections);

#[async_trait]
impl Projection<String> for TheScenarios {
    /// Hands the append to every projection the scenario has added, in the order they were added.
    ///
    /// # Panics
    ///
    /// Where something panicked while it held the scenario's projections.
    async fn project(
        &self,
        stream: &str,
        first_event: u64,
        events: &[String],
    ) -> Result<(), Failure> {
        // Copied out, so that the list is not held while a projection waits on the database.
        let projections = self.0.lock().expect("the projections").clone();
        for projection in projections {
            projection.project(stream, first_event, events).await?;
        }
        Ok(())
    }
}
