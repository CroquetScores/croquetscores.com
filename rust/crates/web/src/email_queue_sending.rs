//! What sends the email queue (`email_queue_sending.feature`). An email is queued in the
//! transaction of the command it is about, and sent outside any request: every 10 seconds while the
//! server is up, the queue is sent what is due by the moment the server's clock reads.
//!
//! In the server rather than in a process of its own, which would be a second thing to deploy,
//! watch and restart; and here in the web tier because it reads the server's clock, and nothing
//! below the web tier reads one.
//!
//! `emailQueueSending.ts` starts and stops the sending with Fastify's hooks, as the server starts
//! listening and as it closes. Nothing in the Rust site listens yet (server.rs), and axum has no
//! hooks of its own to hang it on, so the sending has a start and a stop of its own: whatever
//! comes to serve the site starts it once it is listening, and stops it, and waits on the stop,
//! before it says it has stopped. A router built and sent requests in process is not up, and sends
//! nothing, as an application a TypeScript scenario injects into without listening does not.

use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use futures_util::FutureExt;
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until, timeout_at};

use crate::requested_at::{Clock, moment_of};

/// What is asked of the queue: to send whatever is due by the moment given. A trait of the web
/// tier's own rather than the Postgres queue named, since only the composition root may name it,
/// and the application's `EmailQueue` is what a command queues with, which has no business
/// sending.
#[async_trait]
pub trait QueueToSend: Send + Sync + 'static {
    /// Sends whatever is due by `at`.
    ///
    /// # Errors
    ///
    /// When the database or the mail provider could not be reached.
    async fn send_due(&self, at: ReadOnlyDate) -> Result<(), Failure>;
}

const BETWEEN_ROUNDS: Duration = Duration::from_secs(10);

// Less than the 30 seconds a host commonly allows a process to stop in, so that it is the server
// that decides to stop waiting and not the host.
const LONGEST_WAIT_TO_STOP: Duration = Duration::from_secs(20);

/// The sending, once started: what stops it.
#[derive(Debug)]
pub struct EmailQueueSending {
    stopping: Arc<Notify>,
    rounds: JoinHandle<()>,
}

/// Starts sending `queue` what is due by the moment `clock` reads, every 10 seconds from now, on
/// the runtime it is called in.
///
/// The 10 seconds are counted by tokio's time and not by `clock`, which is the wall's and can be
/// set back or forward under it; so a scenario whose runtime's time is paused counts them as it
/// moves the time on, and waits for none of them.
///
/// What it answers is kept for as long as the server is up, to stop it with. Let go of, the
/// sending goes on until the runtime ends, which ends it where it stands: so a server that forgot
/// to keep it still sends, and only stops less well.
///
/// # Panics
///
/// Where it is not called from within a Tokio runtime, as `tokio::spawn` says.
#[must_use]
pub fn start_sending(queue: Arc<dyn QueueToSend>, clock: Clock) -> EmailQueueSending {
    let stopping = Arc::new(Notify::new());
    let stopped = Arc::clone(&stopping);
    // From the moment it is started, and not from whenever the runtime gets round to the rounds.
    let mut next = Instant::now() + BETWEEN_ROUNDS;
    let rounds = tokio::spawn(async move {
        loop {
            tokio::select! {
                // Asked to stop before the next round is due, so that no round starts once the
                // server is stopping, even one that came due at the same moment. A stop asked for
                // during a round is kept until it is waited on here.
                biased;
                () = stopped.notified() => break,
                () = sleep_until(next) => {}
            }
            // Waited on here, and not set going beside the next, so that a slow mail provider
            // holds up the next round rather than piling rounds on top of it; and not cut short
            // by a stop, which waits on it instead (below).
            send_round(queue.as_ref(), &clock).await;
            // The rounds that came due while this one was going are let pass rather than kept for
            // later, so the round after a slow one starts at the next 10 seconds to come up, and
            // not the moment the slow one ends. One that came due as it ended still starts.
            next += BETWEEN_ROUNDS;
            let ended = Instant::now();
            while next < ended {
                next += BETWEEN_ROUNDS;
            }
        }
    });
    EmailQueueSending { stopping, rounds }
}

