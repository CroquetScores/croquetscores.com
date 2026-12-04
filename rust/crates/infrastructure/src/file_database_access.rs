//! Database access kept in a file the site reads without its database
//! (file_database_access.feature).
//!
//! A file that cannot be read as what it should be is access on, and is logged as a fault: a
//! switch that failed shut would take the site down for a typing mistake in a file nobody is
//! watching, and a site that is down on purpose is one somebody is watching. It is written whole to
//! a file of its own and then moved into place, so that a site reading it while it is written reads
//! the old one or the new one and never half of either.
//!
//! The file is written as the TypeScript site writes it, so that a switch thrown by either site's
//! script is seen by either site. A moment typed into it by hand in another form, as a date with no
//! time, is a fault here where the TypeScript site may read it: neither script writes one.

use std::future::Future;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use croquetscores_application::database_access::{
    DatabaseAccess, DatabaseAccessCode, DatabaseAccessRefused, DatabaseAccessState,
    MOST_MINUTES_OFF, MOST_WORDS,
};
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::trim;
use serde_json::{Map, Value};

const A_MINUTE: i64 = 60 * 1000;
const A_SECOND: i64 = 1000;

/// Where the time comes from, which is what the file is read by the second of.
pub type Clock = Arc<dyn Fn() -> ReadOnlyDate + Send + Sync>;

/// Where a fault in the file is said.
pub type FaultLog = Arc<dyn Fn(&str) + Send + Sync>;

/// How the file is read: its text, or why it could not be.
pub type ReadFile = Arc<
    dyn Fn(PathBuf) -> Pin<Box<dyn Future<Output = std::io::Result<String>> + Send>> + Send + Sync,
>;

/// What the switch is made with.
#[derive(Clone)]
pub struct FileDatabaseAccessOptions {
    /// Where the switch is kept.
    pub path: PathBuf,
    /// The moment it is now, which is what the file is read by the second of.
    pub now: Clock,
    /// Where a fault in the file is said.
    pub log: FaultLog,
    /// How the file is read. The file system, with none; given so that the scenarios can count
    /// the readings and hold one part of the way through.
    pub read_file: Option<ReadFile>,
}

// A whole number of minutes from 1 to the most, said as the code of the rule it broke.
fn ensure_minutes(minutes: f64) -> Result<i64, DatabaseAccessRefused> {
    if !minutes.is_finite() || minutes.fract() != 0.0 {
        return Err(DatabaseAccessRefused::new(
            DatabaseAccessCode::MinutesNotWhole,
            "The minutes must be a whole number.",
        ));
    }
    if minutes < 1.0 || minutes > f64::from(MOST_MINUTES_OFF) {
        return Err(DatabaseAccessRefused::new(
            DatabaseAccessCode::MinutesOutOfRange,
            format!("The minutes must be from 1 to {MOST_MINUTES_OFF}."),
        ));
    }
    // Whole and from 1 to 1440, so it is that number exactly.
    #[allow(clippy::cast_possible_truncation)]
    Ok(minutes as i64)
}

// Words that are not too long, and none where they are only spaces, which would leave a reader a
// page with a blank where the sentence was. Counted in the units the TypeScript site's strings are
// made of, so that what either site lets is what the other lets.
fn ensure_words(words: Option<&str>) -> Result<Option<String>, DatabaseAccessRefused> {
    let Some(trimmed) = words.map(trim) else {
        return Ok(None);
    };
    if trimmed.encode_utf16().count() > MOST_WORDS {
        return Err(DatabaseAccessRefused::new(
            DatabaseAccessCode::WordsTooLong,
            format!("The words must be no more than {MOST_WORDS} characters."),
        ));
    }
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

fn minutes_after(at: ReadOnlyDate, minutes: i64) -> Result<ReadOnlyDate, Failure> {
    Ok(ReadOnlyDate::from_millis(
        at.to_millis() + minutes * A_MINUTE,
    )?)
}

// The file's text for a switch that is off.
fn written(
    turned_off_at: ReadOnlyDate,
    expected_back_at: ReadOnlyDate,
    words: Option<&str>,
) -> String {
    // In the order the TypeScript site writes it, which a map would not keep.
    let mut text = format!(
        "{{\"turnedOffAt\":{},\"expectedBackAt\":{}",
        Value::from(turned_off_at.to_iso_string()),
        Value::from(expected_back_at.to_iso_string())
    );
    if let Some(words) = words {
        text.push_str(&format!(",\"words\":{}", Value::from(words)));
    }
    text.push('}');
    text
}

// What the file says, or why it is not what it should be.
fn state_of(text: &str) -> Result<DatabaseAccessState, String> {
    let fields: Map<String, Value> = match serde_json::from_str(text) {
        Ok(Value::Object(fields)) => fields,
        Ok(_) => return Err("The file is not an object.".to_owned()),
        Err(failure) => return Err(failure.to_string()),
    };
    let moment = |name: &str| {
        fields
            .get(name)
            .and_then(Value::as_str)
            .and_then(|written| ReadOnlyDate::from_iso_string(written).ok())
    };
    let (Some(turned_off_at), Some(expected_back_at)) =
        (moment("turnedOffAt"), moment("expectedBackAt"))
    else {
        return Err("The file does not say when access was turned off.".to_owned());
    };
    // Words that are not text are a fault like any other part of the file.
    let words = match fields.get("words") {
        None => None,
        Some(Value::String(words)) => (!words.is_empty()).then(|| words.clone()),
        Some(_) => return Err("The words in the file are not text.".to_owned()),
    };
    Ok(DatabaseAccessState::Off {
        turned_off_at,
        expected_back_at,
        words,
    })
}

// Beside the file, so that the move is within one folder and is whole.
fn beside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    PathBuf::from(name)
}

