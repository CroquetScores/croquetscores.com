//! The steps of `layers.feature`, which reads the specs beneath the web tier as Rust reads them, a
//! word at a time, with what comments and messages say set aside: what it holds to is what they
//! say, not what they do, so there is nothing to run but the reading. In the application's crate,
//! since it needs nothing of any other. Not a harness of cargo's: cucumber reads the feature and
//! calls these, and there are no tests besides (`AI.md` section 1).

// The parts, a module for each.
#[path = "support/layers/reading.rs"]
mod reading;
#[path = "support/layers/the_tree.rs"]
mod the_tree;
#[path = "support/layers/what_a_file_says.rs"]
mod what_a_file_says;
#[path = "support/layers/what_is_named.rs"]
mod what_is_named;

pub use what_is_named::carried_out;

use std::path::{Path, PathBuf};

/// The infrastructure's crate, and those it keeps things, reaches other services and keeps secrets
/// with.
const THE_INFRASTRUCTURES_CRATES: [&str; 8] = [
    "croquetscores_infrastructure",
    "sqlx",
    "reqwest",
    "argon2",
    "aes_gcm",
    "hmac",
    "sha1",
    "sha2",
];

/// The web tier's crate, which nothing beneath the web tier names.
const THE_WEB_TIERS_CRATE: &str = "croquetscores_web";

/// The layers beneath the web tier, as their specs' folders are named.
const THE_LAYERS_BENEATH_THE_WEB_TIER: [&str; 3] = ["domain", "application", "infrastructure"];

/// The specs of every layer, each in a folder of its own.
fn specs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../specs")
}

// Reading ---------------------------------------------------------------------------------------

// What a file says ------------------------------------------------------------------------------

// The tree -------------------------------------------------------------------------------------

// What is named ---------------------------------------------------------------------------------
