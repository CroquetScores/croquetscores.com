//! The steps of `file_database_access.feature`, carried out against a file of the scenario's own,
//! with a switch that reads it as the site does and another that writes it as the script does. Two
//! switches, so that what the reader has remembered is not cleared by the writer writing, as the
//! site's is not by a script in another process. Not a harness of cargo's: cucumber reads the
//! feature and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use croquetscores_application::database_access::{
    DatabaseAccess, DatabaseAccessRefused, DatabaseAccessState,
};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use cucumber::{World, given, then, when};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// The moment a scenario starts at, where it names none.
const STARTS_AT: &str = "2026-10-13T10:00:00.000Z";

/// A reading of the file the scenario holds part of the way through: once the reader has read the
/// file it says so on the first, and then waits on the second before it says what it read.
type Gate = Arc<Mutex<Option<(oneshot::Sender<()>, oneshot::Receiver<()>)>>>;

#[derive(Debug, Default, World)]
struct Access {
    /// The folder the file is in, removed after the scenario.
    folder: Option<PathBuf>,
    path: Option<PathBuf>,
    moment: Arc<Mutex<Option<ReadOnlyDate>>>,
    reader: Option<Arc<FileDatabaseAccess>>,
    writer: Option<Arc<FileDatabaseAccess>>,
    faults: Arc<Mutex<Vec<String>>>,
    reads: Arc<AtomicUsize>,
    gate: Gate,
    open: Option<oneshot::Sender<()>>,
    held: Option<JoinHandle<DatabaseAccessState>>,
    /// What the reader last read.
    state: Option<DatabaseAccessState>,
    /// What the last change was refused with, or none where it was not.
    refused: Option<String>,
    /// What each of two changes made at once was refused with.
    both_refused: Vec<Option<String>>,
}

/// The features write a moment as the old site's tests do, without the milliseconds.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment")
}

