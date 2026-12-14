//! Photographs the screens the help shows, in each language asked for, into that language's own
//! pictures folders under `docs/help` (`help_screenshots.feature`). Run from the root of the
//! repository, with the language folders to take them in, such as
//! `croquetscores-help-screenshots welsh german`.

use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    croquetscores_web_specs::help_screenshots::run(std::env::args().skip(1).collect()).await
}
