//! The steps of `cli/rebuild_read_models.feature`: the script that makes the read models again, run
//! as its own function with the arguments as the command line would give them, a rebuild that takes
//! as long as the scenario says, evenly over its events, and a clock the scenario moves. The
//! switch is a file of the scenario's own, with a switch that reads it as the site does and another
//! that the script writes with, so that what is read is what the script left in the file. What
//! happened is kept in order, so that the order is what is asserted. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::database::database_access::{
    DatabaseAccess, DatabaseAccessState,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::cli::Exit;
use croquetscores_infrastructure::cli::rebuild_read_models::{
    ScriptWorld, run_rebuild_read_models,
};
use croquetscores_infrastructure::database::file_database_access::{
    FileDatabaseAccess, FileDatabaseAccessOptions,
};
use croquetscores_infrastructure::read_models::rebuild::{
    RebuildProgress, Rebuilding, StreamsAndEvents,
};
use cucumber::{World, given, then, when};

/// The moment a scenario starts at, where it names none.
const STARTS_AT: &str = "2026-10-13T10:00:00.000Z";
/// How many streams the rebuild says it has done at a time, as the rebuild of the site does.
const STREAMS_TO_A_READ: u64 = 100;

/// Something that happened in the run, in the order it did.
#[derive(Debug, Clone, PartialEq)]
enum Happened {
    Said { line: String, at: i64 },
    Waited(Duration),
    Began,
    Ended,
}

/// What the scenario's rebuild found and did, kept where the script's collaborators can add to it.
#[derive(Debug, Default)]
struct Record {
    happened: Vec<Happened>,
    calls: u32,
    /// What the site would have found of its switch as the read models began to be touched.
    access_was_off: Option<bool>,
    expected_back_at: Option<ReadOnlyDate>,
    /// Each different moment the site was expected back at, as it was found. The first is what it
    /// was turned off with, and not a move.
    returns: Vec<ReadOnlyDate>,
    /// How many streams were said to be done when the return was first moved.
    first_moved_at_done: Option<u64>,
    /// How many times the script asked for the return to be moved, whether or not it could be.
    moves_asked: usize,
}

/// The scenario's clock, shared with what the script is given.
type Moment = Arc<Mutex<ReadOnlyDate>>;
/// What is kept of the run, shared with what the script is given.
type Kept = Arc<Mutex<Record>>;

/// The moment `written` says.
///
/// # Panics
///
/// Where `written` is not a moment, which is a fault in the scenario.
fn moment(written: &str) -> ReadOnlyDate {
    ReadOnlyDate::from_str(written).expect("a moment")
}

/// What the scenario's clock says now.
///
/// # Panics
///
/// Where a lock on the clock has been poisoned by a panic while it was held.
fn now_of(moment: &Moment) -> ReadOnlyDate {
    *moment.lock().expect("the moment")
}

/// What has been kept of the run, held for as long as the answer is.
///
/// # Panics
///
/// Where a lock on what is kept has been poisoned by a panic while it was held.
fn record(kept: &Kept) -> MutexGuard<'_, Record> {
    kept.lock().expect("the record")
}

/// What the rebuild is to be, as the scenario says.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a switch a scenario sets on its own, not a state of one thing"
)]
#[derive(Debug, Clone)]
struct ToBe {
    takes: f64,
    /// How long counting the streams takes, before the rebuild says how many there are.
    counting: i64,
    streams: u64,
    /// How many events a stream holds, where the scenario says nothing of the first streams.
    each_holds: u64,
    /// How many of the first streams hold how many events each, where the scenario says.
    first_hold: Option<(u64, u64)>,
    /// How many of the first streams take how many milliseconds, where the scenario says, the rest
    /// of the time being spread over the events of the rest.
    first_take: Option<(u64, f64)>,
    fails: bool,
    somebody_turns_it_on: bool,
    return_fails: bool,
    on_fails: bool,
}

impl Default for ToBe {
    fn default() -> Self {
        Self {
            takes: 10.0 * 60.0 * 1000.0,
            counting: 0,
            streams: 100,
            each_holds: 5,
            first_hold: None,
            first_take: None,
            fails: false,
            somebody_turns_it_on: false,
            return_fails: false,
            on_fails: false,
        }
    }
}

