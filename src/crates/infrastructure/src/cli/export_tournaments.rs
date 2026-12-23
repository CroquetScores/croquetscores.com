//! The script that exports the tournaments of croquet and of gateball to a folder of files, which
//! is a Git repository of its own (`cli/export_tournaments.feature`).
//!
//! It checks what it is told and the folder it is given, and writes a file for each public
//! tournament of the two websites, at its address, saying what the tournament is, who played in it
//! and what was played. A file is written only where it has changed, and whole or not at all, and
//! the file of a tournament no longer public is removed; then it says how many it wrote, left as
//! they were and removed. The folder is pulled from its remote, only forward, before anything is
//! written, and what the run changed is committed and pushed after. A failure is emailed to the
//! administrator. `--test` writes the files and calls no Git command. Only a tournament that has
//! changed since the last run is read, as a record kept in the folder's own Git directory tells,
//! unless `--all` says every one is. A tournament played by teams has its teams and its tests in
//! place of players and competitions. Refusing two tournaments at one address is not done, since
//! the feature has no rule that asks for it.

// Each part of the export, in a module of its own.
mod folder;
mod git;
mod recorded;
mod written;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;

use crate::cli::backup::{EmailToSend, escaped};
use crate::maintenance::Exit;
use folder::{files_wanted, remove_files_not_wanted, write_file};
use git::{Pulled, commit, pull, pushed, to_commit, without_remote};
use recorded::{record_in, recorded_in};

/// The websites whose tournaments are exported, and no other: a try website is left out because
/// everything entered on it may be removed at any time.
pub const WEBSITES_EXPORTED: [&str; 2] = ["croquetscores.com", "gateballscores.com"];

/// Which layout of a file this is. A reader of the files is told by it that the layout has
/// changed, and so does not have to notice.
pub const LAYOUT: u32 = 2;

/// What the script is told, as its settings give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportSettings {
    /// Who is told of a failure.
    pub administrator: String,
    /// Where `--folder` is read from where it is not a whole path.
    pub working_folder: PathBuf,
}

/// How a run of Git ended, and what it said as it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitEnded {
    /// Its exit code.
    pub code: i32,
    /// What it wrote as its answer, which is what is read.
    pub said: String,
    /// What it wrote as its complaint, which is only for saying why it failed.
    pub complaint: String,
}

/// What the script is given of the world it runs in.
#[async_trait]
pub trait ExportWorld: Send + Sync {
    /// Runs Git in `folder` with `args`, giving it `input` to read where there is some. Git
    /// running and failing is a [`GitEnded`].
    ///
    /// # Errors
    ///
    /// Where Git could not be run at all.
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded>;

    /// The application, which is asked what the public pages ask, so that a file says what a
    /// reader of those pages can see and no more. Only queries are asked of it.
    fn mediator(&self) -> &Mediator;

    /// Writes `text` to `path`, which is a name of the file's own until it is whole. Asked of the
    /// world, and not done here, so that what happens when writing fails can be seen.
    ///
    /// # Errors
    ///
    /// Where it cannot be written.
    fn write(&self, path: &Path, text: &str) -> std::io::Result<()>;

    /// Sends the email.
    ///
    /// # Errors
    ///
    /// Where it cannot.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure>;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

// A count said as a person would say it, "1 tournament was" and "2 tournaments were", since the
// lines are read by whoever ran the script. Thousands are grouped with commas; no run has had a
// thousand of anything to say.
fn counted(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        format!("1 {one} was")
    } else {
        format!("{count} {many} were")
    }
}

const USAGE: &str = "Usage: export:tournaments --folder <folder> [--test] [--all]";

// What the command line said: the folder, whether Git is left alone, so that the files are written
// and no more, and whether every tournament is read and not only those that have changed; or what
// was wrong with what it said.
enum Told<'a> {
    Folder {
        folder: &'a str,
        test: bool,
        all: bool,
    },
    NoFolder,
    Mistake(String),
}

fn told_by(args: &[String]) -> Told<'_> {
    let mut folder = None;
    let mut test = false;
    let mut all = false;
    let mut at = 0;
    while let Some(arg) = args.get(at) {
        if arg == "--test" || arg == "--all" {
            test |= arg == "--test";
            all |= arg == "--all";
            at += 1;
            continue;
        }
        if arg != "--folder" {
            return Told::Mistake(format!("{arg} is not known."));
        }
        match args.get(at + 1) {
            Some(value) if !value.starts_with("--") => folder = Some(value.as_str()),
            _ => return Told::NoFolder,
        }
        at += 2;
    }
    folder.map_or(Told::NoFolder, |folder| Told::Folder { folder, test, all })
}

