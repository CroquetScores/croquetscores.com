//! Which version of the website a build is (`build_version.feature`): the number of commits on main,
//! worked out when the site is built and written down beside the build for the site to read as it
//! starts. The record is written and read as the TypeScript site writes and reads it, so that
//! either reads what the other's build wrote down.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

// How long git is waited for, and how many times it is asked where it hangs.
const GIT_WAIT: Duration = Duration::from_secs(15);
const GIT_ATTEMPTS: u32 = 3;

// How git ended: with what it said, with nothing to say, or not at all.
enum Asked {
    Said(String),
    WouldNotSay,
    Hung,
}

// Git asked once, and waited for only so long.
fn ask_git(folder: &Path, args: &[&str]) -> Asked {
    let Ok(mut git) = Command::new("git")
        .args(args)
        .current_dir(folder)
        // Nothing is read from standard input, so that a question git asks is answered by its end
        // rather than waited on.
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Asked::WouldNotSay;
    };
    let asked_at = Instant::now();
    let ended = loop {
        match git.try_wait() {
            Ok(Some(ended)) => break ended,
            Ok(None) if asked_at.elapsed() < GIT_WAIT => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => {
                let _ = git.kill();
                let _ = git.wait();
                return Asked::Hung;
            }
            Err(_) => return Asked::WouldNotSay,
        }
    };
    // Read once git has ended: what is asked is answered in a line, which waits in the pipe.
    let mut said = String::new();
    let read = git
        .stdout
        .take()
        .is_some_and(|mut stdout| stdout.read_to_string(&mut said).is_ok());
    if ended.success() && read {
        Asked::Said(said.trim().to_owned())
    } else {
        Asked::WouldNotSay
    }
}

// What git says, or nothing where it could not be asked or would not say: no git, no repository,
// or a repository with nothing in it. Each of them is a build that cannot know its version, which
// is not a failure of the build.
//
// A git that hangs is a git that could not be asked, like the rest here, and not a build that
// waits for it for ever. What is asked only reads, so one that hung is asked again, a few times:
// it takes a tenth of a second, and has been seen to stall for no reason found while the machine
// was busy.
fn git_says(folder: &Path, args: &[&str]) -> Option<String> {
    for _ in 0..GIT_ATTEMPTS {
        match ask_git(folder, args) {
            Asked::Said(said) => return Some(said),
            Asked::WouldNotSay => return None,
            Asked::Hung => {}
        }
    }
    None
}

/// The number of commits on the line of history `folder` is at the end of, or nothing where that
/// cannot be known.
///
/// Counted along the first parent only, so that a merge counts once however many commits it
/// brought in: it is the number of times main moved. A squash merge is one commit, so for this
/// repository that is the number of pull requests merged. Counted from where the folder is rather
/// than from a branch of a name, since a server has a commit checked out and not a branch.
///
/// A history cut short, as a build in CI has it to be quick, gives nothing. A number that was
/// small and wrong would be taken for the real one.
#[must_use]
pub fn version_of_history(folder: &Path) -> Option<u64> {
    if git_says(folder, &["rev-parse", "--is-shallow-repository"])? != "false" {
        return None;
    }
    let counted = git_says(folder, &["rev-list", "--count", "--first-parent", "HEAD"])?;
    if counted.is_empty() || !counted.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    counted.parse().ok().filter(|version| *version > 0)
}

/// Writes `version` into `file`, or takes the file away where there is none, so that a build that
/// cannot know its version does not leave the last build's behind to be read as its own.
///
/// Written under another name and moved into place, so that the site starting while a build is
/// under way reads a whole file or none.
///
/// # Errors
///
/// The file not being written, moved or taken away.
pub fn write_built_version(file: &Path, version: Option<u64>) -> io::Result<()> {
    let Some(version) = version else {
        return match std::fs::remove_file(file) {
            Err(failure) if failure.kind() != io::ErrorKind::NotFound => Err(failure),
            _ => Ok(()),
        };
    };
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut writing = file.as_os_str().to_owned();
    writing.push(format!(".writing-{}", std::process::id()));
    std::fs::write(&writing, format!("{{\"version\":{version}}}\n"))?;
    std::fs::rename(&writing, file)
}

// The largest whole number the TypeScript site reads exactly, past which a number written with a
// fraction or an exponent may not be the number it says.
const LARGEST_READ_EXACTLY: f64 = 9_007_199_254_740_991.0;

/// The version `file` names, or nothing where there is no such file or it does not name one.
/// Nothing fails: a site that cannot tell its version is a site without one, not a site that does
/// not start.
#[must_use]
pub fn read_built_version(file: &Path) -> Option<u64> {
    let written: Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    let version = written.as_object()?.get("version")?;
    // A whole number however it is written, 276 or 276.0 or 2.76e2, since the TypeScript site
    // reads each of them as 276.
    let whole = version.as_u64().or_else(|| {
        let number = version.as_f64()?;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole, positive and small enough to be exact, as the line before it says"
        )]
        (number.fract() == 0.0 && (1.0..=LARGEST_READ_EXACTLY).contains(&number))
            .then_some(number as u64)
    })?;
    (whole > 0).then_some(whole)
}
