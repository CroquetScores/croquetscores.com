//! The world and the steps of the transaction behaviours' features: commands run in a transaction
//! they write in, and queries in a read-only one. Both are written with example requests whose
//! handlers do whatever the scenario says, in the order it says it, and record which connection
//! they ran on, so that a scenario can say two things ran in one transaction or did not. Included
//! by the steps of both features.

// The examples and the steps, each in a module of its own.
#[path = "transacting/came_of_it.rs"]
mod came_of_it;
#[path = "transacting/examples.rs"]
mod examples;
#[path = "transacting/handlers.rs"]
mod handlers;
#[path = "transacting/sending.rs"]
mod sending;

// The application's own, so that what a world holds is shown one way across the layers. Only
// `Opaque` of it is used here.
#[path = "../../../application/support/competitions/opaque.rs"]
#[allow(dead_code)]
mod opaque;
use crate::transacting::examples::Action;
use crate::transacting::examples::BreaksItsConstraint;
use crate::transacting::examples::ExampleCommand;
use crate::transacting::examples::ExampleCommandHandler;
use crate::transacting::examples::ExampleQueryHandler;
use crate::transacting::examples::Examples;
use crate::transacting::examples::OtherCommandHandler;
use crate::transacting::examples::QueryPlan;
use crate::transacting::examples::Seen;
use crate::transacting::examples::TakesTheConnectionAway;
use crate::transacting::examples::WritesItsNote;
use crate::transacting::examples::asked_at;
use std::sync::{Arc, Mutex, OnceLock};

use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::command::Stamp;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::projection::Projection;
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_infrastructure::database::read_only_transaction_behaviour::ReadOnlyTransactionBehaviour;
use croquetscores_infrastructure::database::transaction_behaviour::TransactionBehaviour;
use croquetscores_infrastructure::database::unit_of_work::UnitOfWork;
use croquetscores_infrastructure::postgres::event_store::PostgresEventStore;
use cucumber::World;
use tokio::sync::Barrier;

use crate::database::ScenarioDatabase;

use opaque::Opaque;

#[derive(Debug, Default, World)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own, not a state of one thing"
)]
pub struct Transacting {
    pub database: Option<ScenarioDatabase>,
    unit_of_work: Option<Arc<UnitOfWork>>,
    commands_in_a_transaction: bool,
    queries_read_only: bool,
    // What the scenario has said of the handlers, until the mediator is put together with them.
    command_answer: Option<String>,
    command_actions: Option<Vec<Action>>,
    other_command: bool,
    runs_its_own: bool,
    other_runs_its_own: bool,
    query_plan: Option<QueryPlan>,
    between_reads: Option<String>,
    projection: Option<String>,
    commit_fails: bool,
    rollback_fails: bool,
    mediator: Option<Opaque<Arc<Mediator>>>,
    seen: Arc<Mutex<Seen>>,
    answer: Option<String>,
    failure: Option<Failure>,
    asked: Option<String>,
}

impl Transacting {
    /// Makes the scenario's database, where it has none yet.
    ///
    /// # Panics
    ///
    /// As `ScenarioDatabase::create` does: where the database cannot be reached, or the template it
    /// is copied from cannot be made.
    async fn ensure(&mut self) {
        if self.database.is_some() {
            return;
        }
        let database = ScenarioDatabase::create().await;
        self.unit_of_work = Some(Arc::new(UnitOfWork::new(database.pool())));
        self.database = Some(database);
    }

