//! The steps of `test_control/event_store.feature`, carried out against
//! `src/crates/web/src/test_control/event_store.rs` and the store it tells
//! (`src/crates/infrastructure/src/events/event_store_with_refusable_reads.rs`). Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
//!
//! The store is held to a store of its own that keeps its events in memory, and to a small router
//! whose every address is a request the store is read or appended to for, so that what is asked is
//! who is asking and nothing else of the site is in the way. It is asked in process, so no socket
//! is opened, and no database is needed.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::events::event_store::EventStore;
use croquetscores_infrastructure::events::event_store_with_refusable_reads::{
    EventStoreWithRefusableReads, EventsReadByMarkedWork,
};
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use croquetscores_web::test_control::event_store::{
    mark_requests_to_the_api, register_test_control_event_store,
};
use cucumber::{World, given, then, when};
use tower::ServiceExt;

const TOKEN: &str = "open sesame";

/// The one stream every request reads or appends to.
const STREAM: &str = "tournament/spring";

/// A store that keeps what it is given and is never refused, so that a refusal seen is the
/// guard's. Its events are only names, since what they hold is nothing to the guard.
#[derive(Debug, Default)]
struct MemoryEvents {
    kept: Mutex<HashMap<String, Vec<String>>>,
}

impl MemoryEvents {
    /// How many events are kept in `stream`.
    ///
    /// # Panics
    ///
    /// Where a lock on the events kept has been poisoned by a panic while it was held.
    fn kept_in(&self, stream: &str) -> usize {
        self.kept
            .lock()
            .expect("the events kept")
            .get(stream)
            .map_or(0, Vec::len)
    }
}

#[async_trait]
impl EventStore for MemoryEvents {
    type Event = String;

    /// Keeps `events` at the end of `stream`, whatever version it is expected to be at.
    ///
    /// # Panics
    ///
    /// Where a lock on the events kept has been poisoned by a panic while it was held.
    async fn append_events(
        &self,
        stream: &str,
        _expected_version: u64,
        events: &[String],
    ) -> Result<(), Failure> {
        self.kept
            .lock()
            .expect("the events kept")
            .entry(stream.to_owned())
            .or_default()
            .extend_from_slice(events);
        Ok(())
    }

    /// The events kept in `stream`, or none.
    ///
    /// # Panics
    ///
    /// Where a lock on the events kept has been poisoned by a panic while it was held.
    async fn events(&self, stream: &str) -> Result<Vec<String>, Failure> {
        Ok(self
            .kept
            .lock()
            .expect("the events kept")
            .get(stream)
            .cloned()
            .unwrap_or_default())
    }
}

type Store = EventStoreWithRefusableReads<Arc<MemoryEvents>>;

#[derive(Debug)]
struct Scene {
    events: Arc<MemoryEvents>,
    router: Router,
    /// What the last read for a request read back, which a refused read leaves as it was.
    read_back: Arc<Mutex<Option<Vec<String>>>>,
    /// What the last read for a request failed with, if it did.
    failed: Arc<Mutex<Option<Failure>>>,
    answered: Option<StatusCode>,
}

/// The store of events the scenario made, the site's guard around it, and what was asked.
#[derive(Debug, Default, World)]
struct Control {
    scene: Option<Scene>,
}

impl Control {
    /// The store of events the scenario made, and what was asked of it.
    ///
    /// # Panics
    ///
    /// Where no store of events was made.
    fn scene(&mut self) -> &mut Scene {
        self.scene.as_mut().expect("No store of events was made.")
    }
}

