// The steps of email_queue_sending.feature, carried out against the sending itself, with a queue
// that records what it was asked to send and when in place of Postgres and a mail provider. Not a
// harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
// (AI.md section 1).
//
// Each scenario has a runtime of its own, whose time stands still until a step moves it on, so
// that 40 seconds pass without being waited for, and one scenario's seconds are not another's.
// The TypeScript steps call the sending's timers by hand a second at a time; tokio counts the
// seconds itself here, as it will on the server, so the steps move its time and nothing more.
// Not everything the clock offers is asked for here: the scenarios set what it reads, and no zone.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_web::email_queue_sending::{EmailQueueSending, QueueToSend, start_sending};
use croquetscores_web::requested_at::Clock;
use cucumber::{World, given, then, when};
use scenario_clock::ScenarioClock;
use tokio::runtime::Runtime;

// What happened, in the order it did, for whatever asserts an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Happening {
    ARoundFinished,
    TheServerStopped,
}

// A queue that records what it was asked to send and when, and takes as long over it as the
// scenario says, in the scenario's time.
#[derive(Debug, Default)]
struct Recording {
    // The moment each round was asked to send what was due by.
    sent_at: Mutex<Vec<ReadOnlyDate>>,
    takes: Mutex<Duration>,
    fails: Mutex<bool>,
    panics: Mutex<bool>,
    happened: Mutex<Vec<Happening>>,
}

impl Recording {
    fn happened(&self, happening: Happening) {
        self.happened.lock().expect("what happened").push(happening);
    }
}

#[async_trait]
impl QueueToSend for Recording {
    async fn send_due(&self, at: ReadOnlyDate) -> Result<(), Failure> {
        self.sent_at.lock().expect("the moments").push(at);
        let takes = *self.takes.lock().expect("how long sending takes");
        if !takes.is_zero() {
            tokio::time::sleep(takes).await;
        }
        if *self.panics.lock().expect("whether sending panics") {
            panic!("The queue could not be sent.");
        }
        self.happened(Happening::ARoundFinished);
        if *self.fails.lock().expect("whether sending fails") {
            return Err("The queue could not be sent.".into());
        }
        Ok(())
    }
}

#[derive(Debug, World)]
struct Sending {
    clock: ScenarioClock,
    queue: Arc<Recording>,
    // Dropped with the scenario, which ends whatever was still going on it, so that a scenario
    // which never asked its server to stop leaves nothing running.
    runtime: Runtime,
    started: Option<EmailQueueSending>,
}

impl Default for Sending {
    fn default() -> Self {
        Self {
            clock: ScenarioClock::default(),
            queue: Arc::default(),
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .start_paused(true)
                .build()
                .expect("a runtime for the scenario"),
            started: None,
        }
    }
}

// The server's clock as the scenario set it, moved on by however much of the runtime's time has
// passed since the sending was started: the clock is the wall's and the runtime's time is what
// passes, and on a machine both move together.
fn moving_with_the_runtime(set: Clock) -> Clock {
    let from = tokio::time::Instant::now();
    Arc::new(move || {
        set()
            .checked_add(from.elapsed())
            .expect("a moment the clock can read")
    })
}

#[given(expr = "the server's clock reads {string}")]
fn the_servers_clock_reads(world: &mut Sending, moment: String) {
    world.clock.reads(&moment);
}

#[given("a queue that records its sending")]
fn a_queue_that_records_its_sending(world: &mut Sending) {
    world.queue = Arc::default();
}

#[given(expr = "sending takes {int} seconds")]
fn sending_takes(world: &mut Sending, seconds: u64) {
    *world.queue.takes.lock().expect("how long sending takes") = Duration::from_secs(seconds);
}

#[given("sending the queue will fail")]
fn sending_the_queue_will_fail(world: &mut Sending) {
    *world.queue.fails.lock().expect("whether sending fails") = true;
}

#[given("sending the queue will panic")]
fn sending_the_queue_will_panic(world: &mut Sending) {
    *world.queue.panics.lock().expect("whether sending panics") = true;
}

#[given("the server is started")]
fn the_server_is_started(world: &mut Sending) {
    let queue: Arc<dyn QueueToSend> = world.queue.clone();
    let clock = world.clock.clock();
    let started = world
        .runtime
        .block_on(async { start_sending(queue, moving_with_the_runtime(clock)) });
    world.started = Some(started);
}

// The time moved on all at once, which the runtime does a timer at a time, letting everything due
// at each moment happen before it moves to the next. And then a millisecond more, which the
// runtime moves only once nothing is left to do: so whatever came due as the seconds were up, a
// round that ended as the 10 seconds came up or a server that stopped, has happened before the
// step is over, and not after it.
#[given(expr = "{int} seconds pass")]
#[when(expr = "{int} seconds pass")]
fn seconds_pass(world: &mut Sending, seconds: u64) {
    world.runtime.block_on(async {
        tokio::time::sleep(Duration::from_secs(seconds)).await;
        tokio::time::sleep(Duration::from_millis(1)).await;
    });
}

// Asked, and not waited for: a server with a round going has not stopped until the round's time is
// up, and only the scenario's next step moves the time.
#[when("the server is asked to stop")]
fn the_server_is_asked_to_stop(world: &mut Sending) {
    let started = world.started.take().expect("The server was never started.");
    let queue = Arc::clone(&world.queue);
    // On the scenario's runtime, whose time the 20 seconds are counted in.
    let stopping = {
        let _on = world.runtime.enter();
        started.stop()
    };
    world.runtime.spawn(async move {
        stopping.await;
        queue.happened(Happening::TheServerStopped);
    });
}

#[then(regex = r"^the queue has been sent (\d+) times?$")]
fn the_queue_has_been_sent(world: &mut Sending, times: usize) {
    assert_eq!(
        world.queue.sent_at.lock().expect("the moments").len(),
        times
    );
}

#[then(expr = "the queue was last sent at {string}")]
fn the_queue_was_last_sent_at(world: &mut Sending, moment: String) {
    let at: jiff::Timestamp = moment
        .parse()
        .unwrap_or_else(|_| panic!("{moment} is not a moment."));
    let expected = ReadOnlyDate::from_millis(at.as_millisecond()).expect("a moment of the site's");
    assert_eq!(
        world.queue.sent_at.lock().expect("the moments").last(),
        Some(&expected)
    );
}

#[then("the server has stopped")]
fn the_server_has_stopped(world: &mut Sending) {
    let happened = world.queue.happened.lock().expect("what happened");
    assert!(happened.contains(&Happening::TheServerStopped));
}

#[then("the server has not stopped")]
fn the_server_has_not_stopped(world: &mut Sending) {
    let happened = world.queue.happened.lock().expect("what happened");
    assert!(!happened.contains(&Happening::TheServerStopped));
}

#[then("the round being sent finished before the server stopped")]
fn the_round_finished_before_the_server_stopped(world: &mut Sending) {
    let happened = world.queue.happened.lock().expect("what happened");
    assert_eq!(
        happened[happened.len().saturating_sub(2)..],
        [Happening::ARoundFinished, Happening::TheServerStopped]
    );
}

#[then("the round being sent did not finish")]
fn the_round_being_sent_did_not_finish(world: &mut Sending) {
    let happened = world.queue.happened.lock().expect("what happened");
    assert!(!happened.contains(&Happening::ARoundFinished));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Not on a runtime of
    // tokio's, since each scenario brings its own.
    futures::executor::block_on(Sending::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/email_queue_sending.feature"
    )));
}
