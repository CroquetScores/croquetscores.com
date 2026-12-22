//! The help's fingerprint (`postgres/help_search_index.feature`).

use croquetscores_application::ports::help_search_index::HelpFingerprinter;
use sha2::{Digest, Sha256};

/// Fingerprints the help with SHA-256, written in lower case hex.
#[derive(Debug, Default, Clone, Copy)]
pub struct Sha256HelpFingerprinter;

impl HelpFingerprinter for Sha256HelpFingerprinter {
    fn fingerprint_of(&self, written: &str) -> String {
        hex::encode(Sha256::digest(written.as_bytes()))
    }
}