async fn folder_for(path: &Path) -> std::io::Result<()> {
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => tokio::fs::create_dir_all(folder).await,
        _ => Ok(()),
    }
}

#[derive(Default)]
struct Remembered {
    // What was read, and when in milliseconds.
    cached: Option<(i64, DatabaseAccessState)>,
    // Changed by every write, so that a reading begun before one is not kept after it as though it
    // were what is there.
    generation: u64,
    // The fault last logged, so that the same one is not logged again at every reading, which is
    // once a second for as long as it is there.
    last_fault: Option<String>,
}

/// Database access kept in a file.
pub struct FileDatabaseAccess {
    options: FileDatabaseAccessOptions,
    remembered: Mutex<Remembered>,
    // Held while the file is read for `current`, so that what asks at the same moment waits for
    // that reading rather than making another. What asks after a change still waits for a reading begun
    // before it, and then reads again: a file that cannot be read in good time stalls every request
    // whether or not the wait is skipped, since the reading after it is held as well.
    reading: tokio::sync::Mutex<()>,
}

// Only the path: the rest is closures, which have nothing to show.
impl std::fmt::Debug for FileDatabaseAccess {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FileDatabaseAccess")
            .field("path", &self.options.path)
            .finish_non_exhaustive()
    }
}

impl FileDatabaseAccess {
    /// A switch over the file the options name.
    #[must_use]
    pub fn new(options: FileDatabaseAccessOptions) -> Self {
        Self {
            options,
            remembered: Mutex::new(Remembered::default()),
            reading: tokio::sync::Mutex::new(()),
        }
    }

    // A lock left poisoned is taken all the same: what it holds is whole whenever it is let go
    // of, and a switch that stopped answering would stop every request with it.
    fn remembered(&self) -> MutexGuard<'_, Remembered> {
        self.remembered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    // What was read before now is not what is there.
    fn changed(&self) {
        let mut remembered = self.remembered();
        remembered.generation += 1;
        remembered.cached = None;
    }

    fn fault(&self, failure: &str, message: &str) {
        let said = format!("{message} {failure}");
        {
            let mut remembered = self.remembered();
            if remembered.last_fault.as_deref() == Some(said.as_str()) {
                return;
            }
            remembered.last_fault = Some(said.clone());
        }
        (self.options.log)(&said);
    }

    // The file as it is now.
    async fn read(&self) -> DatabaseAccessState {
        let path = self.options.path.clone();
        let text = match &self.options.read_file {
            Some(read_file) => read_file(path).await,
            None => tokio::fs::read_to_string(path).await,
        };
        let text = match text {
            Ok(text) => text,
            Err(failure) if failure.kind() == ErrorKind::NotFound => {
                self.remembered().last_fault = None;
                return DatabaseAccessState::On;
            }
            Err(failure) => {
                self.fault(
                    &failure.to_string(),
                    "Could not read the database access file.",
                );
                return DatabaseAccessState::On;
            }
        };
        match state_of(&text) {
            Ok(state) => {
                self.remembered().last_fault = None;
                state
            }
            Err(failure) => {
                self.fault(
                    &failure,
                    "The database access file is not what it should be, so access is on.",
                );
                DatabaseAccessState::On
            }
        }
    }

