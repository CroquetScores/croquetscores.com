//! What stands in for `journalctl`, where the site's log is to be read and there is no journal of
//! the site's to read it from (`journal_server_log.feature`): in the scenarios, and in development
//! where `JOURNALCTL` names this program.
//!
//! The journal it stands in for is the file `journal.jsonl` in the folder the program is in, of the
//! entries the journal would answer, each the JSON `journalctl --output=json` writes for one, on a
//! line of its own, the oldest first. Beside the program and not named by a setting, so that a copy
//! of the program in a folder of its own is a journal of its own, however many are read at once:
//! the program is what the site and the scenarios are told to run, and they are told nothing else.
//!
//! It answers the entries as `journalctl` does, newest first where it is asked for `--reverse`,
//! only those the journal took at or after the moment `--since=@<seconds>` names and at or before
//! the one `--until=@<seconds>` names, and only those past the entry `--after-cursor=<name>` names,
//! the way it is read. It refuses `--since` and `--after-cursor` together, and a moment before 1970,
//! as `journalctl` does. Every other argument is taken and not acted on, since what it would change
//! is what the file already holds.
//!
//! Beside the file it leaves two others, so that a scenario can see what it was asked and how far
//! it was read: `journal.jsonl.asked`, its arguments a line each, written before it answers, and
//! `journal.jsonl.finished`, written once it has answered every entry, which is never written where
//! whoever read the answer stopped it before the end.
//!
//! Where the file is not there it says so on its standard error and ends in failure, as
//! `journalctl` does where it can find no journal.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

// The journal's name for an entry.
fn cursor_of(entry: &str) -> Option<String> {
    let entry: serde_json::Value = serde_json::from_str(entry).ok()?;
    Some(entry.get("__CURSOR")?.as_str()?.to_owned())
}

// When the journal took an entry, in microseconds, which it writes as text.
fn taken_at(entry: &str) -> Option<i64> {
    let entry: serde_json::Value = serde_json::from_str(entry).ok()?;
    entry.get("__REALTIME_TIMESTAMP")?.as_str()?.parse().ok()
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = std::env::current_exe()
        .ok()
        .and_then(|program| program.parent().map(|folder| folder.join("journal.jsonl")))
    else {
        eprintln!("No journal files were found.");
        return ExitCode::FAILURE;
    };
    let Ok(held) = std::fs::read_to_string(&file) else {
        eprintln!("No journal files were found.");
        return ExitCode::FAILURE;
    };
    let beside = |ending: &str| {
        let mut name = file.clone().into_os_string();
        name.push(ending);
        PathBuf::from(name)
    };
    if std::fs::write(beside(".asked"), arguments.join("\n")).is_err() {
        eprintln!("What was asked could not be written beside the journal.");
        return ExitCode::FAILURE;
    }

    if arguments.iter().any(|it| it.starts_with("--since="))
        && arguments.iter().any(|it| it.starts_with("--after-cursor="))
    {
        eprintln!("Please specify only one of --since=, --cursor=, and --after-cursor=.");
        return ExitCode::FAILURE;
    }

    if let Some(moment) = arguments
        .iter()
        .find_map(|it| it.strip_prefix("--since=").or(it.strip_prefix("--until=")))
        .filter(|moment| moment.starts_with("@-"))
    {
        eprintln!("Failed to parse timestamp: {moment}");
        return ExitCode::FAILURE;
    }

    // A line still being written as the file was read has no ending yet, and is not an entry until
    // it has.
    let mut entries: Vec<&str> = held.split('\n').collect();
    entries.pop();
    let named = |option: &str| {
        arguments.iter().find_map(|argument| {
            argument
                .strip_prefix(option)
                .and_then(|seconds| seconds.parse::<i64>().ok())
                .map(|seconds| seconds.saturating_mul(1_000_000))
        })
    };
    let (since, until) = (named("--since=@"), named("--until=@"));
    entries.retain(|entry| {
        !entry.trim().is_empty()
            && since.is_none_or(|since| taken_at(entry).is_some_and(|taken| taken >= since))
            && until.is_none_or(|until| taken_at(entry).is_some_and(|taken| taken <= until))
    });
    let reverse = arguments.iter().any(|argument| argument == "--reverse");
    // From the entry named, and not it, as `journalctl` steps past it: the older entries where it
    // reads in reverse, and the newer where it does not. A name the journal does not hold answers
    // nothing here, where `journalctl` would start from the entry nearest it, which no scenario
    // asks of it.
    if let Some(named) = arguments
        .iter()
        .find_map(|argument| argument.strip_prefix("--after-cursor="))
    {
        let at = entries
            .iter()
            .position(|entry| cursor_of(entry).as_deref() == Some(named));
        entries = match at {
            None => Vec::new(),
            Some(at) if reverse => entries[..at].to_vec(),
            Some(at) => entries[at + 1..].to_vec(),
        };
    }
    if reverse {
        entries.reverse();
    }

    // A line at a time, and not gathered first, so that whoever reads the answer can stop it part
    // of the way through, as they can `journalctl`.
    let mut answer = std::io::stdout().lock();
    for entry in entries {
        if writeln!(answer, "{entry}").is_err() {
            // Whoever was reading has stopped, which is theirs to do.
            return ExitCode::SUCCESS;
        }
    }
    if answer.flush().is_err() {
        return ExitCode::SUCCESS;
    }
    if std::fs::write(beside(".finished"), "").is_err() {
        eprintln!("That every entry was answered could not be written beside the journal.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
