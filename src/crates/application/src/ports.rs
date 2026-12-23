//! What the application asks of the world outside it: a trait for each place it keeps something,
//! sends something or asks something, which the infrastructure implements and the application
//! names. Beside them are what crosses with them, such as the codes the database is refused with.
//! Nothing here says how any of it is done.

pub mod accounts;
pub mod database;
pub mod email;
pub mod events;
pub mod help_search_index;
pub mod links;
pub mod logs;
pub mod tournaments;
pub mod world_rankings;
