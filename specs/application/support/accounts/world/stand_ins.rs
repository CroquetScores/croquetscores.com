//! The world of the application's features about accounts and tournaments, in
//! `support/accounts.rs`: what stands in for the breached passwords check and for Google, what
//! makes two requests meet, and what the steps of the settings, building and confirming keep.

use std::fmt;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;

use crate::opaque::Opaque;

/// A breached password check that knows what the scenario tells it, and remembers what it was
/// asked, for confirming's scenarios. Of its own rather than Have I Been Pwned's fake: what is
/// asked of the service is specified with the service, and what confirming's scenarios ask is only
/// whether it was asked and about what.
#[derive(Debug, Default)]
pub struct KnownBreaches {
    /// The passwords the scenario says are breached.
    pub known: Mutex<Vec<String>>,
    /// Every password it was asked about, in the order it was asked.
    pub asked: Mutex<Vec<String>>,
    /// Where the scenario says so, what every asking waits at until the others have asked, so that
    /// confirmations sent at once have all read before any of them writes.
    pub held: Mutex<Option<Arc<tokio::sync::Barrier>>>,
    /// Where the scenario says so, what is done to an account, in a request of its own, while the
    /// next password is asked about.
    pub meanwhile: Opaque<Mutex<Option<WhileChecking>>>,
}

#[async_trait]
impl BreachedPasswords for KnownBreaches {
    /// Whether `password` is one the scenario says is breached, once it has waited for the others
    /// and had done what the scenario says is done meanwhile.
    ///
    /// # Panics
    ///
    /// Where a lock on what it was asked, what holds it, what is done meanwhile or what it knows
    /// has been poisoned by a panic while it was held.
    async fn is_breached(&self, password: &str) -> Result<bool, Failure> {
        self.asked
            .lock()
            .expect("what it was asked")
            .push(password.to_owned());
        let held = self.held.lock().expect("what holds it").clone();
        if let Some(held) = held {
            wait_for_the_other(&held).await?;
        }
        let meanwhile = self.meanwhile.0.lock().expect("what is done").take();
        if let Some(done) = meanwhile {
            done_meanwhile(done).await?;
        }
        Ok(self
            .known
            .lock()
            .expect("what it knows")
            .iter()
            .any(|known| known == password))
    }
}

/// Waits at `barrier` until the other has come to it, or fails where it has not in ten seconds, so
/// that a scenario whose other half never comes fails rather than hanging.
pub async fn wait_for_the_other(barrier: &tokio::sync::Barrier) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), barrier.wait())
        .await
        .map(|_| ())
        .map_err(|_| "The other never came.".into())
}

/// The first loads of the account confirming makes, taken in pairs, so that two confirmations sent
/// at once have both read the account before either goes on, in the reading and again in the
/// writing. Only the first four: a load after those, judging the link again, has no other to wait
/// for.
#[derive(Debug)]
pub struct Pairing {
    pub barrier: tokio::sync::Barrier,
    pub left: std::sync::atomic::AtomicUsize,
}

/// What Google says about the reader, as the scenario has told it.
#[derive(Debug, Default, Clone)]
pub struct Google {
    pub subject: String,
    pub email_address: String,
    pub verified: bool,
    pub name: Option<String>,
}

/// What the next finding of a Google account does besides finding it.
pub enum GoogleFinding {
    /// Finds nothing, as a finding that looked before another signing in had linked it would.
    TooEarly,
    /// Finds the account, then has this done to it before the signing in goes on.
    ThenMeanwhile(WhileChecking),
}

impl fmt::Debug for GoogleFinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TooEarly => "TooEarly",
            Self::ThenMeanwhile(_) => "ThenMeanwhile",
        })
    }
}

/// Something done to an account while a password is checked, in a request of its own.
pub type WhileChecking = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>>;

/// Does `done` in a task of its own and waits for it, but no more than ten seconds. What it does
/// may wait on a lock the request it is done during holds, while that request waits for it, and
/// nothing would ever end that: so a scenario fails rather than hangs.
pub async fn done_meanwhile(done: WhileChecking) -> Result<(), Failure> {
    tokio::time::timeout(std::time::Duration::from_secs(10), tokio::spawn(done))
        .await
        .map_err(|_| "What was done meanwhile waited on the request it was done during.")?
        .map_err(|failure| format!("What was done meanwhile failed: {failure}"))?;
    Ok(())
}

/// A setting of a new password, as it was sent, so that the same setting can be sent again.
#[derive(Debug, Clone)]
pub struct Setting {
    pub request_id: String,
    pub link: String,
    pub password: String,
    pub confirmation: String,
}

/// The passwords a change of password is given.
#[derive(Debug, Default, Clone)]
pub struct Changing {
    pub current: Option<String>,
    pub new: Option<String>,
    pub confirmed: Option<String>,
}

/// A confirmation a scenario is building, before it is submitted. The request id is minted once, so
/// that submitting the same confirmation again submits the same id, which is the whole of what
/// "again" means.
#[derive(Debug, Clone)]
pub struct Building {
    pub request_id: String,
    pub link: String,
    pub name: String,
    pub password: String,
    pub password_confirmation: String,
}

/// Confirming's, in `support/accounts/registering/confirming.rs`: the address whose emails "that
/// email" means, the link the scenario has hold of, the confirmation it is building, how each
/// submission was answered, and what each asking what a link is worth answered, a link to confirm
/// and a link to set a new password apart.
#[derive(Debug, Default)]
pub struct Confirmations {
    pub address_in_hand: Option<String>,
    pub link_in_hand: Option<String>,
    pub building: Option<Building>,
    pub built: Vec<Building>,
    pub outcomes: Vec<Option<String>>,
    pub worths: Vec<String>,
    /// What asking what a link to set a new password is worth answered, as codes, kept apart from
    /// confirming's so that a scenario asking both cannot compare one with the other.
    pub set_new_password_worths: Vec<String>,
    // The askings', in support/accounts/registering/sending_again.rs and beside it: the account
    // taken hold of before it was forgotten, since it is no longer found by its address after; the
    // website an asking is from; and the last asking, its request id and what it asked about, an
    // account or an address, for the asking sent again.
    pub held: Option<String>,
    pub asking_from: Option<String>,
    pub asking: Option<(String, String)>,
    /// What the next finding of an account by its address does to it once it is found.
    pub address_finding: Opaque<Arc<Mutex<Option<WhileChecking>>>>,
    pub pairing: Arc<Mutex<Option<Arc<Pairing>>>>,
}