/// What a scenario of the rebuild script knows: the switch's file, the clock, the rebuild it is to
/// be, what was kept of the run, and how it ended.
#[derive(Debug, World)]
struct RebuildScript {
    /// The folder the file is in, removed after the scenario.
    folder: Option<PathBuf>,
    moment: Moment,
    reader: Option<Arc<FileDatabaseAccess>>,
    writer: Option<Arc<FileDatabaseAccess>>,
    to_be: ToBe,
    kept: Kept,
    exit: Option<Exit>,
    /// What the reader read after the script was run.
    state: Option<DatabaseAccessState>,
}

impl Default for RebuildScript {
    /// A script that has not been run, with the clock at the moment every scenario starts at.
    ///
    /// # Panics
    ///
    /// Never in practice: the moment every scenario starts at is written as a moment.
    fn default() -> Self {
        Self {
            folder: None,
            moment: Arc::new(Mutex::new(moment(STARTS_AT))),
            reader: None,
            writer: None,
            to_be: ToBe::default(),
            kept: Kept::default(),
            exit: None,
            state: None,
        }
    }
}

/// The switch as the script is given it, failing where the scenario says.
struct AsGiven {
    writer: Arc<FileDatabaseAccess>,
    kept: Kept,
    return_fails: bool,
    on_fails: bool,
}

#[async_trait]
impl DatabaseAccess for AsGiven {
    async fn current(&self) -> DatabaseAccessState {
        self.writer.current().await
    }

    async fn turn_off(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        self.writer.turn_off(minutes, at, words).await
    }

    async fn turn_off_if_on(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        self.writer.turn_off_if_on(minutes, at, words).await
    }

    /// Moves when the site is expected back, or fails as the scenario said it would, counting
    /// each time it is asked.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    async fn move_return(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        record(&self.kept).moves_asked += 1;
        if self.return_fails {
            return Err("The disk is full.".into());
        }
        self.writer.move_return(minutes, at, words).await
    }

    async fn turn_on(&self) -> Result<(), Failure> {
        if self.on_fails {
            return Err("The file could not be removed.".into());
        }
        self.writer.turn_on().await
    }
}

/// The world the script runs in: a clock the scenario moves, a wait that moves it rather than
/// waiting, and what is said kept with the moment it was said at.
struct Clocked {
    moment: Moment,
    kept: Kept,
}

#[async_trait]
impl ScriptWorld for Clocked {
    /// What the scenario's clock says now.
    ///
    /// # Panics
    ///
    /// Where a lock on the clock has been poisoned by a panic while it was held.
    fn now(&self) -> ReadOnlyDate {
        now_of(&self.moment)
    }

    /// Waits `duration`, which here moves the scenario's clock on by that much instead.
    ///
    /// # Panics
    ///
    /// Where a lock on the clock or on what is kept has been poisoned by a panic while it was
    /// held. Never otherwise in practice: a wait the script asks for is a few minutes, far from
    /// where the milliseconds or the moment would run out.
    async fn wait(&self, duration: Duration) {
        record(&self.kept).happened.push(Happened::Waited(duration));
        let mut moment = self.moment.lock().expect("the moment");
        let waited = i64::try_from(duration.as_millis()).expect("a wait");
        *moment = ReadOnlyDate::from_millis(moment.to_millis() + waited).expect("a moment");
    }

    /// Says `line`, which here is kept with the moment it was said at.
    ///
    /// # Panics
    ///
    /// Where a lock on the clock or on what is kept has been poisoned by a panic while it was
    /// held.
    fn say(&self, line: &str) {
        let at = now_of(&self.moment).to_millis();
        record(&self.kept).happened.push(Happened::Said {
            line: line.to_owned(),
            at,
        });
    }
}

impl ToBe {
    /// How many events the stream `place`, counted from one, holds.
    fn holds(&self, place: u64) -> u64 {
        match self.first_hold {
            Some((first, each)) if place <= first => each,
            _ => self.each_holds,
        }
    }

    /// How many events the first `streams` hold between them.
    fn events_of(&self, streams: u64) -> u64 {
        (1..=streams).map(|place| self.holds(place)).sum()
    }

