//! The world and the steps of the sessions' feature. What stands behind "a store of sessions" is
//! for the infrastructure's steps to say
//! (`specs/infrastructure/support/postgres/postgres_sessions.rs`), since the feature is written for
//! any store and these steps may name none.
use std::collections::HashMap;
use std::sync::Arc;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::sessions::Sessions;
use croquetscores_application::ports::database::transactions::Transactions;
use croquetscores_domain::accounts::account::AccountId;
use cucumber::{World, given, then, when};

use crate::opaque::{Behind, Opaque};

#[path = "../../../../domain/support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;

use lookup::Lookup;

#[path = "../../written_moments.rs"]
mod written_moments;

use written_moments::moment;

/// The world of the sessions' feature.
#[derive(Debug, Default, World)]
pub struct KeepingSessions {
    /// The store of sessions the scenario asks, once the infrastructure's steps have stood one up.
    pub sessions: Option<Opaque<Arc<dyn Sessions>>>,
    /// Where a request's transaction is begun, which every call to the store is made in, as a
    /// request being served makes it: a store may ask for the connection of the request it serves.
    pub transactions: Option<Opaque<Arc<dyn Transactions>>>,
    /// What the infrastructure's steps stood up behind the store of sessions.
    pub behind: Behind,
    /// The scenario's accounts by the names it gives them, each minted the first time it is named,
    /// and its sessions by name, each held under the id starting it answered.
    accounts: HashMap<String, AccountId>,
    ids: HashMap<String, String>,
    /// What the last reading answered, once one has been made: the account, or nobody.
    read: Lookup<AccountId>,
    /// What ending an id that is no session's came to, once it has been ended.
    ended: Option<Result<(), String>>,
}

impl KeepingSessions {
    /// The store of sessions.
    ///
    /// # Panics
    ///
    /// Where no store of sessions has been stood up.
    fn sessions(&self) -> Arc<dyn Sessions> {
        Arc::clone(
            &self
                .sessions
                .as_ref()
                .expect("There is no store of sessions.")
                .0,
        )
    }

    /// Where a request's transaction is begun.
    ///
    /// # Panics
    ///
    /// Where no store of sessions has been stood up.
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

    /// The id the session called `name` is held under.
    ///
    /// # Panics
    ///
    /// Where no session called `name` was started.
    fn session_named(&self, name: &str) -> String {
        self.ids
            .get(name)
            .unwrap_or_else(|| panic!("No session \"{name}\" was started."))
            .clone()
    }

    /// Reads the session held under `id` at the moment `written`, and keeps whom it signs in.
    ///
    /// # Panics
    ///
    /// Where no store of sessions has been stood up, `written` cannot be read as a moment, or the
    /// store fails to read the session.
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
        self.read = account.into();
    }

    /// Ends the session held under `id`, answering what ending it came to.
    ///
    /// # Panics
    ///
    /// Where no store of sessions has been stood up.
    async fn end(&self, id: &str) -> Result<(), Failure> {
        let sessions = self.sessions();
        self.transactions()
            .in_transaction(Box::pin(async { sessions.end(id).await }))
            .await
    }

    /// The account the last reading signed in, or nothing where it signed in nobody.
    ///
    /// # Panics
    ///
    /// Where no session has been read yet.
    fn last_read(&self) -> Option<&AccountId> {
        self.read.expect_looked_for("No session has been read.")
    }
}

// Starting -----------------------------------------------------------------------------------------

/// Starts a session for the account `account`, held under the name `name`.
///
/// # Panics
///
/// Where no store of sessions has been stood up, `at` cannot be read as a moment, or the store
/// fails to start the session.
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

/// Checks the two sessions are held under different ids.
///
/// # Panics
///
/// Where either session was not started, or the two are held under the same id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sessions {string} and {string} are held under different ids")]
fn held_under_different_ids(world: &mut KeepingSessions, first: String, second: String) {
    assert_ne!(world.session_named(&first), world.session_named(&second));
}

// Reading ------------------------------------------------------------------------------------------

// A session read beforehand is one that has been used, which is what its last use is.
/// Reads the session called `name` at the moment `at`.
///
/// # Panics
///
/// Where no session called `name` was started, no store of sessions has been stood up, `at`
/// cannot be read as a moment, or the store fails to read the session.
#[given(expr = "the session {string} was read at {string}")]
#[when(expr = "the session {string} is read at {string}")]
async fn session_is_read(world: &mut KeepingSessions, name: String, at: String) {
    let id = world.session_named(&name);
    world.read(&id, &at).await;
}

/// Reads the session held under `id` at the moment `at`.
///
/// # Panics
///
/// Where no store of sessions has been stood up, `at` cannot be read as a moment, or the store
/// fails to read the session.
#[when(expr = "the id {string} is read at {string}")]
async fn id_is_read(world: &mut KeepingSessions, id: String, at: String) {
    world.read(&id, &at).await;
}

/// Checks the last reading signed in the account `account`.
///
/// # Panics
///
/// Where no session has been read yet, or the last reading signed in nobody or another account.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it signs in {string}")]
fn signs_in(world: &mut KeepingSessions, account: String) {
    let expected = world.account_named(&account);
    assert_eq!(
        world.last_read(),
        Some(&expected),
        "It does not sign in {account}."
    );
}

/// Checks the last reading signed in nobody.
///
/// # Panics
///
/// Where no session has been read yet, or the last reading signed somebody in.
#[then("it signs in nobody")]
fn signs_in_nobody(world: &mut KeepingSessions) {
    assert_eq!(world.last_read(), None, "It signs somebody in.");
}

// Ending -------------------------------------------------------------------------------------------

/// Ends the session called `name`.
///
/// # Panics
///
/// Where no session called `name` was started, no store of sessions has been stood up, or the
/// store fails to end it.
#[given(expr = "the session {string} has been ended")]
async fn has_been_ended(world: &mut KeepingSessions, name: String) {
    let id = world.session_named(&name);
    world.end(&id).await.expect("ended");
}

// Whatever ending it failed with is kept rather than failing the step, so that the scenario can
// say it failed with nothing in a step of its own.
/// Ends the session held under `id`, keeping what ending it came to.
///
/// # Panics
///
/// Where no store of sessions has been stood up.
#[when(expr = "the id {string} is ended")]
async fn id_is_ended(world: &mut KeepingSessions, id: String) {
    let ended: Result<(), Failure> = world.end(&id).await;
    world.ended = Some(ended.map_err(|failure| failure.to_string()));
}

/// Checks ending the id came to nothing refused.
///
/// # Panics
///
/// Where nothing has been ended yet, or ending it failed.
#[then("ending it was not refused")]
fn not_refused(world: &mut KeepingSessions) {
    let ended = world.ended.as_ref().expect("Nothing has been ended.");
    assert_eq!(ended, &Ok(()));
}

/// Ends every session of the account `account`.
///
/// # Panics
///
/// Where no store of sessions has been stood up, or the store fails to end them.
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
