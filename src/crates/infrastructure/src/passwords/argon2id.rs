//! Argon2id, at no less than the cost currently recommended for passwords: 19 MiB of memory, 2
//! passes and 1 lane. Each guess costs an attacker that much, and a reader signing in waits a moment
//! rather than a while.
//!
//! This hashes and checks whatever it is given, exactly as given. What a password is before it gets
//! here, its accents taken one way, is for whoever calls it. Hashing takes long enough on purpose to
//! hold up a thread, so it is done on the threads kept for work that blocks.

use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use croquetscores_application::mediator::failure::Failure;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::OnceCell;

/// Today's memory, in KiB.
const MEMORY: u32 = 19_456;
/// Today's passes.
const PASSES: u32 = 2;
/// Today's lanes.
const LANES: u32 = 1;

/// How many times today's cost a hash may ask for before it is taken for one the site never made.
/// Enough to leave room for the cost to be raised a good deal, and far short of what would let a
/// few checks of one take the memory the site has.
const MOST_TIMES_TODAYS: u32 = 8;

// Whether `parsed` asks for no more than the most a hash the site made could.
fn within_reason(parsed: &PasswordHash) -> bool {
    let cost = |name: &str| parsed.params.get_decimal(name).unwrap_or(0);
    cost("m") <= MEMORY * MOST_TIMES_TODAYS
        && cost("t") <= PASSES * MOST_TIMES_TODAYS
        && cost("p") <= LANES * MOST_TIMES_TODAYS
}

fn todays() -> Argon2<'static> {
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(MEMORY, PASSES, LANES, None).expect("today's cost is a cost argon2 takes"),
    )
}

/// Whether `hashed` was made some way short of today's, or cannot be read. Lanes are compared for
/// difference rather than for less: more of them are not more cost and fewer are not less, so a
/// hash not made with today's is made again with them. A hash made by an older version of argon2,
/// which is weaker at the same cost, is made again with today's.
#[must_use]
pub fn below_today(hashed: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hashed) else {
        return true;
    };
    let cost = |name: &str| parsed.params.get_decimal(name).unwrap_or(0);
    parsed.algorithm.as_str() != "argon2id"
        || parsed.version != Some(u32::from(Version::V0x13))
        || cost("m") < MEMORY
        || cost("t") < PASSES
        || cost("p") != LANES
}

// Checked against whenever there is no real hash to check, so that answering no to an address
// nobody registered takes as long as answering no to a wrong password. One for the process rather
// than one to a hasher, so that a hasher made for each request does not make it again each time and
// take twice as long for an unknown address as for a known one. A making that fails is not kept, so
// the next asks again.
static DECOY: OnceCell<String> = OnceCell::const_new();

/// Hashes and checks with Argon2id, counting the checks it makes, real ones and spent ones alike, so
/// that what asks of it can be told it asked once.
#[derive(Debug, Default)]
pub struct Argon2id {
    asked: AtomicUsize,
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(work).await?
}

impl Argon2id {
    /// A hash of `input`, at today's cost, with a salt of its own.
    ///
    /// # Errors
    ///
    /// Argon2's own failure, or the hashing thread's.
    pub async fn hash(&self, input: &str) -> Result<String, Failure> {
        let input = input.to_owned();
        blocking(move || Ok(todays().hash_password(input.as_bytes())?.to_string())).await
    }

    /// Whether `input` is what `hashed` was made from, checked the way the hash says it was made. A
    /// hash that cannot be read matches nothing, and the time a real check would have taken is
    /// spent all the same.
    ///
    /// # Errors
    ///
    /// The hashing thread's failure.
    pub async fn verify(&self, hashed: &str, input: &str) -> Result<bool, Failure> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let (hashed, given) = (hashed.to_owned(), input.to_owned());
        // A hash that cannot be read, or that is read and cannot be checked, another algorithm's or
        // with costs argon2 will not take, is answered as no only once a real check's time is spent:
        // only a password that is not the one says no at the speed of a check.
        let checked = blocking(move || {
            // One asking for far more than today's cost is not checked at that cost: it is answered
            // as one nobody can read.
            Ok(PasswordHash::new(&hashed)
                .ok()
                .filter(within_reason)
                .and_then(|parsed| {
                    match Argon2::default().verify_password(given.as_bytes(), &parsed) {
                        Ok(()) => Some(true),
                        Err(argon2::password_hash::Error::PasswordInvalid) => Some(false),
                        Err(_) => None,
                    }
                }))
        })
        .await?;
        match checked {
            Some(matches) => Ok(matches),
            None => self.spent(input).await,
        }
    }

    /// Takes as long as checking `input` against a real hash, and matches nothing.
    ///
    /// # Errors
    ///
    /// Argon2's own failure in making the decoy, or the hashing thread's.
    pub async fn spend(&self, input: &str) -> Result<bool, Failure> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        self.spent(input).await
    }

    /// How many checks it has been asked to make.
    #[must_use]
    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::Relaxed)
    }

    // The time of a check, spent, as part of a check already counted.
    async fn spent(&self, input: &str) -> Result<bool, Failure> {
        let decoy = self.decoy().await?.clone();
        let given = input.to_owned();
        blocking(move || {
            let parsed = PasswordHash::new(&decoy)?;
            let _ = Argon2::default().verify_password(given.as_bytes(), &parsed);
            Ok(())
        })
        .await?;
        Ok(false)
    }

    /// Makes the decoy, if it is not made, so that the first check against no hash takes no longer
    /// than any other. What starts the site calls this before it serves anybody.
    ///
    /// # Errors
    ///
    /// Argon2's own failure in making the decoy, or the hashing thread's.
    pub async fn prepare(&self) -> Result<(), Failure> {
        self.decoy().await.map(|_| ())
    }

    // Made from a fixed text: what is checked against it is never told it matched, so what it was
    // made from gives nothing away, and its salt is its own as every hash's is.
    async fn decoy(&self) -> Result<&'static String, Failure> {
        DECOY
            .get_or_try_init(|| self.hash("a decoy, which nothing is ever told it matches"))
            .await
    }
}