    async fn write(&self, text: &str) -> Result<(), Failure> {
        let path = &self.options.path;
        folder_for(path).await?;
        let beside = beside(path);
        let written = async {
            tokio::fs::write(&beside, text).await?;
            tokio::fs::rename(&beside, path).await
        }
        .await;
        if written.is_err() {
            let _ = tokio::fs::remove_file(&beside).await;
        }
        written?;
        self.changed();
        Ok(())
    }
}

#[async_trait]
impl DatabaseAccess for FileDatabaseAccess {
    async fn current(&self) -> DatabaseAccessState {
        // Within the second either side, so that a clock that steps back does not keep what it read
        // for as long as it is behind.
        let fresh = |remembered: &Remembered, now: i64| {
            remembered
                .cached
                .as_ref()
                .filter(|(at, _)| (now - at).abs() < A_SECOND)
                .map(|(_, state)| state.clone())
        };
        let now = (self.options.now)().to_millis();
        if let Some(state) = fresh(&self.remembered(), now) {
            return state;
        }
        let _reading = self.reading.lock().await;
        // Read by whatever held the lock before, while this waited.
        if let Some(state) = fresh(&self.remembered(), now) {
            return state;
        }
        let generation = self.remembered().generation;
        let state = self.read().await;
        let mut remembered = self.remembered();
        // Not kept where a change was made while it was being read.
        if generation == remembered.generation {
            remembered.cached = Some((now, state.clone()));
        }
        state
    }

    async fn turn_off(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        let minutes = ensure_minutes(minutes)?;
        let kept = ensure_words(words)?;
        self.write(&written(at, minutes_after(at, minutes)?, kept.as_deref()))
            .await
    }

    async fn turn_off_if_on(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        let minutes = ensure_minutes(minutes)?;
        let kept = ensure_words(words)?;
        let path = &self.options.path;
        folder_for(path).await?;
        let beside = beside(path);
        let outcome: Result<(), Failure> = async {
            tokio::fs::write(
                &beside,
                written(at, minutes_after(at, minutes)?, kept.as_deref()),
            )
            .await?;
            // Made as a link, which is refused where the file is there, in the one step that
            // decides: two that begin at once are not both let.
            match tokio::fs::hard_link(&beside, path).await {
                Ok(()) => Ok(()),
                Err(failure) if failure.kind() == ErrorKind::AlreadyExists => {
                    // There is a file. A file that is access off is somebody's maintenance. One
                    // that cannot be read as that is access on, as the site reads it, and is
                    // replaced.
                    if self.read().await.is_off() {
                        return Err(DatabaseAccessRefused::new(
                            DatabaseAccessCode::AlreadyOff,
                            "Database access is off already.",
                        )
                        .into());
                    }
                    tokio::fs::rename(&beside, path).await?;
                    Ok(())
                }
                Err(failure) => Err(failure.into()),
            }
        }
        .await;
        let _ = tokio::fs::remove_file(&beside).await;
        outcome?;
        self.changed();
        Ok(())
    }

    async fn move_return(
        &self,
        minutes: f64,
        at: ReadOnlyDate,
        words: Option<&str>,
    ) -> Result<(), Failure> {
        let minutes = ensure_minutes(minutes)?;
        // Some(None) is words given as nothing, which take away the ones there were.
        let given = match words {
            None => None,
            Some(words) => Some(ensure_words(Some(words))?),
        };
        // Read afresh: what is moved is what is there, not what was there a moment ago.
        let DatabaseAccessState::Off {
            turned_off_at,
            words: were,
            ..
        } = self.read().await
        else {
            return Err(DatabaseAccessRefused::new(
                DatabaseAccessCode::NotOff,
                "Database access is not off.",
            )
            .into());
        };
        let words = given.unwrap_or(were);
        self.write(&written(
            turned_off_at,
            minutes_after(at, minutes)?,
            words.as_deref(),
        ))
        .await
    }

    async fn turn_on(&self) -> Result<(), Failure> {
        match tokio::fs::remove_file(&self.options.path).await {
            Ok(()) => {}
            Err(failure) if failure.kind() == ErrorKind::NotFound => {}
            Err(failure) => return Err(failure.into()),
        }
        self.changed();
        Ok(())
    }
}
