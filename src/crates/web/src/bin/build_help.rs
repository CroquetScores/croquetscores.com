//! `croquetscores-build-help`: turns the Markdown of docs/help into what the site reads, in dist/help
//! (`help_build.feature`), in place of `scripts/build-help.mjs` for the TypeScript site. Says what
//! is wrong with the help, every problem a line, and ends in failure where anything is.
//!
//! The npm script runs this through cargo (`scripts/rust-program.mjs`), and on the server it is run
//! by its own name from `rust/target/release`, where a deploy puts it.

use std::process::ExitCode;

use croquetscores_web::help_build::build_help;
use croquetscores_web::server::repository_root;

fn main() -> ExitCode {
    let root = repository_root();
    let finished = root.join("dist").join("help");
    match build_help(&root.join("docs").join("help"), &finished) {
        Ok(languages) => {
            println!(
                "Built the help in {languages} languages into {}.",
                finished.display()
            );
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
