//! Which features an aggregate's target runs: every one in its folder and beneath it, except those
//! with steps beside them that are a target of their own, as the aggregate's id and value objects
//! are. Shared, so that every aggregate's target chooses its features the same way.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The steps files Cargo carries out as targets, as the crate's manifest names them.
///
/// # Panics
///
/// Where the crate's manifest cannot be read.
fn targets() -> &'static HashSet<PathBuf> {
    static TARGETS: OnceLock<HashSet<PathBuf>> = OnceLock::new();
    TARGETS.get_or_init(|| {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let written =
            fs::read_to_string(manifest.join("Cargo.toml")).expect("the crate's manifest");
        written
            .lines()
            .filter_map(|line| line.trim().strip_prefix("path = \"")?.strip_suffix('"'))
            .filter_map(|path| manifest.join(path).canonicalize().ok())
            .collect()
    })
}

/// The steps file `written`, as `file!()` writes it: relative to the crate or to the workspace,
/// depending on how the compiler was asked.
fn found(written: &str) -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    [manifest.to_path_buf(), manifest.join("../..")]
        .iter()
        .find_map(|base| base.join(written).canonicalize().ok())
        .or_else(|| Path::new(written).canonicalize().ok())
}

/// Whether the feature at `path` is the aggregate's whose steps are `own` (its `file!()`). It is,
/// unless the steps beside it are another target's. Steps that no target carries out do not take
/// the feature away, so it fails here for steps nobody defined rather than being run by nobody.
///
/// # Panics
///
/// Where the crate's manifest cannot be read, as `targets` says.
pub fn is_the_aggregates(path: &Path, own: &str) -> bool {
    let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
        return true;
    };
    let Ok(beside) = path
        .with_file_name(format!("{stem}.steps.rs"))
        .canonicalize()
    else {
        return true;
    };
    !targets().contains(&beside) || found(own).is_some_and(|own| own == beside)
}
