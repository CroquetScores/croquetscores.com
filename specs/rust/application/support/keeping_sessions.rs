// The world and the steps of the sessions' feature. What stands behind "a store of sessions" is for
// the infrastructure's steps to say (specs/rust/infrastructure/support/postgres_sessions.rs), since
// the feature is written for any store and these steps may name none.
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::failure::Failure;
use croquetscores_application::sessions::Sessions;
use croquetscores_application::transactions::Transactions;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

#[derive(Debug, Default, World)]
pub struct KeepingSessions {
    pub sessions: Option<Opaque<Arc<dyn Sessions>>>,
    // Where a request's transaction is begun, which every call to the store is made in, as a
    // request being served makes it: a store may ask for the connection of the request it serves.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    pub behind: Behind,
    // The scenario's accounts by the names it gives them, each minted the first time it is named,
    // and its sessions by name, each held under the id starting it answered.
    accounts: HashMap<String, AccountId>,
    ids: HashMap<String, String>,
    // What the last reading answered, once one has been made: the account, or nobody.
    read: Option<Option<AccountId>>,
    // What ending an id that is no session's came to, once it has been ended.
    ended: Option<Result<(), String>>,
}

impl KeepingSessions {
    fn sessions(&self) -> Arc<dyn Sessions> {
        Arc::clone(
            &self
                .sessions
                .as_ref()
                .expect("There is no store of sessions.")
                .0,
        )
    }

    fn transactions(&self) -> Arc<dyn Transactions> {
        Arc::clone(
            &self
                .transactions
                .as_ref()
                .expect("There is no store of sessions.")
                .0,
        )
    }

    fn account_named(&mut self, name: &str) -> AccountId {
        self.accounts
            .entry(name.to_owned())
            .or_insert_with(AccountId::mint)
            .clone()
    }

    fn session_named(&self, name: &str) -> String {
        self.ids
            .get(name)
            .unwrap_or_else(|| panic!("No session \"{name}\" was started."))
            .clone()
    }

    async fn read(&mut self, id: &str, written: &str) {
        let sessions = self.sessions();
        let mut account = None;
        self.transactions()
            .in_transaction(Box::pin(async {
                account = sessions.reader_of(id, moment(written)).await?;
                Ok(())
            }))
            .await
            .expect("read");
        self.read = Some(account);
    }

    async fn end(&self, id: &str) -> Result<(), Failure> {
        let sessions = self.sessions();
        self.transactions()
            .in_transaction(Box::pin(async { sessions.end(id).await }))
            .await
    }

    fn last_read(&self) -> Option<&AccountId> {
        self.read
            .as_ref()
            .expect("No session has been read.")
            .as_ref()
    }
}

// The features write a moment as the old site's tests do, without the milliseconds.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

// Starting -----------------------------------------------------------------------------------------

#[given(expr = "{string} has a session {string} started at {string}")]
async fn has_a_session(world: &mut KeepingSessions, account: String, name: String, at: String) {
    let account = world.account_named(&account);
    let sessions = world.sessions();
    let mut id = String::new();
    world
        .transactions()
        .in_transaction(Box::pin(async {
            id = sessions.start(&account, moment(&at)).await?;
            Ok(())
        }))
        .await
        .expect("started");
    world.ids.insert(name, id);
}

#[then(expr = "the sessions {string} and {string} are held under different ids")]
fn held_under_different_ids(world: &mut KeepingSessions, first: String, second: String) {
    assert_ne!(world.session_named(&first), world.session_named(&second));
}

// Reading ------------------------------------------------------------------------------------------

// A session read beforehand is one that has been used, which is what its last use is.
#[given(expr = "the session {string} was read at {string}")]
#[when(expr = "the session {string} is read at {string}")]
async fn session_is_read(world: &mut KeepingSessions, name: String, at: String) {
    let id = world.session_named(&name);
    world.read(&id, &at).await;
}

#[when(expr = "the id {string} is read at {string}")]
async fn id_is_read(world: &mut KeepingSessions, id: String, at: String) {
    world.read(&id, &at).await;
}

#[then(expr = "it signs in {string}")]
fn signs_in(world: &mut KeepingSessions, account: String) {
    let expected = world.account_named(&account);
    assert_eq!(
        world.last_read(),
        Some(&expected),
        "It does not sign in {account}."
    );
}

#[then("it signs in nobody")]
fn signs_in_nobody(world: &mut KeepingSessions) {
    assert_eq!(world.last_read(), None, "It signs somebody in.");
}

// Ending -------------------------------------------------------------------------------------------

#[given(expr = "the session {string} has been ended")]
async fn has_been_ended(world: &mut KeepingSessions, name: String) {
    let id = world.session_named(&name);
    world.end(&id).await.expect("ended");
}

// Whatever ending it failed with is kept rather than failing the step, so that the scenario can
// say it failed with nothing in a step of its own.
#[when(expr = "the id {string} is ended")]
async fn id_is_ended(world: &mut KeepingSessions, id: String) {
    let ended: Result<(), Failure> = world.end(&id).await;
    world.ended = Some(ended.map_err(|failure| failure.to_string()));
}

#[then("ending it was not refused")]
fn not_refused(world: &mut KeepingSessions) {
    let ended = world.ended.as_ref().expect("Nothing has been ended.");
    assert_eq!(ended, &Ok(()));
}

#[given(expr = "every session of {string} has been ended")]
async fn every_session_ended(world: &mut KeepingSessions, account: String) {
    let account = world.account_named(&account);
    let sessions = world.sessions();
    world
        .transactions()
        .in_transaction(Box::pin(async {
            sessions.end_every_one_for(&account).await
        }))
        .await
        .expect("ended");
}