// What a failure is said with, and who it is emailed to: the remote's address, once it is known,
// is what is hidden from both.
struct Failing<'a> {
    world: &'a dyn ExportWorld,
    administrator: &'a str,
    remote_address: Option<String>,
}

impl Failing<'_> {
    fn safe(&self, text: &str) -> String {
        without_remote(text, self.remote_address.as_deref())
    }

    // Says that the run failed, at which step and why, and emails the administrator the same,
    // since the script is run by a scheduler that nobody is watching.
    async fn failed(&self, step: &str, why: Option<&str>) -> Exit {
        let mut paragraphs = vec![
            "The export failed.".to_owned(),
            format!("The failure was {step}."),
        ];
        if let Some(why) = why {
            paragraphs.push(format!("Why: {}", self.safe(why)));
        }
        for each in &paragraphs {
            self.world.say(each);
        }
        let email = EmailToSend {
            to: self.administrator.to_owned(),
            // WARNING first, so that it stands out in an inbox.
            subject: "WARNING: Croquet Scores tournament export FAILED".to_owned(),
            body: paragraphs
                .iter()
                .map(|each| format!("<p>{}</p>", escaped(each)))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        if let Err(failure) = self.world.send(&email).await {
            self.world.say(&format!(
                "The administrator could not be told: {}",
                self.safe(&failure.to_string())
            ));
        }
        // A failure, whether or not the administrator could be told of it.
        Exit::Failure
    }
}

// The names of the files that changed are answered, since only those are staged and committed.
fn write_wanted(
    world: &dyn ExportWorld,
    folder: &Path,
    wanted: &[(String, Option<String>)],
) -> std::io::Result<Vec<String>> {
    let mut written = Vec::new();
    for (name, contents) in wanted {
        // Not read, since the record says it is as it should be.
        let Some(contents) = contents else {
            continue;
        };
        if write_file(world, &folder.join(name), contents)? {
            written.push(name.clone());
        }
    }
    Ok(written)
}

// Worked out once, since the same words are said to whoever ran the script and written into the
// commit's message.
struct Counts {
    written: String,
    already: String,
    removed: String,
}

fn counts_of(wanted: usize, written: usize, removed: usize) -> Counts {
    let already = wanted - written;
    let it = if already == 1 { "it" } else { "they" };
    Counts {
        written: counted(written, "tournament", "tournaments"),
        already: format!(
            "{} already as {it} should be",
            counted(already, "tournament", "tournaments")
        ),
        removed: counted(removed, "file", "files"),
    }
}

// The remote the folder publishes to, and what pulling from it brought, where it is a Git
// repository with a remote that pulls forward; or the exit of a run that failed for want of one.
async fn published_by(
    world: &dyn ExportWorld,
    folder: &Path,
    failing: &mut Failing<'_>,
) -> Result<(String, Pulled), Exit> {
    if !folder.join(".git").exists() {
        return Err(failing
            .failed("that the folder is not a Git repository", None)
            .await);
    }
    let remotes = match world.git(folder, &["remote"], None).await {
        Ok(remotes) => remotes,
        Err(failure) => {
            return Err(failing
                .failed(
                    "asking the folder for its remote",
                    Some(&failure.to_string()),
                )
                .await);
        }
    };
    let names: Vec<&str> = remotes
        .said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    // Origin where there is one, since that is what Git calls the remote a folder was cloned
    // from and pushes to unless told otherwise; Git lists the others by name, not by which
    // matters.
    let remote = match names
        .iter()
        .find(|name| **name == "origin")
        .or(names.first())
    {
        Some(remote) if remotes.code == 0 => (*remote).to_owned(),
        _ => return Err(failing.failed("that the folder has no remote", None).await),
    };
    // Where Git cannot say it, a failure is hidden by what an address looks like instead.
    failing.remote_address = world
        .git(folder, &["remote", "get-url", &remote], None)
        .await
        .ok()
        .filter(|address| address.code == 0)
        .map(|address| address.said.trim().to_owned());

    // Pulled before anything is written, so that what is written is laid over what is
    // published; and only forward, since a merge made with nobody looking is somebody's files
    // quietly changed.
    let pulled = match pull(world, folder, &remote).await {
        Ok(pulled) => pulled,
        Err(why) => return Err(failing.failed("pulling the folder", Some(&why)).await),
    };
    Ok((remote, pulled))
}