/// The code a change was refused with, or what went wrong where it was not a refusal.
fn refusal_of(failure: &Failure) -> String {
    failure.downcast_ref::<DatabaseAccessRefused>().map_or_else(
        || failure.to_string(),
        |refused| refused.code().as_str().to_owned(),
    )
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

impl Access {
    /// The moment the scenario has named, or the one it starts at.
    ///
    /// # Panics
    ///
    /// As `now_of` does: where the lock on the moment has been poisoned by a panic while it was
    /// held.
    fn now(&self) -> ReadOnlyDate {
        now_of(&self.moment)
    }

    /// Where the database access file is.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet.
    fn path(&self) -> PathBuf {
        self.path
            .clone()
            .expect("There is no database access file.")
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

    /// The switch that writes the file as the script does.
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

    /// What the reader last read.
    ///
    /// # Panics
    ///
    /// Where database access has not been read yet.
    fn state(&self) -> &DatabaseAccessState {
        self.state
            .as_ref()
            .expect("Database access has not been read.")
    }

    /// Writes `text` into the database access file, as whatever wrote it last might have.
    ///
    /// # Panics
    ///
    /// Where there is no database access file yet, or it cannot be written.
    fn holding(&self, text: &str) {
        std::fs::write(self.path(), text).expect("the file written");
    }

    fn outcome(&mut self, result: Result<(), Failure>) {
        self.refused = result.err().map(|failure| refusal_of(&failure));
    }
}

// The scene -------------------------------------------------------------------

/// Makes the switches over a file of the scenario's own, and takes the file away.
///
/// # Panics
///
/// As `switches_over_a_file` does: where the folder cannot be made.
#[given(expr = "a database access file that does not exist")]
fn a_file_that_does_not_exist(world: &mut Access) {
    switches_over_a_file(world);
    let _ = std::fs::remove_file(world.path());
}

/// The folder and the two switches, made once for the scenario: a step that names the file again
/// is of the same file, and a second folder would be left behind.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder. What the switches are given
/// panics later, when they use it, where the lock on the moment, on the faults or on the gate has
/// been poisoned by a panic while it was held.
fn switches_over_a_file(world: &mut Access) {
    if world.path.is_some() {
        return;
    }
    let folder = std::env::temp_dir().join(format!("database-access-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let path = folder.join(".database-access");
    let now = {
        let moment = Arc::clone(&world.moment);
        Arc::new(move || now_of(&moment))
    };
    let faults = Arc::clone(&world.faults);
    let log = Arc::new(move |said: &str| faults.lock().expect("the faults").push(said.to_owned()));
    let options = FileDatabaseAccessOptions {
        path: path.clone(),
        now,
        log,
        read_file: None,
    };
    let reads = Arc::clone(&world.reads);
    let gate = Arc::clone(&world.gate);
    world.reader = Some(Arc::new(FileDatabaseAccess::new(
        FileDatabaseAccessOptions {
            read_file: Some(Arc::new(move |from: PathBuf| {
                reads.fetch_add(1, Ordering::SeqCst);
                let gate = Arc::clone(&gate);
                Box::pin(async move {
                    // What the file said, or why it could not be read, either of which is held the
                    // same way: the reading is waiting to say it.
                    let read = tokio::fs::read_to_string(from).await;
                    let held = gate.lock().expect("the gate").take();
                    if let Some((has_read, waits)) = held {
                        let _ = has_read.send(());
                        let _ = waits.await;
                    }
                    read
                })
            })),
            ..options.clone()
        },
    )));
    world.writer = Some(Arc::new(FileDatabaseAccess::new(options)));
    world.folder = Some(folder);
    world.path = Some(path);
}

/// Makes the switches over a file of the scenario's own, holding `text`.
///
/// # Panics
///
/// Where the folder cannot be made, as `switches_over_a_file` says, or the file cannot be
/// written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a database access file holding {string}")]
fn a_file_holding(world: &mut Access, text: String) {
    switches_over_a_file(world);
    world.holding(&text);
}

/// Makes the switches over a file of the scenario's own, holding a turning off with no minutes.
///
/// # Panics
///
/// Where the folder cannot be made, as `switches_over_a_file` says, or the file cannot be
/// written.
#[given(expr = "a database access file holding no minutes")]
fn a_file_holding_no_minutes(world: &mut Access) {
    switches_over_a_file(world);
    world.holding(r#"{"turnedOffAt":"2026-10-13T10:00:00.000Z"}"#);
}

/// Makes the switches over a file of the scenario's own, holding words that are a number.
///
/// # Panics
///
/// Where the folder cannot be made, as `switches_over_a_file` says, or the file cannot be
/// written.
#[given(expr = "a database access file holding words that are not text")]
fn a_file_holding_words_that_are_not_text(world: &mut Access) {
    switches_over_a_file(world);
    world.holding(
        r#"{"turnedOffAt":"2026-10-13T10:00:00.000Z","expectedBackAt":"2026-10-13T10:30:00.000Z","words":7}"#,
    );
}

/// Writes `text` into the database access file, behind the switches' backs.
///
/// # Panics
///
/// Where there is no database access file yet, or it cannot be written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the database access file is made to hold {string}")]
fn the_file_is_made_to_hold(world: &mut Access, text: String) {
    world.holding(&text);
}

/// Names `written` as the moment it is.
///
/// # Panics
///
/// Where `written` is not a moment as the features write one, or a lock on the moment has been
/// poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Access, written: String) {
    *world.moment.lock().expect("the moment") = Some(moment(&written));
}

// Changing it -----------------------------------------------------------------

// A step of either keyword is the same step, so each change is defined once and read as a Given or
// a When alike.
/// Turns database access off for `minutes`, as the script does.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[given(regex = r"^database access is turned off for (-?[\d.]+) minutes$")]
#[when(regex = r"^database access is turned off for (-?[\d.]+) minutes$")]
async fn turned_off(world: &mut Access, minutes: f64) {
    let result = world.writer().turn_off(minutes, world.now(), None).await;
    world.outcome(result);
}

/// Turns database access off for `minutes`, telling readers `words`.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[given(
    regex = r#"^database access is turned off for (-?[\d.]+) minutes with the words "([^"]*)"$"#
)]
#[when(
    regex = r#"^database access is turned off for (-?[\d.]+) minutes with the words "([^"]*)"$"#
)]
async fn turned_off_with_words(world: &mut Access, minutes: f64, words: String) {
    let result = world
        .writer()
        .turn_off(minutes, world.now(), Some(&words))
        .await;
    world.outcome(result);
}

/// Turns database access off for `minutes`, with words `characters` long.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[when(regex = r"^database access is turned off for (\d+) minutes with (\d+) characters of words$")]
async fn turned_off_with_so_many_words(world: &mut Access, minutes: f64, characters: usize) {
    let words = "w".repeat(characters);
    let result = world
        .writer()
        .turn_off(minutes, world.now(), Some(&words))
        .await;
    world.outcome(result);
}