    /// How many milliseconds after it began the rebuild has done `events` of them, the time spread
    /// evenly over the events, or over those of the first streams and of the rest apart where the
    /// scenario says the first take a time of their own.
    #[expect(
        clippy::cast_precision_loss,
        reason = "what a scenario says a rebuild takes is minutes, over far fewer events than a \
                  double holds exactly"
    )]
    fn when_done(&self, events: u64, of: u64) -> f64 {
        let Some((first, taking)) = self.first_take else {
            return self.takes * events as f64 / of as f64;
        };
        let theirs = self.events_of(first);
        if events <= theirs {
            taking * events as f64 / theirs as f64
        } else {
            taking + (self.takes - taking) * (events - theirs) as f64 / (of - theirs) as f64
        }
    }
}

/// A rebuild that takes as long as the scenario says, evenly over its events, saying how far it has
/// got as each hundred streams is done and moving the clock to when it was.
struct TakesAsLongAsSaid {
    to_be: ToBe,
    writer: Arc<FileDatabaseAccess>,
    moment: Moment,
    kept: Kept,
}

impl TakesAsLongAsSaid {
    /// What the site would be told now, kept where it changes.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    async fn note_the_return(&self, done: u64) {
        let DatabaseAccessState::Off {
            expected_back_at, ..
        } = self.writer.current().await
        else {
            return;
        };
        let mut kept = record(&self.kept);
        if kept.returns.last() != Some(&expected_back_at) {
            kept.returns.push(expected_back_at);
            if kept.returns.len() == 2 {
                kept.first_moved_at_done = Some(done);
            }
        }
    }
}

#[async_trait]
impl Rebuilding for TakesAsLongAsSaid {
    /// Rebuilds the read models, which here takes as long as the scenario said, evenly over its
    /// events, saying how far it has got as each hundred streams is done and moving the clock to
    /// when it was.
    ///
    /// # Panics
    ///
    /// Where a lock on the clock or on what is kept has been poisoned by a panic while it was
    /// held. Where the scenario has somebody turn database access on part of the way through, and
    /// the file cannot be removed. Never otherwise in practice: what the scenario says it takes is
    /// a matter of minutes, far from where a moment runs out.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "what a scenario says a rebuild takes is minutes, far from where a whole number of \
                  milliseconds runs out"
    )]
    async fn rebuild(&self, progress: &mut dyn RebuildProgress) -> Result<u64, Failure> {
        record(&self.kept).calls += 1;
        // Counting the streams takes time, which is not the rebuild's.
        {
            let mut moment = self.moment.lock().expect("the moment");
            *moment = ReadOnlyDate::from_millis(moment.to_millis() + self.to_be.counting)
                .expect("a moment");
        }
        let events = self.to_be.events_of(self.to_be.streams);
        progress
            .counted(StreamsAndEvents {
                streams: self.to_be.streams,
                events,
            })
            .await;
        // The read models are touched from here, and what the site would find of its switch is
        // read as they are.
        let state = self.writer.current().await;
        {
            let mut kept = record(&self.kept);
            kept.happened.push(Happened::Began);
            kept.access_was_off = Some(state.is_off());
            if let DatabaseAccessState::Off {
                expected_back_at, ..
            } = state
            {
                kept.expected_back_at = Some(expected_back_at);
            }
        }
        // What it was turned off with, so that a move is seen as one.
        self.note_the_return(0).await;
        if self.to_be.fails {
            return Err("The database went away.".into());
        }
        let started_at = now_of(&self.moment).to_millis();
        let mut completed = StreamsAndEvents::default();
        for done in 1..=self.to_be.streams {
            completed.streams = done;
            completed.events += self.to_be.holds(done);
            if done % STREAMS_TO_A_READ == 0 || done == self.to_be.streams {
                // Cut to the millisecond, as a moment is kept.
                let at = started_at + self.to_be.when_done(completed.events, events).trunc() as i64;
                *self.moment.lock().expect("the moment") =
                    ReadOnlyDate::from_millis(at).expect("a moment");
                let said_before = record(&self.kept).happened.len();
                progress.done(completed).await;
                // Looked at only when something was said, since nothing else can have moved it.
                if record(&self.kept).happened.len() != said_before {
                    self.note_the_return(done).await;
                }
            }
            if self.to_be.somebody_turns_it_on && done == 150 {
                self.writer.turn_on().await.expect("turned on");
            }
        }
        record(&self.kept).happened.push(Happened::Ended);
        Ok(events)
    }
}

impl RebuildScript {
    /// What the scenario's clock says now.
    ///
    /// # Panics
    ///
    /// Where a lock on the clock has been poisoned by a panic while it was held.
    fn now(&self) -> ReadOnlyDate {
        now_of(&self.moment)
    }