/// Every address reads the stream, and `POST` appends to it, as whatever is asked would.
///
/// # Panics
///
/// Where a lock on what was read back, or on what the read failed with, has been poisoned by a
/// panic while it was held.
async fn served(
    store: Arc<Store>,
    read_back: Arc<Mutex<Option<Vec<String>>>>,
    failed: Arc<Mutex<Option<Failure>>>,
    method: Method,
) -> Response {
    if method == Method::POST {
        return match store
            .append_events(STREAM, 1, &["appended".to_owned()])
            .await
        {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
    }
    match store.events(STREAM).await {
        Ok(events) => {
            *read_back.lock().expect("what was read back") = Some(events);
            StatusCode::OK.into_response()
        }
        Err(failure) => {
            *failed.lock().expect("what the read failed with") = Some(failure);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[given(expr = "a store of events that holds an event")]
async fn a_store_of_events_that_holds_an_event(world: &mut Control) {
    let events = Arc::new(MemoryEvents::default());
    events
        .append_events(STREAM, 0, &["kept".to_owned()])
        .await
        .expect("A store in memory does not fail.");
    let store = Arc::new(EventStoreWithRefusableReads::new(Arc::clone(&events)));
    let read_back = Arc::new(Mutex::new(None));
    let failed = Arc::new(Mutex::new(None));

    let beneath = Router::new().fallback({
        let store = Arc::clone(&store);
        let read_back = Arc::clone(&read_back);
        let failed = Arc::clone(&failed);
        move |method: Method| served(store, read_back, failed, method)
    });
    // A part that waits, inside the one that marks, as the site's own are: the request is carried
    // on from it on a later turn, which is where a mark could be lost.
    let beneath = beneath.layer(from_fn(|request: Request, next: Next| async move {
        tokio::task::yield_now().await;
        next.run(request).await
    }));
    let router = register_test_control_event_store(
        mark_requests_to_the_api(beneath, store.clone()),
        TOKEN,
        store,
    );

    world.scene = Some(Scene {
        events,
        router,
        read_back,
        failed,
        answered: None,
    });
}

/// What the router answers `request` with.
///
/// # Panics
///
/// Where no store of events was made.
async fn asked(world: &mut Control, request: Request<Body>) -> StatusCode {
    world
        .scene()
        .router
        .clone()
        .oneshot(request)
        .await
        .expect("A router does not fail to answer.")
        .status()
}

/// Tells the store, through the test control, whether the API's reads are refused.
///
/// # Panics
///
/// Where no store of events was made, or the control does not answer the telling as done.
async fn told(world: &mut Control, refused: bool) {
    let request = Request::post("/__test/event-store/api-reads")
        .header(TEST_CONTROL_HEADER, TOKEN)
        .header("content-type", "application/json")
        .body(Body::from(format!(r#"{{"refused":{refused}}}"#)))
        .expect("The request could not be made.");
    assert_eq!(asked(world, request).await, StatusCode::OK);
}

/// Tells the store, through the test control, to refuse what the API reads.
///
/// # Panics
///
/// As `told` does: where no store of events was made, or the control does not answer the telling as
/// done.
#[given(expr = "the API may not read the events")]
async fn the_api_may_not_read_the_events(world: &mut Control) {
    told(world, true).await;
}

/// Tells the store, through the test control, to let the API read again.
///
/// # Panics
///
/// As `told` does: where no store of events was made, or the control does not answer the telling as
/// done.
#[given(expr = "the API may read the events again")]
async fn the_api_may_read_the_events_again(world: &mut Control) {
    told(world, false).await;
}

/// Reads the stream for a request to `address`, and keeps how the request was answered.
///
/// # Panics
///
/// Where no store of events was made, or `address` is not one a request can be made to.
#[when(expr = "the stream is read for a request to {string}")]
async fn the_stream_is_read_for_a_request_to(world: &mut Control, address: String) {
    let request = Request::get(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    let answered = asked(world, request).await;
    world.scene().answered = Some(answered);
}

/// Appends an event to the stream for a request to `address`, and keeps how the request was
/// answered.
///
/// # Panics
///
/// Where no store of events was made, or `address` is not one a request can be made to.
#[when(expr = "an event is appended for a request to {string}")]
async fn an_event_is_appended_for_a_request_to(world: &mut Control, address: String) {
    let request = Request::post(address)
        .body(Body::empty())
        .expect("The request could not be made.");
    let answered = asked(world, request).await;
    world.scene().answered = Some(answered);
}

/// Checks the guard refused the read, and nothing was read back.
///
/// # Panics
///
/// Where no store of events was made, or the request was not answered as failed, or the read failed
/// with something other than the guard's refusal or did not fail, or something was read back.
#[then(expr = "the read is refused")]
fn the_read_is_refused(world: &mut Control) {
    let scene = world.scene();
    // What the read failed with, and not only that the request failed, so that any other failure
    // of the read is not taken for the guard's.
    assert_eq!(scene.answered, Some(StatusCode::INTERNAL_SERVER_ERROR));
    let failed = scene.failed.lock().expect("what the read failed with");
    let failure = failed.as_ref().expect("The read did not fail.");
    assert!(
        failure.downcast_ref::<EventsReadByMarkedWork>().is_some(),
        "The read failed with something else: {failure}"
    );
    assert_eq!(*scene.read_back.lock().expect("what was read back"), None);
}

/// Checks the request was answered, having read back the one event kept.
///
/// # Panics
///
/// Where no store of events was made, or the request was not answered as done, or what was read
/// back is not the one event.
#[then(expr = "the request is answered with the events")]
fn the_request_is_answered_with_the_events(world: &mut Control) {
    let scene = world.scene();
    assert_eq!(scene.answered, Some(StatusCode::OK));
    assert_eq!(
        scene
            .read_back
            .lock()
            .expect("what was read back")
            .as_ref()
            .map(Vec::len),
        Some(1)
    );
}

/// Checks the request was answered as done, and the store now keeps the appended event beside the
/// first.
///
/// # Panics
///
/// Where no store of events was made, or the request was not answered as done, or the store does
/// not keep two events.
#[then(expr = "the event is kept")]
fn the_event_is_kept(world: &mut Control) {
    let scene = world.scene();
    assert_eq!(scene.answered, Some(StatusCode::NO_CONTENT));
    assert_eq!(scene.events.kept_in(STREAM), 2);
}

/// What the runner carries out of these steps: `test_control/event_store.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/test_control/event_store.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. On
                // tokio, since the part that waits hands the request back to tokio's scheduler, as
                // a request of the site's would be.
                let writer = Control::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
