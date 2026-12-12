//! The steps of `database_access_cli.feature`: the script, run as its own function with the
//! arguments as the command line would give them, over a file of the scenario's own. A switch that
//! reads it as the site does and another that the script writes with, so that what is read is what
//! the script left in the file and not what a switch remembered. Not a harness of cargo's: cucumber
//! reads the feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use croquetscores_application::database_access::{DatabaseAccess, DatabaseAccessState};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::database_access_cli::{
    DatabaseAccessOutcome, run_database_access,
};
use croquetscores_infrastructure::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

/// The moment a scenario starts at, where it names none.
const STARTS_AT: &str = "2026-10-13T10:00:00.000Z";

#[derive(Debug, Default, World)]
struct Script {
    /// The folder the file is in, removed after the scenario.
    folder: Option<PathBuf>,
    moment: Arc<Mutex<Option<ReadOnlyDate>>>,
    reader: Option<Arc<FileDatabaseAccess>>,
    writer: Option<Arc<FileDatabaseAccess>>,
    outcome: Option<DatabaseAccessOutcome>,
    /// What the reader read after the script was last run, or after access was last changed.
    state: Option<DatabaseAccessState>,
}

/// The features write a moment as the old site's tests do, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

/// The moment the scenario has named, or the one it starts at.
///
/// # Panics
///
/// Where a lock on the moment has been poisoned by a panic while it was held.
fn now_of(moment: &Mutex<Option<ReadOnlyDate>>) -> ReadOnlyDate {
    moment
        .lock()
        .expect("the moment")
        .unwrap_or_else(|| ReadOnlyDate::from_iso_string(STARTS_AT).expect("a moment"))
}

impl Script {
    /// The moment the scenario has named, or the one it starts at.
    ///
    /// # Panics
    ///
    /// As `now_of` does: where the lock on the moment has been poisoned by a panic while it was
    /// held.
    fn now(&self) -> ReadOnlyDate {
        now_of(&self.moment)
    }

    /// The switch that reads the file as the site does.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet.
    fn reader(&self) -> Arc<FileDatabaseAccess> {
        Arc::clone(
            self.reader
                .as_ref()
                .expect("There is no database access file."),
        )
    }

    /// The switch the script writes the file with.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet.
    fn writer(&self) -> Arc<FileDatabaseAccess> {
        Arc::clone(
            self.writer
                .as_ref()
                .expect("There is no database access file."),
        )
    }

    /// How the script ended, and what it said.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet.
    fn outcome(&self) -> &DatabaseAccessOutcome {
        self.outcome.as_ref().expect("The script has not been run.")
    }

    /// What the reader read last.
    ///
    /// # Panics
    ///
    /// Where database access has not been read yet.
    fn state(&self) -> &DatabaseAccessState {
        self.state
            .as_ref()
            .expect("Database access has not been read.")
    }

    /// When database access was turned off, when it is expected back, and the words it was turned
    /// off with, as the reader read them last.
    ///
    /// # Panics
    ///
    /// Where database access has not been read yet, or was read as on.
    fn off(&self) -> (&ReadOnlyDate, &ReadOnlyDate, Option<&String>) {
        let DatabaseAccessState::Off {
            turned_off_at,
            expected_back_at,
            words,
        } = self.state()
        else {
            panic!("Database access is on.");
        };
        (turned_off_at, expected_back_at, words.as_ref())
    }

    /// What the site would find, so that "database access is off" is about the file the script left
    /// and not about what the reader remembered.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet.
    async fn read(&mut self) {
        self.state = Some(self.reader().current().await);
    }

    /// Runs the script with `args` against the file, and reads back what it left.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet, the switch cannot be changed, or the lock on the
    /// moment has been poisoned by a panic while it was held.
    async fn run(&mut self, args: &[String]) {
        let moment = Arc::clone(&self.moment);
        let now = move || now_of(&moment);
        let writer = self.writer();
        self.outcome = Some(
            run_database_access(args, writer.as_ref(), &now)
                .await
                .expect("The switch could not be changed."),
        );
        self.read().await;
    }

    // Lower case on both sides, so that the step says what was said and not where its capitals
    // fell.
    /// Asserts that the script said `words`.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet, or did not say `words`.
    fn says(&self, words: &str) {
        let said = &self.outcome().said;
        assert!(
            said.to_lowercase().contains(&words.to_lowercase()),
            "The script said \"{said}\"."
        );
    }
}

