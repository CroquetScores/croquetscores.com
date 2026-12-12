//! What makes the keys an app uses in place of a password, and hashes them: the application names
//! what it asks, and the infrastructure makes and hashes them.

/// A key just made, and the hash of it that is all the site keeps. Its `Debug` leaves both out,
/// since the key is a way in.
pub struct MadeApiKey {
    /// The key, which is shown once, in the answer to the request that made it.
    pub key: String,
    /// What the site keeps of it.
    pub hash: String,
}

impl std::fmt::Debug for MadeApiKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("MadeApiKey").finish_non_exhaustive()
    }
}

/// What makes and hashes keys.
pub trait ApiKeys: Send + Sync + 'static {
    /// A new key, nothing else's, and its hash.
    ///
    /// # Panics
    ///
    /// An implementation may, as one that asks the system for random numbers does where it has
    /// none, and says when.
    fn make(&self) -> MadeApiKey;

    /// The hash of `key`, as the site keeps one, so that a key sent can be found by it.
    fn hash(&self, key: &str) -> String;
}
