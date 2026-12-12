//! Folders of a scenario's own, in the machine's place for temporary files, so that scenarios that
//! run at the same time write nothing over each other's. Included by the steps of the features
//! that write files for the site to read: the help's and the assets'.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How many folders this run has named, which numbers the next.
static FOLDERS: AtomicUsize = AtomicUsize::new(0);

/// A folder no other scenario of this run is given, named for `kind`, the run and how many were
/// named before it. It is not made.
pub fn a_folder_of_its_own(kind: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "{kind}-{}-{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ))
}

/// A folder of the scenario's own, as `a_folder_of_its_own` names it, made and empty.
///
/// # Panics
///
/// Where the folder cannot be made.
pub fn an_empty_folder_of_its_own(kind: &str) -> PathBuf {
    let folder = a_folder_of_its_own(kind);
    // An earlier run that was stopped before it tidied up, and was given the same number by the
    // machine, may have left one of this name behind.
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}
