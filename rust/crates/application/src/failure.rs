//! What a request that is not answered comes back with: a refusal by the mediator or a validator,
//! or the handler's own failure, handed back unchanged.

/// The failure of a request. Boxed, since the requests of the application fail in more ways than
/// one, and whoever sent a request is handed the failure that was actually made. It can be sent
/// between threads, since the web layer will hold requests across waits that may move them.
pub type Failure = Box<dyn std::error::Error + Send + Sync>;