    /// What writes the database access file.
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

    /// What has been kept of the run, held for as long as the answer is.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn record(&self) -> MutexGuard<'_, Record> {
        record(&self.kept)
    }

    /// Every line the script said, in order.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn said(&self) -> Vec<String> {
        self.record()
            .happened
            .iter()
            .filter_map(|each| match each {
                Happened::Said { line, .. } => Some(line.clone()),
                _ => None,
            })
            .collect()
    }

    /// Everything the script said, a line to each thing.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn all_said(&self) -> String {
        self.said().join("\n")
    }

    /// Whether the script said `words` in any line. Lower case on both sides, so that the step says
    /// what was said and not where its capitals fell.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn says(&self, words: &str) -> bool {
        let words = words.to_lowercase();
        self.said()
            .iter()
            .any(|line| line.to_lowercase().contains(&words))
    }

    /// How the script ended.
    ///
    /// # Panics
    ///
    /// Where the script has not been run yet.
    fn exit(&self) -> Exit {
        self.exit.expect("The script has not been run.")
    }

    /// What the reader read of database access after the script was run.
    ///
    /// # Panics
    ///
    /// Where database access has not been read yet.
    fn state(&self) -> &DatabaseAccessState {
        self.state
            .as_ref()
            .expect("Database access has not been read.")
    }

    /// Where each happened, by its place in what happened.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn place_of(&self, wanted: impl Fn(&Happened) -> bool) -> Option<usize> {
        self.record().happened.iter().position(wanted)
    }

    /// Each update the script said, by its place in what happened and the moment it was said at.
    ///
    /// # Panics
    ///
    /// Where a lock on what is kept has been poisoned by a panic while it was held.
    fn updates_at(&self) -> Vec<(usize, i64)> {
        self.record()
            .happened
            .iter()
            .enumerate()
            .filter_map(|(place, each)| match each {
                Happened::Said { line, at } if is_update(line) => Some((place, *at)),
                _ => None,
            })
            .collect()
    }
}

/// Whether `line` is an update of how far the rebuild has come.
fn is_update(line: &str) -> bool {
    line.contains(" completed")
}

// The scene -------------------------------------------------------------------

/// Makes a folder of the scenario's own for the database access file, with a switch that reads it
/// as the site does and another that the script writes with.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder.
#[given(expr = "a database access file that does not exist")]
fn a_file_that_does_not_exist(world: &mut RebuildScript) {
    let folder = std::env::temp_dir().join(format!("rebuild-read-models-{}", uuid::Uuid::new_v4()));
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

/// Sets the scenario's clock to `written`.
///
/// # Panics
///
/// Where `written` is not a moment, or a lock on the clock has been poisoned by a panic while it
/// was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut RebuildScript, written: String) {
    *world.moment.lock().expect("the moment") = moment(&written);
}

/// Turns database access off for `minutes` minutes from now.
///
/// # Panics
///
/// Where there is no database access file yet, the file cannot be written, or a lock on the clock
/// has been poisoned by a panic while it was held.
#[given(expr = "database access is turned off for {int} minutes")]
async fn turned_off(world: &mut RebuildScript, minutes: u32) {
    world
        .writer()
        .turn_off(f64::from(minutes), world.now(), None)
        .await
        .expect("Database access was not turned off.");
}

/// Has the rebuild take `amount` of `unit`, over `streams` streams where the step says how many.
///
/// # Panics
///
/// Where the number of streams is more than a `u64` holds, which no scenario says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the rebuild takes (\d+) (minutes|seconds|milliseconds)(?: over (\d+) streams?)?$"
)]
fn the_rebuild_takes(world: &mut RebuildScript, amount: f64, unit: String, streams: String) {
    world.to_be.takes = amount
        * match unit.as_str() {
            "minutes" => 60_000.0,
            "seconds" => 1000.0,
            _ => 1.0,
        };
    if !streams.is_empty() {
        world.to_be.streams = streams.parse().expect("a number of streams");
    }
}

/// Has counting the streams take `seconds` seconds before the rebuild says how many there are.
///
/// # Panics
///
/// Never in practice: only where `seconds` is more than an `i64` of milliseconds can hold, which no
/// scenario says.
#[given(expr = "counting the streams takes {int} seconds")]
fn counting_takes(world: &mut RebuildScript, seconds: i64) {
    world.to_be.counting = seconds * 1000;
}