/// Turns database access off for `minutes`, unless it is off already.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[when(regex = r"^database access is turned off for (-?[\d.]+) minutes unless it is off already$")]
async fn turned_off_unless_off(world: &mut Access, minutes: f64) {
    let result = world
        .writer()
        .turn_off_if_on(minutes, world.now(), None)
        .await;
    world.outcome(result);
}

/// Both asked of the file at once, as two people begin at the same moment, and what each was
/// refused with kept.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[when(
    regex = r"^database access is turned off for (\d+) and for (\d+) minutes at once unless it is off already$"
)]
async fn turned_off_twice_at_once(world: &mut Access, first: f64, second: f64) {
    let writer = world.writer();
    let at = world.now();
    let (one, other) = tokio::join!(
        writer.turn_off_if_on(first, at, None),
        writer.turn_off_if_on(second, at, None)
    );
    world.both_refused = [one, other]
        .into_iter()
        .map(|result| result.err().map(|failure| refusal_of(&failure)))
        .collect();
}

/// Moves the expected return to `minutes` from now.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[given(regex = r"^the expected return is moved to (-?[\d.]+) minutes from now$")]
#[when(regex = r"^the expected return is moved to (-?[\d.]+) minutes from now$")]
async fn return_moved(world: &mut Access, minutes: f64) {
    let result = world.writer().move_return(minutes, world.now(), None).await;
    world.outcome(result);
}

/// Moves the expected return to `minutes` from now, telling readers `words`.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[when(
    regex = r#"^the expected return is moved to (-?[\d.]+) minutes from now with the words "([^"]*)"$"#
)]
async fn return_moved_with_words(world: &mut Access, minutes: f64, words: String) {
    let result = world
        .writer()
        .move_return(minutes, world.now(), Some(&words))
        .await;
    world.outcome(result);
}

/// Turns database access on, as the script does.
///
/// # Panics
///
/// Where there is no database access file yet.
#[when(expr = "database access is turned on")]
async fn turned_on(world: &mut Access) {
    let result = world.writer().turn_on().await;
    world.outcome(result);
}

// A reading held part of the way through ----------------------------------------

/// Begins a reading of the file through the reader, and holds it once it has read the file.
///
/// # Panics
///
/// Where there is no database access file yet, a lock on the gate has been poisoned by a panic
/// while it was held, or the reading ends before it has read the file.
#[given(expr = "a reading of the file is held after it has read it")]
async fn a_reading_is_held(world: &mut Access) {
    let (open, waits) = oneshot::channel();
    let (has_read, read) = oneshot::channel();
    *world.gate.lock().expect("the gate") = Some((has_read, waits));
    world.open = Some(open);
    let reader = world.reader();
    // Begun and not waited for: it is in flight, and is the reading the scenario then makes a
    // change under.
    world.held = Some(tokio::spawn(async move { reader.current().await }));
    // Until it has read the file, so that the change is made after that and not before.
    read.await.expect("The reading did not read the file.");
}

/// Turns database access on through the reader, while its reading is held.
///
/// # Panics
///
/// Where there is no database access file yet.
#[when(expr = "database access is turned on through the switch that is reading")]
async fn turned_on_through_the_reader(world: &mut Access) {
    let result = world.reader().turn_on().await;
    world.outcome(result);
}

/// Turns database access off for half an hour through the reader, while its reading is held.
///
/// # Panics
///
/// Where there is no database access file yet, or a lock on the moment has been poisoned by a
/// panic while it was held.
#[when(expr = "database access is turned off through the switch that is reading")]
async fn turned_off_through_the_reader(world: &mut Access) {
    let result = world.reader().turn_off(30.0, world.now(), None).await;
    world.outcome(result);
}

/// Lets the held reading go on, and waits for it to end.
///
/// # Panics
///
/// Where the held reading panicked.
#[when(expr = "the held reading is let go")]
async fn the_held_reading_is_let_go(world: &mut Access) {
    if let Some(open) = world.open.take() {
        let _ = open.send(());
    }
    if let Some(held) = world.held.take() {
        held.await.expect("the held reading");
    }
}

/// Reads database access through the reader, as the site does.
///
/// # Panics
///
/// Where there is no database access file yet.
#[given(expr = "database access is read")]
#[when(expr = "database access is read")]
async fn database_access_is_read(world: &mut Access) {
    world.state = Some(world.reader().current().await);
}

// What was read ------------------------------------------------------------------