/// The script's work, with the arguments as the command line gives them: checks that the folder it
/// is told is there, is a Git repository and has a remote, and says where it is not; pulls the
/// folder from its remote, only forward; then writes each public tournament of the websites
/// exported that has changed since the last run, or every one with `--all`, to a file of the folder
/// where it has changed, and removes the file of each that is no longer public; then says how many
/// it wrote, left as they were and removed; and commits what it changed, and pushes it. With
/// `--test` it does all of that but what is Git's, which is the repository, its remote, the pull,
/// the commit and the push, and keeps no record, and says it was a test. A failure is said, and
/// emailed to the administrator, but not a mistake in what the script is told, which is said only
/// to whoever typed it.
///
/// # Panics
///
/// Where a query sent to the mediator panics, as `Mediator::query` says it can.
pub async fn run_export_tournaments(
    args: &[String],
    settings: &ExportSettings,
    world: &dyn ExportWorld,
) -> Exit {
    let (folder, test, all) = match told_by(args) {
        Told::Mistake(mistake) => {
            world.say(&mistake);
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::NoFolder => {
            world.say("The folder is needed: --folder says where the files are written.");
            world.say(USAGE);
            return Exit::Failure;
        }
        Told::Folder { folder, test, all } => (settings.working_folder.join(folder), test, all),
    };
    let mut failing = Failing {
        world,
        administrator: &settings.administrator,
        remote_address: None,
    };

    // Not made where it is not there: files written to a folder made for a mistyped name would be
    // a second place they were quietly kept.
    if !folder.is_dir() {
        return failing.failed("that the folder is not there", None).await;
    }
    // Said once and in one place what a test leaves alone: every call of Git, which is the
    // repository, its remote, the pull, and the staging, the commit and the push, so that the files
    // can be looked at without publishing them.
    let published = if test {
        None
    } else {
        match published_by(world, &folder, &mut failing).await {
            Ok(published) => Some(published),
            Err(exit) => return exit,
        }
    };

    // Read before anything is written, so that a tournament that cannot be read fails the run with
    // nothing changed. A test leaves the folder's Git directory alone with the rest of Git, and so
    // keeps no record and reads every tournament.
    let recorded = if test || all {
        HashMap::new()
    } else {
        recorded_in(&folder)
    };
    let read_result = match files_wanted(world, &folder, &recorded).await {
        Ok(read_result) => read_result,
        Err(failure) => {
            return failing
                .failed("reading the tournaments", Some(&failure.to_string()))
                .await;
        }
    };
    let wanted = &read_result.wanted;
    let written = match write_wanted(world, &folder, wanted) {
        Ok(written) => written,
        Err(failure) => {
            return failing
                .failed("writing a file", Some(&failure.to_string()))
                .await;
        }
    };
    // Taken away only once every file has been written: a file taken away cannot be told from one
    // whose tournament was archived, and so waits for a run that finished.
    let removed = match remove_files_not_wanted(&folder, wanted) {
        Ok(removed) => removed,
        Err(failure) => {
            return failing
                .failed("removing a file", Some(&failure.to_string()))
                .await;
        }
    };

    // Recorded once every file is as it should be, and not before: a run that stopped part way has
    // recorded nothing, and so the next reads what this one did not reach. Only the files are what
    // is believed, so a record that cannot be kept costs a longer next run and never a missed
    // change.
    if !test && let Err(failure) = record_in(&folder, &read_result.to_record) {
        world.say(&format!("The record could not be kept: {failure}"));
    }

    let Counts {
        written: written_count,
        already,
        removed,
    } = counts_of(wanted.len(), written.len(), removed);
    world.say(&format!(
        "{} read.",
        counted(read_result.read, "tournament", "tournaments")
    ));
    world.say(&format!("{written_count} written."));
    world.say(&format!("{already}."));
    world.say(&format!("{removed} removed."));
    let Some((remote, pulled)) = published else {
        world.say("This was a test run: no Git command was run.");
        return Exit::Success;
    };

    let to_commit = match to_commit(world, &folder, wanted, &written).await {
        Ok(to_commit) => to_commit,
        Err(why) => return failing.failed("committing the folder", Some(&why)).await,
    };
    let message = format!(
        "Export the tournaments that are public now\n\n{written_count} written, {already}, and {removed} \
         removed, because the tournaments are no longer public.\n\nMade by the script that exports \
         the tournaments of both websites, from what their public pages show, and not by hand."
    );
    let committed = match commit(world, &folder, &to_commit, &message).await {
        Ok(committed) => committed,
        Err(why) => return failing.failed("committing the folder", Some(&why)).await,
    };
    if committed > 0 {
        world.say(&format!("Committed {committed} files."));
    }

    pushed(world, &folder, &failing, &remote, &pulled, committed).await
}