#[given(expr = "somebody turns database access on during the rebuild")]
fn somebody_turns_it_on(world: &mut RebuildScript) {
    world.to_be.somebody_turns_it_on = true;
}

#[given(expr = "writing the expected return fails")]
fn writing_the_return_fails(world: &mut RebuildScript) {
    world.to_be.return_fails = true;
}

#[given(expr = "turning access on fails")]
fn turning_on_fails(world: &mut RebuildScript) {
    world.to_be.on_fails = true;
}

#[given(expr = "the rebuild fails")]
fn the_rebuild_fails(world: &mut RebuildScript) {
    world.to_be.fails = true;
}

#[given(regex = r"^each stream holds (\d+) events?$")]
fn each_stream_holds(world: &mut RebuildScript, events: u64) {
    world.to_be.each_holds = events;
}

#[given(regex = r"^the first (\d+) streams hold (\d+) events? each$")]
fn the_first_hold(world: &mut RebuildScript, streams: u64, events: u64) {
    world.to_be.first_hold = Some((streams, events));
}

#[given(regex = r"^the first (\d+) streams take (\d+) minutes?$")]
fn the_first_take(world: &mut RebuildScript, streams: u64, minutes: f64) {
    world.to_be.first_take = Some((streams, minutes * 60_000.0));
}

// Running it ------------------------------------------------------------------

// The words are split where the command line would split them.
/// Runs the rebuild script with the arguments `given` says, then reads database access as the site
/// would.
///
/// # Panics
///
/// Where there is no database access file yet, the switch could not be changed, or a lock on the
/// clock or on what is kept has been poisoned by a panic while it was held, as the script's
/// collaborators say; or where the scenario has somebody turn database access on part of the way
/// through and the file cannot be removed.
#[when(expr = "the rebuild script is run with {string}")]
async fn run_with(world: &mut RebuildScript, given: String) {
    let args: Vec<String> = given.split_whitespace().map(str::to_owned).collect();
    let access = AsGiven {
        writer: world.writer(),
        kept: Arc::clone(&world.kept),
        return_fails: world.to_be.return_fails,
        on_fails: world.to_be.on_fails,
    };
    let rebuilding = TakesAsLongAsSaid {
        to_be: world.to_be.clone(),
        writer: world.writer(),
        moment: Arc::clone(&world.moment),
        kept: Arc::clone(&world.kept),
    };
    let clocked = Clocked {
        moment: Arc::clone(&world.moment),
        kept: Arc::clone(&world.kept),
    };
    world.exit = Some(
        run_rebuild_read_models(&args, &access, &rebuilding, &clocked)
            .await
            .expect("The switch could not be changed."),
    );
    // What the site would find, so that "database access is on" is about the file the script left.
    let reader = Arc::clone(world.reader.as_ref().expect("a reader"));
    world.state = Some(reader.current().await);
}

// How it ended ----------------------------------------------------------------

/// Checks the script ended in success.
///
/// # Panics
///
/// Where the script has not been run, or it ended in failure; or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the rebuild script exits with success")]
fn exits_with_success(world: &mut RebuildScript) {
    assert_eq!(world.exit(), Exit::Success, "{}", world.all_said());
}

/// Checks the script ended in failure.
///
/// # Panics
///
/// Where the script has not been run, or it ended in success; or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the rebuild script exits with failure")]
fn exits_with_failure(world: &mut RebuildScript) {
    assert_eq!(world.exit(), Exit::Failure, "{}", world.all_said());
}

// What it said ----------------------------------------------------------------

// "database access is off for 20 minutes", "the rebuild took 10.0 minutes", "there are 2,500
// streams in the event store", and the rest are sentences the script says in so many words. Three
// are not: "the minutes are needed" is said as "The minutes are needed: --minutes <minutes>.",
// "how it is used" as the usage line, and "expected return could not be moved" as "The site's
// expected return could not be moved".
/// Checks the script said `words`, or what the step's words stand for.
///
/// # Panics
///
/// Where no line the script said holds the words, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild script says (.+)$")]
fn says(world: &mut RebuildScript, words: String) {
    let wanted = match words.as_str() {
        "the minutes are needed" => "minutes are needed",
        "how it is used" => "usage:",
        _ => &words,
    };
    assert!(world.says(wanted), "The script said:\n{}", world.all_said());
}

