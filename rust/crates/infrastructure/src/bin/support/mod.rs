//! What the administrator's programs share: the clock, the folder of the repository, the settings
//! they are told, and the running of another program on the same terminal. Included by each
//! program as a module of its own, and not put in the crate, since it is how a program is started
//! and not something the site or a scenario asks for.

// Each program uses some of this and not all of it.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::trim;
use croquetscores_infrastructure::maintenance::Exit;

/// The moment the machine's clock reads.
pub fn now() -> ReadOnlyDate {
    let milliseconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        });
    ReadOnlyDate::from_millis(milliseconds)
        .expect("Every moment the machine's clock reads is one a date can hold.")
}

/// The folder of the repository the program was built from, which a setting that names a file
/// is read from where it is not absolute, as the site reads it (server.rs) and the TypeScript
/// scripts read it, whichever folder the program is run from.
pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A setting as the environment gives it, trimmed as the site's settings are (config.rs), or
/// nothing where it is not set, is not text, or is only space, as the TypeScript site takes it.
/// Read from the environment alone, as the site's own programs read theirs (`site.rs`,
/// `migrate.rs`): no `.env` is read here. The npm scripts that need a setting still run the
/// TypeScript scripts, which read it themselves; when they are pointed at these programs they will
/// read it for them, with `node --env-file-if-exists=.env`, as `npm run dev:rust` does for the site.
/// `npm run deploy` runs its program straight from cargo, since it needs no setting.
pub fn setting(name: &str) -> Option<String> {
    let value = std::env::var(name).ok()?;
    let value = trim(&value);
    (!value.is_empty()).then(|| value.to_owned())
}

/// The arguments the program was given, after its own name.
pub fn arguments() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// Says a line to whoever ran the program.
pub fn say(line: &str) {
    println!("{line}");
}

/// Runs `program` with `args` on this program's own terminal, so that whoever ran it can answer
/// what it asks, and gives the status it ended with. One that could not be run at all is said, and
/// is 1, as the TypeScript scripts take it.
pub fn run_attached(program: &str, args: &[String]) -> i32 {
    match Command::new(program).args(args).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(failure) => {
            eprintln!("{program} could not be run: {failure}");
            1
        }
    }
}

/// The ending a script's verdict is told to whatever started it as.
pub fn exit_code(exit: Exit) -> ExitCode {
    match exit {
        Exit::Success => ExitCode::SUCCESS,
        Exit::Failure => ExitCode::FAILURE,
    }
}

/// A status another program ended with, as this one's own ending: what fits in an exit code is
/// passed on as it is, and anything else is failure.
pub fn exit_code_of_status(status: i32) -> ExitCode {
    match u8::try_from(status) {
        Ok(status) => ExitCode::from(status),
        Err(_) => ExitCode::FAILURE,
    }
}

/// A runtime of one thread, which is all a script needs: it does one thing after another.
pub fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("A runtime of one thread can be built wherever the program can run.")
}