// The scene -------------------------------------------------------------------

/// Makes a folder of the scenario's own and two switches over a database access file in it that is
/// not there yet: one that reads it as the site does, and one the script writes with.
///
/// # Panics
///
/// Where the folder cannot be made.
#[given(expr = "a database access file that does not exist")]
fn a_file_that_does_not_exist(world: &mut Script) {
    let folder = std::env::temp_dir().join(format!("database-access-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let options = FileDatabaseAccessOptions {
        path: folder.join(".database-access"),
        now: {
            let moment = Arc::clone(&world.moment);
            Arc::new(move || now_of(&moment))
        },
        // A file the script wrote is never one that cannot be read, so no fault is looked for.
        log: Arc::new(|_| {}),
        read_file: None,
    };
    world.reader = Some(Arc::new(FileDatabaseAccess::new(options.clone())));
    world.writer = Some(Arc::new(FileDatabaseAccess::new(options)));
    world.folder = Some(folder);
}

/// Sets the scenario's clock to the moment `written`.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one, or where a lock on the moment has
/// been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Script, written: String) {
    *world.moment.lock().expect("the moment") = Some(moment(&written));
}

// The script is given nothing that reaches a database, and reads no setting that names one, so
// there is nothing for the scenario to take away: the step says what the scenario is about, and
// the scenarios hold because of what the script's function is given, not because of the run.
// Pointing the database's setting at nothing, as the TypeScript site's steps do, would change the
// environment of every scenario cucumber runs at the same time, and is not done.
#[given(expr = "the database is not there")]
fn the_database_is_not_there(_world: &mut Script) {}

// Not read here: the reader keeps what it read for a second, and the script is often run in the
// same one.
/// Turns database access off for `minutes`, from the scenario's moment, through the switch the
/// script writes with.
///
/// # Panics
///
/// Where there is no database access file yet, where the switch cannot be changed, or where a lock
/// on the moment has been poisoned by a panic while it was held.
#[given(expr = "database access is turned off for {int} minutes")]
async fn turned_off(world: &mut Script, minutes: u32) {
    world
        .writer()
        .turn_off(f64::from(minutes), world.now(), None)
        .await
        .expect("Database access was not turned off.");
}

// Running it ------------------------------------------------------------------

// A step of either keyword is the same step, so it is defined once and read as a Given or a When
// alike. The words are split where the command line would split them.
/// Runs the script with the words of `given`.
///
/// # Panics
///
/// As `Script::run` does: where there is no database access file yet, the switch cannot be changed,
/// or a lock on the moment has been poisoned by a panic while it was held.
#[given(expr = "the script is run with {string}")]
#[when(expr = "the script is run with {string}")]
async fn the_script_is_run_with(world: &mut Script, given: String) {
    let args: Vec<String> = given.split_whitespace().map(str::to_owned).collect();
    world.run(&args).await;
}

// Words too many to write into the scenario.
/// Runs the script to turn database access off for `minutes`, with `count` characters of words.
///
/// # Panics
///
/// As `Script::run` does: where there is no database access file yet, the switch cannot be changed,
/// or a lock on the moment has been poisoned by a panic while it was held.
#[when(regex = r"^the script is run for (\d+) minutes with (\d+) characters of words$")]
async fn the_script_is_run_with_so_many_words(world: &mut Script, minutes: u32, count: usize) {
    world
        .run(&[
            "off".to_owned(),
            "--minutes".to_owned(),
            minutes.to_string(),
            "--text".to_owned(),
            "w".repeat(count),
        ])
        .await;
}

// How it ended ----------------------------------------------------------------

/// Checks the script ended in success.
///
/// # Panics
///
/// Where the script has not been run yet, or ended in failure.
#[then(expr = "the script exits with success")]
fn exits_with_success(world: &mut Script) {
    assert_eq!(
        world.outcome().exit,
        Exit::Success,
        "{}",
        world.outcome().said
    );
}

/// Checks the script ended in failure.
///
/// # Panics
///
/// Where the script has not been run yet, or ended in success.
#[then(expr = "the script exits with failure")]
fn exits_with_failure(world: &mut Script) {
    assert_eq!(
        world.outcome().exit,
        Exit::Failure,
        "{}",
        world.outcome().said
    );
}

