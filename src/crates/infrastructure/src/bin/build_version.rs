//! `npm run build:version`: works out which version this build is, from the history of the
//! repository it is built in (`build_version.feature`), and writes it to `dist/version.json` for
//! the site to read as it starts, as `scripts/build-version.mjs` does for the TypeScript site.
//! Where the history is not whole, as in a build in CI, it writes none and takes away any the last
//! build left, and says so without failing: a build that cannot know its version is still a build.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;

use croquetscores_infrastructure::build_version::{version_of_history, write_built_version};

#[path = "support/mod.rs"]
mod support;

fn main() -> ExitCode {
    let root = support::repository_root();
    let version = version_of_history(&root);
    if let Err(failure) = write_built_version(&root.join("dist").join("version.json"), version) {
        eprintln!("The version could not be written: {failure}");
        return ExitCode::FAILURE;
    }
    match version {
        Some(version) => println!("Version {version}."),
        None => println!("No version: the history here is not whole."),
    }
    ExitCode::SUCCESS
}
