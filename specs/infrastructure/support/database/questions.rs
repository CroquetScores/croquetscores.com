//! Counting the questions something asks of the database, for the scenarios that hold how many a
//! page takes: a page that asks a few for each of a tournament's competitions is quick where a
//! scenario looks at it and slow where the largest leagues do. Included by the runners of the
//! infrastructure's features and of the application's over Postgres.
//!
//! Counted from what the database driver logs, which is an event for each statement it carries out.
//! Postgres counts how often a table is looked in and not how often it is asked, and one question
//! about many competitions may look in a table once for each.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tracing::instrument::WithSubscriber as _;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt as _};

/// Where the database driver logs each statement it carries out.
const STATEMENTS: &str = "sqlx::query";

/// What counts each statement the database driver logs.
struct Counting(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for Counting {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        if event.metadata().target() == STATEMENTS {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// What `asking` answers, and how many questions it asked of the database.
///
/// Scenarios run beside one another on the same threads, so what is logged is listened to only
/// while `asking` itself is being carried out, and another scenario's questions are not counted.
/// Nor are those of a task `asking` starts and leaves running, which nothing counted here does.
pub async fn counted<T>(asking: impl Future<Output = T>) -> (T, usize) {
    let asked = Arc::new(AtomicUsize::new(0));
    let listening = tracing_subscriber::registry().with(Counting(Arc::clone(&asked)));
    let answered = asking.with_subscriber(listening).await;
    (answered, asked.load(Ordering::Relaxed))
}