// "how long it took" is a thing the script says as "took".
/// Checks the script did not say `words`, or what the step's words stand for.
///
/// # Panics
///
/// Where a line the script said holds the words, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild script does not say (.+)$")]
fn does_not_say(world: &mut RebuildScript, words: String) {
    let wanted = if words == "how long it took" {
        "took"
    } else {
        &words
    };
    assert!(
        !world.says(wanted),
        "The script said:\n{}",
        world.all_said()
    );
}

/// Checks the script said `count` updates.
///
/// # Panics
///
/// Where it said another number, or where a lock on what is kept has been poisoned by a panic while
/// it was held.
#[then(regex = r"^the rebuild script said (\d+) updates?$")]
fn said_updates(world: &mut RebuildScript, count: usize) {
    assert_eq!(world.updates_at().len(), count, "{}", world.all_said());
}

/// Checks the script said `count` times that the expected return could not be moved.
///
/// # Panics
///
/// Where it said so another number of times, or where a lock on what is kept has been poisoned by a
/// panic while it was held.
#[then(regex = r"^the rebuild script said the expected return could not be moved (\d+) times?$")]
fn could_not_move_said(world: &mut RebuildScript, count: usize) {
    let said = world
        .said()
        .iter()
        .filter(|line| line.contains("could not be moved"))
        .count();
    assert_eq!(said, count, "{}", world.all_said());
}

/// Checks the script said each of the things the step names, in that order.
///
/// # Panics
///
/// Where one of them was not said after the one before it, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(
    expr = "the rebuild script said, in order, that access was off, how many streams there are, the updates, that the read models were made again, how long it took, and that access was on"
)]
fn said_in_order(world: &mut RebuildScript) {
    let lines = world.said();
    let at = |wanted: &dyn Fn(&str) -> bool, from: usize| {
        lines
            .iter()
            .skip(from)
            .position(|line| wanted(line))
            .map(|place| place + from)
    };
    let mut from = 0;
    let wanted: [&dyn Fn(&str) -> bool; 6] = [
        &|line| line.contains("access is off"),
        &|line| line.contains("in the event store"),
        &|line| is_update(line),
        &|line| line.contains("made again from"),
        &|line| line.contains("took"),
        &|line| line.contains("access is on"),
    ];
    for each in wanted {
        let place = at(each, from);
        assert!(place.is_some(), "Out of order:\n{}", lines.join("\n"));
        from = place.unwrap_or_default();
    }
}

// What was done ---------------------------------------------------------------

/// Checks the rebuild was never called.
///
/// # Panics
///
/// Where it was, or where a lock on what is kept has been poisoned by a panic while it was held.
#[then(expr = "no read model was rebuilt")]
fn none_rebuilt(world: &mut RebuildScript) {
    assert_eq!(world.record().calls, 0);
}

/// Checks the rebuild was called once.
///
/// # Panics
///
/// Where it was not called, or was called more than once, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(expr = "the read models were made again")]
fn made_again(world: &mut RebuildScript) {
    assert_eq!(world.record().calls, 1);
}

/// Checks database access was off as the read models began to be touched.
///
/// # Panics
///
/// Where it was on, or they were never touched, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[then(expr = "access was off while the read models were made again")]
fn off_while_made(world: &mut RebuildScript) {
    assert_eq!(world.record().access_was_off, Some(true));
}

/// Checks the site was expected back at `written` as the read models began to be touched.
///
/// # Panics
///
/// Where `written` is not a moment, the site was expected back at another moment or none, or where
/// a lock on what is kept has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access had been turned off expected back at {string}")]
fn had_been_turned_off_until(world: &mut RebuildScript, written: String) {
    assert_eq!(world.record().expected_back_at, Some(moment(&written)));
}

/// Checks the script waited a second before the read models began to be touched.
///
/// # Panics
///
/// Where it did not wait a second, or waited after they began, or where a lock on what is kept has
/// been poisoned by a panic while it was held.
#[then(expr = "the script waited a second before the read models were made again")]
fn waited_first(world: &mut RebuildScript) {
    let waited = world.place_of(|each| *each == Happened::Waited(Duration::from_secs(1)));
    let began = world.place_of(|each| *each == Happened::Began);
    assert!(
        matches!((waited, began), (Some(waited), Some(began)) if waited < began),
        "It did not wait first."
    );
}

