//! What is put around what the parts of the application are given, so that a scenario can have
//! a store refuse, two requests be held at once, or what is looked up be watched.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::event_store::EventStore;
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::accounts::accounts_by_address::{
    FindsAccountByAddress, FindsConfirmedAccountByAddress,
};
use croquetscores_application::operations::accounts::sign_in_with_google::AccountsByGoogleAccount;
use croquetscores_application::operations::tournaments::manager_note_operations::{
    ManagerNoteHeading, ManagerNoteRead, TournamentManagerNotes,
};
use croquetscores_application::operations::tournaments::tournament_for_readers::{
    CommentaryChanged, CommentaryListed, CommentaryRead, TournamentCommentaries,
};
use croquetscores_application::password_hasher::{PasswordCheck, PasswordHasher};
use croquetscores_application::projecting_event_store::ProjectingEventStore;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::commentary::{CommentariesTaken, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::imported_password_hasher::ImportedPasswordHasher;

use crate::accounts::{GoogleFinding, Pairing, WhileChecking, done_meanwhile, wait_for_the_other};
use crate::kept_accounts::Store;

/// The store the accounts are kept in, which fails every append once the scenario says recording
/// the account will, so that what is kept with the account can be seen to go with it.
pub(super) struct Refusing {
    pub(super) store: Arc<ProjectingEventStore<Store>>,
    pub(super) refusing: Arc<AtomicBool>,
}

#[async_trait]
impl EventStore for Refusing {
    type Event = Event;

    /// Appends `events` to the stream, which must be at `expected_version`, unless the scenario has
    /// said recording the account fails.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        if self.refusing.load(Ordering::Relaxed) {
            return Err("Recording the account failed.".into());
        }
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    /// Every event in the stream, in the order it was appended.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        self.store.events(stream).await
    }
}

/// The accounts confirming and setting a new password keep, whose loads are taken in pairs once the
/// scenario says so.
pub(super) struct Paired {
    pub(super) store: Arc<ProjectingEventStore<Store>>,
    pub(super) pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}

#[async_trait]
impl EventStore for Paired {
    type Event = Event;

    /// Appends `events` to the stream, which must be at `expected_version`.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over, as the
    /// projecting store's Postgres store says.
    async fn append_events(
        &self,
        stream: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), Failure> {
        self.store
            .append_events(stream, expected_version, events)
            .await
    }

    /// Every event in the stream, in the order it was appended, the load waiting for the other of a
    /// pair where the scenario has said loads are paired.
    ///
    /// # Panics
    ///
    /// Where a lock on the pairing has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn events(&self, stream: &str) -> Result<Vec<Event>, Failure> {
        let pairing = self.pairing.lock().expect("the pairing").clone();
        if let Some(pairing) = pairing
            && pairing
                .left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                    left.checked_sub(1)
                })
                .is_ok()
        {
            wait_for_the_other(&pairing.barrier).await?;
        }
        self.store.events(stream).await
    }
}

/// The commentaries' read model, held just after it says what the tournament's commentaries have
/// taken, until whatever is asked at once has been told too, once the scenario says two are. Where
/// nothing is asked at once nothing is held, and one that cannot be told until the other is done,
/// since asking takes a lock of the tournament's, goes on alone after a moment, as it would had
/// nothing held it.
pub(super) struct HeldAtOnce {
    pub(super) read_model:
        Arc<croquetscores_infrastructure::commentaries_by_tournament::CommentariesByTournament>,
    pub(super) holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

#[async_trait]
impl TournamentCommentaries for HeldAtOnce {
    /// The titles and slugs the tournament's commentaries have taken, held until whatever is asked
    /// at once has been told too.
    ///
    /// # Panics
    ///
    /// Where a lock on the holding has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn taken(
        &self,
        tournament: &TournamentId,
        except: Option<&CommentaryId>,
    ) -> Result<CommentariesTaken, Failure> {
        let taken = self.read_model.taken(tournament, except).await?;
        let barrier = self.holding.lock().expect("the holding").clone();
        if let Some(barrier) = barrier {
            // A timeout is the expected end for the request that waits on the tournament's lock,
            // which the other holds until it is kept: it goes on alone, as it would had nothing
            // held it.
            let _ =
                tokio::time::timeout(std::time::Duration::from_millis(250), barrier.wait()).await;
        }
        Ok(taken)
    }

    /// Each commentary of `tournament` with when it last changed, the most recently started first,
    /// its writer not forgotten.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<CommentaryChanged>, Failure> {
        self.read_model.of(tournament).await
    }

    /// The tournament's commentaries, the most recently started first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn listed(&self, tournament: &TournamentId) -> Result<Vec<CommentaryListed>, Failure> {
        self.read_model.listed(tournament).await
    }

    /// The commentary of `tournament` found at `slug`, with its comments, or nothing where no
    /// commentary of it has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<CommentaryRead>, Failure> {
        self.read_model.read(tournament, slug).await
    }
}

/// The manager notes' read model, held just after it says which slugs the tournament's notes have
/// taken, as the commentaries' is: until whatever is asked at once has been told too, once the
/// scenario says two are.
pub(super) struct NotesHeldAtOnce {
    pub(super) read_model:
        Arc<croquetscores_infrastructure::manager_notes_by_tournament::ManagerNotesByTournament>,
    pub(super) holding: Arc<Mutex<Option<Arc<tokio::sync::Barrier>>>>,
}

