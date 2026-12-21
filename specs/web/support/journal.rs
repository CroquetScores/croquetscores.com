//! The journal the site's log is read from, which the scenarios keep as a journal keeps the
//! service's output on the server: every line the site says, on its standard output or its
//! standard error, is taken into it as it is heard, and the site reads it back with the program
//! that stands in for `journalctl`, which it is told to run instead. The program is copied into a
//! folder of the run's own, and answers the file `journal.jsonl` beside it, the entries a line each
//! as `journalctl --output=json` writes them, the oldest first.
//!
//! The journal is emptied as each scenario begins, as the site forgets what the last one left, so
//! that a scenario reads only what it and its site wrote. A scenario that needs an entry no page
//! makes the site write puts one in as the journal would hold it, and nothing of the site's code is
//! named to do it: the line is the logger's as an operator reading the journal sees it.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// The journal's file, how many entries it has been given, which names the next, and whether a
/// scenario has taken it away.
struct Journal {
    file: PathBuf,
    held: u64,
    away: bool,
}

static JOURNAL: Mutex<Option<Journal>> = Mutex::new(None);

/// Now, in microseconds since 1970, as the journal says when it took an entry.
fn now_in_microseconds() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a moment after 1970")
            .as_micros(),
    )
    .expect("a moment in range")
}

/// Puts the program `stand_in` and an empty journal in `folder`, and answers what the site is to
/// run as `journalctl`.
///
/// # Panics
///
/// Where the folder cannot be made, or the program cannot be copied into it.
pub fn place(folder: &Path, stand_in: &Path) -> PathBuf {
    let folder = folder.join("journal");
    std::fs::create_dir_all(&folder).expect("a folder for the journal");
    let program = folder.join(stand_in.file_name().expect("the stand-in's name"));
    std::fs::copy(stand_in, &program).expect("the stand-in copied beside its journal");
    let file = folder.join("journal.jsonl");
    std::fs::write(&file, "").expect("an empty journal");
    *JOURNAL.lock().expect("the journal") = Some(Journal {
        file,
        held: 0,
        away: false,
    });
    program
}

/// Has the journal take `message`, as it takes a line of the service's, at `taken_at`
/// microseconds since 1970. Nothing, where no journal has been placed.
///
/// # Panics
///
/// Where the journal's file cannot be written.
fn take(message: &str, taken_at: i64) {
    let mut journal = JOURNAL.lock().expect("the journal");
    // Nothing is taken while the journal is away: the site goes on writing, and the request that
    // reads the log writes its own lines first, which would otherwise bring it back.
    let Some(journal) = journal.as_mut().filter(|journal| !journal.away) else {
        return;
    };
    journal.held += 1;
    let entry = json!({
        "__CURSOR": format!("s=web;i={:x}", journal.held),
        "__REALTIME_TIMESTAMP": taken_at.to_string(),
        "MESSAGE": message,
    });
    OpenOptions::new()
        .append(true)
        .open(&journal.file)
        .and_then(|mut file| file.write_all(format!("{entry}\n").as_bytes()))
        .expect("the journal written");
}

/// Has the journal take a line the site said, now.
pub fn hear(line: &str) {
    take(line, now_in_microseconds());
}

/// Has the journal take `line`, as the site would have written it, at `taken_at` milliseconds
/// since 1970.
pub fn hold(line: &str, taken_at: i64) {
    take(line, taken_at * 1000);
}

/// Empties the journal, as each scenario begins, and brings it back where the last scenario took it
/// away. Nothing, where no journal has been placed.
///
/// # Panics
///
/// Where the journal's file cannot be written.
pub fn empty() {
    if let Some(journal) = JOURNAL.lock().expect("the journal").as_mut() {
        std::fs::write(&journal.file, "").expect("the journal emptied");
        journal.away = false;
    }
}

/// Takes the journal away, so that reading it fails as it does where there is no journal of the
/// site's, until the scenario ends.
///
/// # Panics
///
/// Where there is no journal, or its file cannot be removed.
pub fn take_away() {
    let mut journal = JOURNAL.lock().expect("the journal");
    let journal = journal.as_mut().expect("There is no journal.");
    journal.away = true;
    std::fs::remove_file(&journal.file).expect("the journal taken away");
}

/// Every line the journal holds that is an object, as the site's logger writes one, oldest first.
///
/// # Panics
///
/// Where the journal's file cannot be read.
pub fn lines() -> Vec<Value> {
    let journal = JOURNAL.lock().expect("the journal");
    let Some(journal) = journal.as_ref() else {
        return Vec::new();
    };
    std::fs::read_to_string(&journal.file)
        .unwrap_or_default()
        .lines()
        .filter_map(|entry| serde_json::from_str::<Value>(entry).ok())
        .filter_map(|entry| {
            entry
                .get("MESSAGE")
                .and_then(Value::as_str)
                .and_then(|message| serde_json::from_str::<Value>(message).ok())
        })
        .filter(Value::is_object)
        .collect()
}
