//! `croquetscores-build-help`: turns the Markdown of src/help into what the site reads, in
//! dist/help (`help/build.feature`). Says what is wrong with the help, every problem a line, and
//! ends in failure where anything is.
//!
//! The npm script runs this through cargo (`scripts/run-program.mjs`), and on the server it is run
//! by its own name from `src/target/release`, where a deploy puts it.

use std::process::ExitCode;

use croquetscores_web::help::build::build_help;
use croquetscores_web::serving::server::repository_root;

fn main() -> ExitCode {
    let root = repository_root();
    let finished = root.join("dist").join("help");
    match build_help(&root.join("src").join("help"), &finished) {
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