#[async_trait]
impl TournamentManagerNotes for NotesHeldAtOnce {
    /// The notes of `tournament` not deleted, the most recently written first.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn of(&self, tournament: &TournamentId) -> Result<Vec<ManagerNoteHeading>, Failure> {
        self.read_model.of(tournament).await
    }

    /// Every slug the notes of `tournament` have, deleted or not, held until whatever is asked at
    /// once has been told too.
    ///
    /// # Panics
    ///
    /// Where a lock on the holding has been poisoned by a panic while it was held. Never otherwise
    /// in practice: a request being served holds its transaction until it is over.
    async fn slugs_taken_in(&self, tournament: &TournamentId) -> Result<Vec<String>, Failure> {
        let taken = self.read_model.slugs_taken_in(tournament).await?;
        let barrier = self.holding.lock().expect("the holding").clone();
        if let Some(barrier) = barrier {
            // A timeout is the expected end for the request that waits on the tournament's lock,
            // which the other holds until it is kept: it goes on alone, as it would had nothing
            // held it.
            let _ =
                tokio::time::timeout(std::time::Duration::from_millis(250), barrier.wait()).await;
        }
        Ok(taken)
    }

    /// The note of `tournament` found at `slug`, with what it says, or nothing where no note of it
    /// not deleted has the slug.
    ///
    /// # Panics
    ///
    /// Never in practice: a request being served holds its transaction until it is over.
    async fn read(
        &self,
        tournament: &TournamentId,
        slug: &str,
    ) -> Result<Option<ManagerNoteRead>, Failure> {
        self.read_model.read(tournament, slug).await
    }
}

/// The application's hasher, which does what the scenario said is to be done while a password is
/// checked before it checks it: in a task of its own, since what is done is kept in a request of
/// its own, and the signing in it happens during is still underway on this one.
pub(super) struct Interrupting {
    pub(super) hasher: Arc<ImportedPasswordHasher>,
    pub(super) while_checking: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl PasswordHasher for Interrupting {
    async fn hash(&self, password: &str) -> Result<String, Failure> {
        self.hasher.hash(password).await
    }

    /// Whether `password` is the one `hash` was made from, once what the scenario said is done
    /// meanwhile is done.
    ///
    /// # Panics
    ///
    /// Where a lock on what is done has been poisoned by a panic while it was held.
    async fn check(&self, password: &str, hash: Option<&str>) -> Result<PasswordCheck, Failure> {
        let done = self.while_checking.lock().expect("what is done").take();
        if let Some(done) = done {
            done_meanwhile(done).await?;
        }
        self.hasher.check(password, hash).await
    }
}

/// The accounts found by their Google account, doing what the scenario said the next finding does
/// besides: in a task of its own, since what is done is kept in a request of its own, and the
/// signing in it happens during is still underway on this one.
pub(super) struct WatchedGoogle {
    pub(super) read_model:
        Arc<croquetscores_infrastructure::accounts_by_google_account::AccountsByGoogleAccount>,
    pub(super) next: Arc<Mutex<Option<GoogleFinding>>>,
}

#[async_trait]
impl AccountsByGoogleAccount for WatchedGoogle {
    /// The account the Google account `subject` is linked to, where it is linked to one, doing what
    /// the scenario said the next finding does besides.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find(&self, subject: &str) -> Result<Option<AccountId>, Failure> {
        let next = self.next.lock().expect("what the next does").take();
        match next {
            Some(GoogleFinding::TooEarly) => Ok(None),
            Some(GoogleFinding::ThenMeanwhile(done)) => {
                let found = self.read_model.find(subject).await?;
                done_meanwhile(done).await?;
                Ok(found)
            }
            None => self.read_model.find(subject).await,
        }
    }
}

/// The accounts found by their address, doing what the scenario said the next finding does to the
/// account once it is found.
pub(super) struct WatchedAddress {
    pub(super) read_model: Arc<AccountsByEmailAddress>,
    pub(super) next: Arc<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl FindsAccountByAddress for WatchedAddress {
    /// The account `address` belongs to, where it has one, doing what the scenario said the next
    /// finding does to it once it is found.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        let found = self.read_model.find(address).await?;
        let next = self.next.lock().expect("what the next does").take();
        if let Some(done) = next {
            done_meanwhile(done).await?;
        }
        Ok(found)
    }
}

#[async_trait]
impl FindsConfirmedAccountByAddress for WatchedAddress {
    /// The account `address` belongs to, where it is confirmed and not forgotten, doing what the
    /// scenario said the next finding does to it once it is found.
    ///
    /// # Panics
    ///
    /// Where a lock on what the next finding does has been poisoned by a panic while it was held.
    /// Never otherwise in practice: a request being served holds its transaction until it is over.
    async fn find_confirmed(&self, address: &EmailAddress) -> Result<Option<AccountId>, Failure> {
        let found = self.read_model.find_confirmed(address).await?;
        let next = self.next.lock().expect("what the next does").take();
        if let Some(done) = next {
            done_meanwhile(done).await?;
        }
        Ok(found)
    }
}
