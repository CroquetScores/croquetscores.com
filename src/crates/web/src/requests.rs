//! What every request goes through on its way to a route and back, laid over the router (`server.rs`):
//! when it arrived and where from, how often its address may ask, whether another site asked it, what
//! it is logged as, how its body is read, and the headers its answer carries.

pub mod address_to_log;
pub mod anonymous_limit;
pub mod answered_to_the_end;
pub mod body;
pub mod cross_site;
pub mod log;
pub mod page_limit;
pub mod requested_at;
pub mod security_headers;
pub mod trusted_proxy;