/// Checks database access was read to be on.
///
/// # Panics
///
/// Where database access has not been read, or was read to be off.
#[then(expr = "database access is on")]
fn database_access_is_on(world: &mut Access) {
    assert_eq!(world.state(), &DatabaseAccessState::On);
}

/// Checks database access was read to be off.
///
/// # Panics
///
/// Where database access has not been read, or was read to be on.
#[then(expr = "database access is off")]
fn database_access_is_off(world: &mut Access) {
    assert!(world.state().is_off(), "Database access is on.");
}

/// Checks access was read to be expected back at `written`.
///
/// # Panics
///
/// Where database access has not been read, was read to be on, or is expected back at another
/// moment; or where `written` is not a moment as the features write one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access is expected back at {string}")]
fn expected_back_at(world: &mut Access, written: String) {
    let DatabaseAccessState::Off {
        expected_back_at, ..
    } = world.state()
    else {
        panic!("Database access is on.");
    };
    assert_eq!(*expected_back_at, moment(&written));
}

/// Checks access was read to have been turned off at `written`.
///
/// # Panics
///
/// Where database access has not been read, was read to be on, or was turned off at another
/// moment; or where `written` is not a moment as the features write one.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access was turned off at {string}")]
fn turned_off_at(world: &mut Access, written: String) {
    let DatabaseAccessState::Off { turned_off_at, .. } = world.state() else {
        panic!("Database access is on.");
    };
    assert_eq!(*turned_off_at, moment(&written));
}

/// Checks readers are told `said` while access is off.
///
/// # Panics
///
/// Where database access has not been read, was read to be on, or tells readers something else.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "readers are told {string}")]
fn readers_are_told(world: &mut Access, said: String) {
    let DatabaseAccessState::Off { words, .. } = world.state() else {
        panic!("Database access is on.");
    };
    assert_eq!(words.as_deref(), Some(said.as_str()));
}

/// Checks readers are told the usual sentence, there being no words of the scenario's own.
///
/// # Panics
///
/// Where database access has not been read, was read to be on, or has words of its own.
#[then(expr = "readers are told the usual sentence")]
fn readers_are_told_the_usual_sentence(world: &mut Access) {
    let DatabaseAccessState::Off { words, .. } = world.state() else {
        panic!("Database access is on.");
    };
    assert_eq!(words, &None);
}

/// Checks the last change was not refused.
///
/// # Panics
///
/// Where the last change was refused.
#[then(expr = "it is not refused")]
fn it_is_not_refused(world: &mut Access) {
    assert_eq!(world.refused, None);
}

/// Checks the last change was refused with `code`.
///
/// # Panics
///
/// Where the last change was not refused, or was refused with another code.
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Access, code: String) {
    assert_eq!(world.refused, Some(code));
}

/// Checks exactly one of the two changes made at once was refused, with `code`.
///
/// # Panics
///
/// Where neither or both were refused, or the one was refused with another code.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "one of the two is refused with {string}")]
fn one_of_the_two_is_refused_with(world: &mut Access, code: String) {
    let refused: Vec<&String> = world.both_refused.iter().flatten().collect();
    assert_eq!(refused, vec![&code], "Not exactly one was refused.");
}

/// Checks a fault was logged.
///
/// # Panics
///
/// Where no fault was logged, or a lock on the faults has been poisoned by a panic while it was
/// held.
#[then(expr = "a fault is logged")]
fn a_fault_is_logged(world: &mut Access) {
    assert!(
        !world.faults.lock().expect("the faults").is_empty(),
        "No fault was logged."
    );
}

/// Checks `count` faults were logged.
///
/// # Panics
///
/// Where another number of faults was logged, or a lock on the faults has been poisoned by a
/// panic while it was held.
#[then(regex = r"^(\d+) faults? (?:is|are) logged$")]
fn so_many_faults_are_logged(world: &mut Access, count: usize) {
    assert_eq!(world.faults.lock().expect("the faults").len(), count);
}

/// Checks the file was read once.
///
/// # Panics
///
/// Where the file was read another number of times.
#[then(expr = "the file was read once")]
fn the_file_was_read_once(world: &mut Access) {
    assert_eq!(world.reads.load(Ordering::SeqCst), 1);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. A scenario's folder is
    // taken away once it is over, whether it passed or not.
    Access::cucumber()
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
            "/../../../specs/rust/infrastructure/file_database_access.feature"
        ))
        .await;
}
