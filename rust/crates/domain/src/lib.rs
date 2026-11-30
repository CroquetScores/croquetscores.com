//! The domain of the site: what is kept, and nothing about how or where.
//!
//! No input or output and no waiting on either, so that what is here can be
//! carried out by anything and held to the same scenarios by all of it.

pub mod accounts;
pub mod common;
pub mod events;
pub mod tournaments;

// Re-export from common for backwards compatibility during migration
pub use common::aggregate_root;
pub use common::id;
pub(crate) use common::numbers;
pub use common::orders;
pub use common::read_only_date;
pub use common::trim;
pub use common::validation;
pub use common::website;
pub use common::without_html;