    /// The unit of work over the scenario's database.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(self.unit_of_work.as_ref().expect("There is no database."))
    }

    /// The scenario's database.
    ///
    /// # Panics
    ///
    /// Where there is no database yet.
    fn database(&self) -> &ScenarioDatabase {
        self.database.as_ref().expect("There is no database.")
    }

    /// What the example command's handler does, as the scenario has said it so far.
    ///
    /// # Panics
    ///
    /// Where no handler is registered for the example command.
    fn actions(&mut self) -> &mut Vec<Action> {
        self.command_actions
            .as_mut()
            .expect("No handler is registered for the example command.")
    }

    /// What the example query's handler does, as the scenario has said it so far.
    ///
    /// # Panics
    ///
    /// Where no handler is registered for the example query.
    fn query_plan(&mut self) -> &mut QueryPlan {
        self.query_plan
            .as_mut()
            .expect("No handler is registered for the example query.")
    }

    /// The mediator, put together once, with everything the scenario said of it.
    ///
    /// # Panics
    ///
    /// Where there is no database yet. Never otherwise in practice: each handler is registered
    /// once, and the mediator is made known to them once.
    fn mediator(&mut self) -> Arc<Mediator> {
        if let Some(Opaque(mediator)) = &self.mediator {
            return Arc::clone(mediator);
        }
        let unit_of_work = self.unit_of_work();
        let url = self.database().url();
        let meeting = Arc::new(Barrier::new(2));
        let mediator_of = Arc::new(OnceLock::new());
        let mut mediator = Mediator::default();
        if self.commands_in_a_transaction {
            mediator.add_command_behaviour(TransactionBehaviour::new(Arc::clone(&unit_of_work)));
        }
        if self.commit_fails {
            mediator.add_command_behaviour(BreaksItsConstraint {
                unit_of_work: Arc::clone(&unit_of_work),
            });
        }
        if self.rollback_fails {
            mediator.add_command_behaviour(TakesTheConnectionAway {
                unit_of_work: Arc::clone(&unit_of_work),
                database: url.clone(),
            });
        }
        if self.queries_read_only {
            mediator
                .add_query_behaviour(ReadOnlyTransactionBehaviour::new(Arc::clone(&unit_of_work)));
        }
        if let Some(actions) = self.command_actions.clone() {
            let store = self.projection.clone().map(|note| {
                Arc::new(ProjectingEventStore::new(
                    PostgresEventStore::new(Arc::clone(&unit_of_work), Examples),
                    vec![Box::new(WritesItsNote {
                        note,
                        unit_of_work: Arc::clone(&unit_of_work),
                        seen: Arc::clone(&self.seen),
                    }) as Box<dyn Projection<String>>],
                ))
            });
            mediator
                .handle_command(ExampleCommandHandler {
                    unit_of_work: Arc::clone(&unit_of_work),
                    database: url.clone(),
                    seen: Arc::clone(&self.seen),
                    answer: self
                        .command_answer
                        .clone()
                        .unwrap_or_else(|| "handled".to_owned()),
                    actions,
                    store,
                    meeting: Arc::clone(&meeting),
                    mediator: Arc::clone(&mediator_of),
                    other_runs_its_own: self.other_runs_its_own,
                })
                .expect("registered");
        }
        if self.other_command {
            mediator
                .handle_command(OtherCommandHandler {
                    seen: Arc::clone(&self.seen),
                })
                .expect("registered");
        }
        if let Some(plan) = self.query_plan.clone() {
            mediator
                .handle_query(ExampleQueryHandler {
                    unit_of_work: Arc::clone(&unit_of_work),
                    database: url,
                    seen: Arc::clone(&self.seen),
                    plan,
                    between_reads: self.between_reads.clone(),
                    meeting,
                })
                .expect("registered");
        }
        let mediator = Arc::new(mediator);
        mediator_of
            .set(Arc::downgrade(&mediator))
            .expect("set once");
        self.mediator = Some(Opaque(Arc::clone(&mediator)));
        mediator
    }

    /// The example command, as the scenario has said it runs.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment it is asked at is written as a moment is.
    fn the_example_command(&self) -> ExampleCommand {
        ExampleCommand {
            stamp: Stamp::new(asked_at(), None),
            runs_its_own: self.runs_its_own,
        }
    }

    fn settled(&mut self, outcome: Result<String, Failure>) {
        match outcome {
            Ok(answer) => self.answer = Some(answer),
            Err(failure) => self.failure = Some(failure),
        }
    }

    /// What the handlers and the projection saw.
    ///
    /// # Panics
    ///
    /// Where a lock on what was seen has been poisoned by a panic while it was held.
    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.seen.lock().expect("what was seen")
    }

    /// The notes, in order, as a connection of their own reads them.
    ///
    /// # Panics
    ///
    /// Where there is no database yet, it cannot be reached, or it has no place to keep notes.
    async fn notes(&self) -> Vec<String> {
        sqlx::query_scalar("select note from notes order by note")
            .fetch_all(&mut self.database().connect().await)
            .await
            .expect("the notes")
    }
}

// Putting it together -------------------------------------------------------------

// The command's handler -------------------------------------------------------------

// The query's handler ------------------------------------------------------------------

// Sending and asking -------------------------------------------------------------------

// What came of it -------------------------------------------------------------------------
