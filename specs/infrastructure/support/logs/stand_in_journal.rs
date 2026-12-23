//! A journal of the scenario's own, for the features about reading the server's log: a copy of the
//! program that stands in for `journalctl` (`croquetscores-journal-stand-in`), in a folder of its
//! own, with the file of entries it answers beside it. An entry is held as the journal holds one,
//! the JSON `journalctl --output=json` writes for it, so that the reader is read against what the
//! journal says and not against anything of its own. Included by the steps of the log's own
//! features and by what stands the application's server log up.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use croquetscores_domain::read_only_date::ReadOnlyDate;
use serde_json::{Value, json};

/// The program that stands in for `journalctl`, as Cargo built it beside the runner.
const STAND_IN: &str = env!("CARGO_BIN_EXE_croquetscores-journal-stand-in");

/// How many journals the run has made, so that each has a folder of its own.
static MADE: AtomicU64 = AtomicU64::new(0);

// The numbers the logger writes its levels in. Written out here and not read from the logger, so
// that a reader that read them wrongly would not agree with the lines it is read from.
/// The number the logger writes the level `severity` in, where `severity` is none for Info.
///
/// # Panics
///
/// Where `severity` names no level.
#[must_use]
pub fn level_named(severity: Option<&str>) -> i64 {
    match severity {
        None | Some("Info") => 30,
        Some("Trace") => 10,
        Some("Debug") => 20,
        Some("Warn") => 40,
        Some("Error") => 50,
        Some("Fatal") => 60,
        Some(other) => panic!("There is no severity called {other}."),
    }
}

/// A line as the site's logger writes one: how severe it is, when it was written where it says,
/// what it says, and the reference a reader was shown where it carried one.
///
/// # Panics
///
/// Where `severity` names no level.
#[must_use]
pub fn site_line(
    written_at: Option<ReadOnlyDate>,
    message: &str,
    severity: Option<&str>,
    reference: Option<&str>,
) -> String {
    let mut line = json!({ "level": level_named(severity), "msg": message });
    if let Some(written_at) = written_at {
        line["time"] = json!(written_at.to_millis());
    }
    if let Some(reference) = reference {
        line["correlationId"] = json!(reference);
    }
    line.to_string()
}

/// The journal, and the folder it is in, removed when it is dropped.
#[derive(Debug)]
pub struct StandInJournal {
    folder: PathBuf,
    program: PathBuf,
    /// How many entries it has been given, which names the next.
    held: AtomicU64,
}

impl StandInJournal {
    /// An empty journal, in a folder of its own.
    ///
    /// # Panics
    ///
    /// Where the folder cannot be made, or the program copied into it.
    #[must_use]
    pub fn create() -> Self {
        let folder = std::env::temp_dir().join(format!(
            "journal-stand-in-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the journal");
        let name = Path::new(STAND_IN)
            .file_name()
            .expect("the stand-in's name");
        let program = folder.join(name);
        std::fs::copy(STAND_IN, &program).expect("the stand-in copied beside its journal");
        std::fs::write(folder.join("journal.jsonl"), "").expect("an empty journal");
        Self {
            folder,
            program,
            held: AtomicU64::new(0),
        }
    }

    /// What is run as `journalctl` is run, to read this journal.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.program
    }

    fn file(&self) -> PathBuf {
        self.folder.join("journal.jsonl")
    }

    /// The name the journal gives the next entry it is given, as a cursor of its own.
    fn next_cursor(&self) -> String {
        format!(
            "s=stand-in;i={:x}",
            self.held.fetch_add(1, Ordering::SeqCst) + 1
        )
    }

    /// An entry holding `message` as text, taken at `taken_at`, with the journal's name for it,
    /// or `cursor` where the scenario names one.
    #[must_use]
    pub fn entry(&self, message: &str, taken_at: ReadOnlyDate, cursor: Option<&str>) -> Value {
        self.entry_holding(&json!(message), taken_at, cursor)
    }

    /// An entry holding `message` as the journal gives it, which is text or an array of bytes.
    #[must_use]
    pub fn entry_holding(
        &self,
        message: &Value,
        taken_at: ReadOnlyDate,
        cursor: Option<&str>,
    ) -> Value {
        json!({
            "__CURSOR": cursor.map_or_else(|| self.next_cursor(), str::to_owned),
            "__REALTIME_TIMESTAMP": (taken_at.to_millis() * 1000).to_string(),
            "MESSAGE": message,
        })
    }

    /// Adds `entries` to the journal, after every entry it holds already, as the journal takes them.
    ///
    /// # Panics
    ///
    /// Where the journal's file cannot be written.
    pub fn hold(&self, entries: &[Value]) {
        let mut written = String::new();
        for entry in entries {
            written.push_str(&entry.to_string());
            written.push('\n');
        }
        OpenOptions::new()
            .append(true)
            .open(self.file())
            .and_then(|mut file| file.write_all(written.as_bytes()))
            .expect("the journal written");
    }

    /// Takes the journal's file away, so that the program finds no journal and ends in failure.
    ///
    /// # Panics
    ///
    /// Where the file cannot be removed.
    pub fn take_away(&self) {
        std::fs::remove_file(self.file()).expect("the journal taken away");
    }

    /// Whether the program answered every entry it was asked for, rather than being stopped.
    #[must_use]
    pub fn was_read_to_its_end(&self) -> bool {
        self.folder.join("journal.jsonl.finished").exists()
    }

    /// What the program was last asked, an argument to each.
    ///
    /// # Panics
    ///
    /// Where it has not been asked.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        std::fs::read_to_string(self.folder.join("journal.jsonl.asked"))
            .expect("what the journal was asked")
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for StandInJournal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}
