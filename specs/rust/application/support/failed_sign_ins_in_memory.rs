// What stands behind "a record of failed sign ins" until the port has a record of its own: a
// stand-in kept in memory, doing what the TypeScript site's Postgres record does, so that the
// feature has something to hold to it. When the port's own record is written, a runner in the
// infrastructure's crate puts it behind the same words, and the feature is held to that instead.
use std::future::poll_fn;
use std::sync::Arc;
use std::task::Poll;

use async_trait::async_trait;
use croquetscores_application::failed_sign_ins::{FailedSignIns, MostAnHour, SignInAttempt};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::given;
use futures::lock::Mutex;

use crate::counting_sign_ins::Counting;
use crate::opaque::Opaque;

const AN_HOUR: i64 = 60 * 60 * 1000;

struct Written {
    id: String,
    email_address: String,
    ip_address: String,
    at: ReadOnlyDate,
}

#[derive(Default)]
struct InMemory {
    // Counted and written under the one lock, as Postgres counts and writes under its two, so that
    // attempts made at once are counted one after another.
    kept: Mutex<(u64, Vec<Written>)>,
}

// Gives way once, as Postgres gives way between counting and writing while the query goes to it
// and back. Without it nothing could come between the two, and attempts made at once would be
// counted one after another with or without the lock, so the scenario about them could not fail.
async fn give_way() {
    let mut given = false;
    poll_fn(|context| {
        if given {
            Poll::Ready(())
        } else {
            given = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await;
}

#[async_trait]
impl FailedSignIns for InMemory {
    async fn attempt(
        &self,
        email_address: &str,
        ip_address: &str,
        at: ReadOnlyDate,
        most_an_hour: MostAnHour,
    ) -> Result<SignInAttempt, Failure> {
        let mut kept = self.kept.lock().await;
        let (made, written) = &mut *kept;
        let since = at.to_millis() - AN_HOUR;
        let recent = || written.iter().filter(|each| each.at.to_millis() > since);
        let by_email_address = recent()
            .filter(|each| each.email_address == email_address)
            .count();
        let by_ip_address = recent()
            .filter(|each| each.ip_address == ip_address)
            .count();
        if by_email_address >= most_an_hour.by_email_address as usize
            || by_ip_address >= most_an_hour.by_ip_address as usize
        {
            return Ok(SignInAttempt::Held);
        }
        give_way().await;
        *made += 1;
        let id = made.to_string();
        written.push(Written {
            id: id.clone(),
            email_address: email_address.to_owned(),
            ip_address: ip_address.to_owned(),
            at,
        });
        Ok(SignInAttempt::Written(id))
    }

    async fn it_worked(&self, written: &str) -> Result<(), Failure> {
        self.kept.lock().await.1.retain(|each| each.id != written);
        Ok(())
    }
}

#[given(expr = "a record of failed sign ins")]
fn a_record(world: &mut Counting) {
    world.failed_sign_ins = Some(Opaque(Arc::new(InMemory::default())));
}