// What goes wrong in a round is logged here, and goes no further: what was due is still due, and
// the next round tries it again, where ending the rounds over it would leave nothing sent until
// the server was next started.
async fn send_round(queue: &dyn QueueToSend, clock: &Clock) {
    // A panic is caught as well as a failure, since the TypeScript site's rounds go on whatever a
    // round throws. The queue the round panicked in is asked again by the next, so a queue that
    // keeps behind a lock what a panic could leave half done would fail every round after; the
    // Postgres one keeps its connection behind tokio's locks, which a panic does not spoil, and
    // the transaction a round panicked in is rolled back as it is dropped.
    let round = AssertUnwindSafe(async { queue.send_due(moment_of(&clock())).await });
    match round.catch_unwind().await {
        Ok(Ok(())) => {}
        // The database or the mail provider could not be reached.
        Ok(Err(failure)) => {
            // Its message under `err`, where the TypeScript site's logger writes it, so that it is
            // found under the same name whichever site wrote it (log_lines.rs in the
            // infrastructure). Not its type or its stack, which a failure here does not carry.
            tracing::error!(err.message = %failure, "The email queue could not be sent.");
        }
        Err(panicked) => {
            // What a panic says is a message, written as `panic!` writes one, or nothing that
            // can be read.
            let said = panicked
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| panicked.downcast_ref::<String>().map(String::as_str))
                .unwrap_or("nothing that can be read");
            tracing::error!(
                err.message = said,
                "The email queue could not be sent: the round panicked."
            );
        }
    }
}

impl EmailQueueSending {
    /// Starts no more rounds, as soon as it is called and not only once what it answers is
    /// waited on; and answers once the round already going, if one is, has finished, or 20
    /// seconds have passed since it was called. Called on the runtime the sending was started on,
    /// whose time the 20 seconds are counted in.
    ///
    /// The round is waited on because stopping part way through one is the one way an email gets
    /// sent twice, and a deploy is the ordinary way a server stops. But not for ever: a mail
    /// provider that has stopped answering would hold the server up until the host ended it where
    /// it stood, which cuts the sending off just the same and leaves the deploy looking as though
    /// it had failed. The email being sent then may be sent again, which is the lesser harm.
    pub fn stop(self) -> impl Future<Output = ()> + Send {
        let Self {
            stopping,
            mut rounds,
        } = self;
        // Kept for the rounds if they are not waiting on it now, as they are not while a round is
        // going, so that they see it as soon as they next look.
        stopping.notify_one();
        // From the moment it is asked, and not from whenever what it answers is first waited on,
        // so that whatever else a stopping server does first is not added to the 20 seconds.
        let deadline = Instant::now() + LONGEST_WAIT_TO_STOP;
        async move {
            match timeout_at(deadline, &mut rounds).await {
                Ok(Ok(())) => {}
                // Cancelled only by the runtime ending, which is a stop of its own. A round's panic
                // is caught in the round, so the rounds end otherwise only by a mistake here.
                Ok(Err(ended)) => {
                    if ended.is_panic() {
                        tracing::error!(err.message = %ended, "The email queue's sending panicked.");
                    }
                }
                Err(_) => {
                    tracing::warn!(
                        "The server stopped while the email queue was still being sent."
                    );
                    // Cut off here rather than left to the end of the runtime, so that the round
                    // goes no further once the server has said it stopped. Aborting asks the
                    // round to stop at the next thing it waits on, and is not waited on itself:
                    // a round that never waits again would otherwise hold the server up for
                    // ever, which is what the 20 seconds are there to prevent.
                    rounds.abort();
                }
            }
        }
    }
}
