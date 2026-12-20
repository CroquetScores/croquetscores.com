//! Which features an aggregate's world carries out: every one in its folder and beneath it, except
//! those with steps of their own beside them, as the aggregate's id and value objects have. Shared,
//! so that every aggregate's world chooses its features the same way.

use std::path::{Path, PathBuf};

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
/// unless there are other steps beside it. The runner carries out every steps file of
/// specs/domain, or fails before it runs anything (`domain.feature`), so a feature taken away here
/// is carried out by the steps beside it, and not by nobody.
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
    found(own).is_some_and(|own| own == beside)
}
