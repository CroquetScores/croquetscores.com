//! What makes the keys an app uses in place of a password, and hashes them: the application names
//! what it asks, and the infrastructure makes and hashes them.

/// A key just made, and the hash of it that is all the site keeps.
pub struct MadeApiKey {
    /// The key, which is shown once, in the answer to the request that made it.
    pub key: String,
    /// What the site keeps of it.
    pub hash: String,
}

/// What makes and hashes keys.
pub trait ApiKeys: Send + Sync + 'static {
    /// A new key, nothing else's, and its hash.
    fn make(&self) -> MadeApiKey;

    /// The hash of `key`, as the site keeps one, so that a key sent can be found by it.
    fn hash(&self, key: &str) -> String;
}
