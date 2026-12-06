// What stands behind "a store of sessions" while the Rust port keeps them nowhere else: a stand-in
// kept in memory, answering as the site's own store in Postgres answers, so that the feature says
// what is wanted of whichever store is put behind it next. It keeps each id as it is, where a real
// store keeps only a hash of it (the trait says why): nothing outside a scenario ever holds what a
// stand-in keeps, so there is nobody to keep it from, and it is no pattern for a store that has.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::sessions::Sessions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::given;

use crate::keeping_sessions::KeepingSessions;
use crate::opaque::Opaque;

const LASTS_MILLISECONDS: i64 = 90 * 24 * 60 * 60 * 1000;
const WRITE_LAST_USE_EVERY_MILLISECONDS: i64 = 60 * 60 * 1000;

struct Kept {
    account: AccountId,
    last_used: i64,
}

// The ids are counted rather than drawn at random: nobody is guessing at a stand-in's, and a
// counter answers two starts with two ids as surely as randomness does.
#[derive(Default)]
struct InMemory {
    started: Mutex<(u64, HashMap<String, Kept>)>,
}

#[async_trait]
impl Sessions for InMemory {
    async fn start(&self, account: &AccountId, at: ReadOnlyDate) -> Result<String, Failure> {
        let mut started = self.started.lock().expect("not poisoned");
        started.0 += 1;
        let id = format!("session-{}", started.0);
        started.1.insert(
            id.clone(),
            Kept {
                account: account.clone(),
                last_used: at.to_millis(),
            },
        );
        Ok(id)
    }

    async fn reader_of(&self, id: &str, at: ReadOnlyDate) -> Result<Option<AccountId>, Failure> {
        let mut started = self.started.lock().expect("not poisoned");
        let now = at.to_millis();
        let Some(kept) = started.1.get_mut(id) else {
            return Ok(None);
        };
        if now - kept.last_used >= LASTS_MILLISECONDS {
            return Ok(None);
        }
        if now - kept.last_used >= WRITE_LAST_USE_EVERY_MILLISECONDS {
            kept.last_used = now;
        }
        Ok(Some(kept.account.clone()))
    }

    async fn end(&self, id: &str) -> Result<(), Failure> {
        self.started.lock().expect("not poisoned").1.remove(id);
        Ok(())
    }

    async fn end_every_one_for(&self, account: &AccountId) -> Result<(), Failure> {
        self.started
            .lock()
            .expect("not poisoned")
            .1
            .retain(|_, kept| &kept.account != account);
        Ok(())
    }
}

#[given("a store of sessions")]
fn a_store_of_sessions(world: &mut KeepingSessions) {
    world.sessions = Some(Opaque(Arc::new(InMemory::default())));
}