/// Checks the script said how many streams there are before the read models began to be touched.
///
/// # Panics
///
/// Where it did not say so, or said it after they began, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(expr = "the streams were said before the read models were made again")]
fn streams_said_first(world: &mut RebuildScript) {
    let streams = world.place_of(
        |each| matches!(each, Happened::Said { line, .. } if line.contains("in the event store")),
    );
    let began = world.place_of(|each| *each == Happened::Began);
    assert!(
        matches!((streams, began), (Some(streams), Some(began)) if streams < began),
        "The streams were not said first."
    );
}

/// Checks every update the script said was said while the read models were being made again.
///
/// # Panics
///
/// Where the rebuild never began or never ended, no update was said, or one was said before it
/// began or after it ended; or where a lock on what is kept has been poisoned by a panic while it
/// was held.
#[then(expr = "the updates were said while the read models were being made again")]
fn updates_while_made(world: &mut RebuildScript) {
    let began = world
        .place_of(|each| *each == Happened::Began)
        .expect("It began.");
    let ended = world
        .place_of(|each| *each == Happened::Ended)
        .expect("It ended.");
    let updates = world.updates_at();
    assert!(!updates.is_empty(), "There were no updates.");
    for (place, _) in updates {
        assert!(began < place && place < ended);
    }
}

// What the site would read ----------------------------------------------------

/// Checks the site would find database access on after the script.
///
/// # Panics
///
/// Where database access has not been read, or is off.
#[then(expr = "database access is on")]
fn database_access_is_on(world: &mut RebuildScript) {
    assert_eq!(world.state(), &DatabaseAccessState::On);
}

/// Checks the site would find database access off after the script.
///
/// # Panics
///
/// Where database access has not been read, or is on.
#[then(expr = "database access is off")]
fn database_access_is_off(world: &mut RebuildScript) {
    assert!(world.state().is_off(), "Database access is on.");
}

/// Checks the site would find itself expected back at `written`.
///
/// # Panics
///
/// Where database access has not been read or is on, `written` is not a moment, or the site is
/// expected back at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "access is expected back at {string}")]
fn expected_back_at(world: &mut RebuildScript, written: String) {
    let DatabaseAccessState::Off {
        expected_back_at, ..
    } = world.state()
    else {
        panic!("Database access is on.");
    };
    assert_eq!(*expected_back_at, moment(&written));
}

// The first moment is the one it was turned off with, and is not a move.
/// Checks the site's expected return was first moved to `written`.
///
/// # Panics
///
/// Where `written` is not a moment, the return was never moved or was first moved elsewhere, or
/// where a lock on what is kept has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the expected return was first moved to {string}")]
fn first_moved_to(world: &mut RebuildScript, written: String) {
    let returns = world.record().returns.clone();
    assert_eq!(
        returns.get(1),
        Some(&moment(&written)),
        "It was expected back at {returns:?}."
    );
}

// Counted as the switch is asked, so that a move to where it already was is counted too.
/// Checks the script asked for the expected return to be moved `count` times.
///
/// # Panics
///
/// Where it asked another number of times, or where a lock on what is kept has been poisoned by a
/// panic while it was held.
#[then(regex = r"^the expected return was moved (\d+) times?$")]
fn moved_times(world: &mut RebuildScript, count: usize) {
    assert_eq!(world.record().moves_asked, count);
}

/// Checks the expected return was first moved when the rebuild said `done` streams were done.
///
/// # Panics
///
/// Where it was never moved, or was first moved at another count, or where a lock on what is kept
/// has been poisoned by a panic while it was held.
#[then(expr = "the expected return was first moved when {int} streams were done")]
fn first_moved_when(world: &mut RebuildScript, done: u64) {
    assert_eq!(world.record().first_moved_at_done, Some(done));
}

/// What the runner carries out of these steps: `cli/rebuild_read_models.feature`, on the runner's
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/rebuild_read_models.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. A
                // scenario's folder is taken away once it is over, whether it passed or not.
                let writer = RebuildScript::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .after(|_, _, _, _, world| {
                        Box::pin(async move {
                            if let Some(folder) = world.and_then(|world| world.folder.take()) {
                                let _ = std::fs::remove_dir_all(folder);
                            }
                        })
                    })
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