// What it said ----------------------------------------------------------------

/// Checks the script said database access is off for `minutes` minutes.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the script says database access is off for (\d+) minutes$")]
fn says_off_for(world: &mut Script, minutes: String) {
    world.says(&format!("database access is off for {minutes} minutes"));
}

/// Checks the script said database access is on.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says database access is on")]
fn says_on(world: &mut Script) {
    world.says("database access is on");
}

/// Checks the script said database access is not off.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says database access is not off")]
fn says_not_off(world: &mut Script) {
    world.says("database access is not off");
}

/// Checks the script said `minutes` minutes are now expected.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the script says (\d+) minutes are now expected$")]
fn says_now_expected(world: &mut Script, minutes: String) {
    world.says(&format!("{minutes} minutes are now expected"));
}

/// Checks the script said the words must be no more than 500 characters.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says the words must be no more than 500 characters")]
fn says_words_too_long(world: &mut Script) {
    world.says("no more than 500 characters");
}

/// Checks the script said the minutes are needed.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says the minutes are needed")]
fn says_minutes_needed(world: &mut Script) {
    world.says("minutes are needed");
}

/// Checks the script said the minutes from now are needed.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says the minutes from now are needed")]
fn says_minutes_from_now_needed(world: &mut Script) {
    world.says("minutes from now are needed");
}

/// Checks the script said the minutes must be a whole number.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says the minutes must be a whole number")]
fn says_whole_number(world: &mut Script) {
    world.says("must be a whole number");
}

/// Checks the script said the minutes must be from 1 to 1440.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says the minutes must be from 1 to 1440")]
fn says_from_1_to_1440(world: &mut Script) {
    world.says("from 1 to 1440");
}

/// Checks the script said how it is used.
///
/// # Panics
///
/// Where the script has not been run yet, or did not say so.
#[then(expr = "the script says how it is used")]
fn says_usage(world: &mut Script) {
    world.says("usage");
}

// What the site would read -------------------------------------------------------

/// Checks the site would read database access as on.
///
/// # Panics
///
/// Where database access has not been read yet, or was read as off.
#[then(expr = "database access is on")]
fn database_access_is_on(world: &mut Script) {
    assert_eq!(world.state(), &DatabaseAccessState::On);
}

/// Checks the site would read database access as off.
///
/// # Panics
///
/// Where database access has not been read yet, or was read as on.
#[then(expr = "database access is off")]
fn database_access_is_off(world: &mut Script) {
    assert!(world.state().is_off(), "Database access is on.");
}

/// Checks the site would read database access as expected back at `written`.
///
/// # Panics
///
/// Where database access has not been read yet, was read as on, or is expected back at another
/// moment; or where `written` is not a moment as the features write one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access is expected back at {string}")]
fn expected_back_at(world: &mut Script, written: String) {
    assert_eq!(*world.off().1, moment(&written));
}

/// Checks the site would read database access as turned off at `written`.
///
/// # Panics
///
/// Where database access has not been read yet, was read as on, or was turned off at another
/// moment; or where `written` is not a moment as the features write one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access was turned off at {string}")]
fn turned_off_at(world: &mut Script, written: String) {
    assert_eq!(*world.off().0, moment(&written));
}

/// Checks the site would tell readers `said` while database access is off.
///
/// # Panics
///
/// Where database access has not been read yet, was read as on, or tells readers something else.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "readers are told {string}")]
fn readers_are_told(world: &mut Script, said: String) {
    assert_eq!(world.off().2.map(String::as_str), Some(said.as_str()));
}

/// Checks the site would tell readers the usual sentence, there being no words of the script's own.
///
/// # Panics
///
/// Where database access has not been read yet, was read as on, or has words of its own for
/// readers.
#[then(expr = "readers are told the usual sentence")]
fn readers_are_told_the_usual_sentence(world: &mut Script) {
    assert_eq!(world.off().2, None);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A scenario's folder is
    // taken away once it is over, whether it passed or not.
    Script::cucumber()
        .fail_on_skipped()
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(folder) = world.and_then(|world| world.folder.take()) {
                    let _ = std::fs::remove_dir_all(folder);
                }
            })
        })
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/database_access_cli.feature"
        ))
        .await;
}
