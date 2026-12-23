//! The steps of the features in `cli/export_tournaments/` that check what the folder holds
//! afterwards: its files, what was pulled, staged and committed, and what its remote has.

use std::path::{Path, PathBuf};

use super::file::text_of;
use super::{Happened, export, git};
use crate::accounts::Accounts;
use cucumber::then;

/// Checks the folder holds no file.
///
/// # Panics
///
/// Where it holds one; where no folder for the export was made; or, as `Export::files` does, where
/// a file of the folder cannot be read.
#[then(expr = "the folder has no files in it")]
fn the_folder_has_no_files(world: &mut Accounts) {
    assert_eq!(export(world).files(), Vec::<String>::new());
}

/// Checks the folder holds the file `name`.
///
/// # Panics
///
/// Where it does not; where no folder for the export was made; or, as `Export::files` does, where a
/// file of the folder cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder has the file {string}")]
fn the_folder_has_the_file(world: &mut Accounts, name: String) {
    let files = export(world).files();
    assert!(files.contains(&name), "The folder has {files:?}.");
}

/// Checks the folder does not hold the file `name`.
///
/// # Panics
///
/// Where it does; where no folder for the export was made; or, as `Export::files` does, where a
/// file of the folder cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder does not have the file {string}")]
fn the_folder_does_not_have_the_file(world: &mut Accounts, name: String) {
    let files = export(world).files();
    assert!(!files.contains(&name), "The folder has {files:?}.");
}

/// Checks the folder does not hold the folder `name`.
///
/// # Panics
///
/// Where it does; or where no folder for the export was made.
#[then(expr = "the folder does not have the folder {string}")]
fn the_folder_does_not_have_the_folder(world: &mut Accounts, name: String) {
    let made = export(world);
    assert!(
        !made.folder().join(name).exists(),
        "The folder has {:?}.",
        made.files()
    );
}

/// Checks the file `name` says what it said as the last run began.
///
/// # Panics
///
/// Where it says something else; where the folder did not have it as the last run began; where no
/// folder for the export was made; or where the file cannot be read now.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} is as it was")]
fn is_as_it_was(world: &mut Accounts, name: String) {
    let was = export(world).before.get(&name).cloned();
    let was = was.unwrap_or_else(|| panic!("The folder did not have {name} before."));
    assert_eq!(text_of(world, &name), was);
}

/// Each file the script wrote, by the name it wrote it under, in the order it wrote them.
///
/// # Panics
///
/// Where the export was not stood up behind the world, or the lock on what happened has been
/// poisoned by a panic while it was held.
fn wrote(world: &Accounts) -> Vec<PathBuf> {
    let happened = export(world).script.happened.lock().expect("what happened");
    happened
        .iter()
        .filter_map(|each| match each {
            Happened::Write(path) => Some(path.clone()),
            Happened::Git(_) => None,
        })
        .collect()
}

/// Each time the file was written, under its own name or under the one it has until it is whole.
///
/// # Panics
///
/// As `wrote` does: where the export was not stood up behind the world, or the lock on what
/// happened has been poisoned.
fn writes_of(world: &Accounts, name: &str) -> usize {
    let made = export(world);
    let path = made.folder().join(name);
    let partial = made.folder().join(format!("{name}.partial"));
    wrote(world)
        .iter()
        .filter(|each| **each == path || **each == partial)
        .count()
}

/// Checks the script wrote the file `name` once, under its own name or the one it has until it is
/// whole.
///
/// # Panics
///
/// Where it wrote it another number of times; or, as `writes_of` does, where no folder for the
/// export was made or a lock on what happened has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} was written once")]
fn written_once(world: &mut Accounts, name: String) {
    assert_eq!(writes_of(world, &name), 1);
}

/// Checks the script wrote the file `name` twice, under its own name or the one it has until it is
/// whole.
///
/// # Panics
///
/// Where it wrote it another number of times; or, as `writes_of` does, where no folder for the
/// export was made or a lock on what happened has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} was written twice")]
fn written_twice(world: &mut Accounts, name: String) {
    assert_eq!(writes_of(world, &name), 2);
}

/// Written under a name that begins with its own, and then under its own name and no longer the
/// other, which only a rename does: a copy would leave the other, and writing twice would show.
///
/// # Panics
///
/// Where the file was never written under another name beginning with its own, is not there under
/// its own, or is still there under the other; where no folder for the export was made; or where a
/// lock on what happened has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} was written to another name and then renamed")]
fn written_and_renamed(world: &mut Accounts, name: String) {
    let made = export(world);
    let path = made.folder().join(&name);
    let wrote = wrote(world);
    assert!(
        wrote
            .iter()
            .any(|each| *each != path
                && each.to_string_lossy().starts_with(&*path.to_string_lossy())),
        "It wrote {wrote:?}."
    );
    assert!(path.is_file(), "{name} is not there.");
    let mut partial = path.into_os_string();
    partial.push(".partial");
    assert!(
        !PathBuf::from(partial).exists(),
        "{name}.partial is still there."
    );
}

/// Checks the folder for the export is still not there.
///
/// # Panics
///
/// Where it is there, or no folder for the export was made.
#[then(expr = "the folder is still not there")]
fn the_folder_is_still_not_there(world: &mut Accounts) {
    assert!(!export(world).folder().exists());
}

/// Where in what `happened` the folder was first pulled, if it was.
fn was_pulled(happened: &[Happened]) -> Option<usize> {
    happened.iter().position(
        |each| matches!(each, Happened::Git(args) if args.first().is_some_and(|arg| arg == "pull")),
    )
}

/// Written under its own name or the one it has until it is whole, whichever came first.
///
/// # Panics
///
/// Where the folder was not pulled, the file was not written, or it was written before the pull;
/// where no folder for the export was made; or where a lock on what happened has been poisoned by a
/// panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder was pulled before {string} was written")]
fn pulled_before_written(world: &mut Accounts, name: String) {
    let made = export(world);
    let path = made.folder().join(&name);
    let partial = made.folder().join(format!("{name}.partial"));
    let happened = made.script.happened.lock().expect("what happened").clone();
    let written = happened.iter().position(
        |each| matches!(each, Happened::Write(wrote) if *wrote == path || *wrote == partial),
    );
    let pulled = was_pulled(&happened).expect("The folder was not pulled.");
    let written = written.unwrap_or_else(|| panic!("{name} was not written."));
    assert!(pulled < written, "It was written before the pull.");
}

/// Checks the script did not pull the folder.
///
/// # Panics
///
/// Where it did; where no folder for the export was made; or where a lock on what happened has been
/// poisoned by a panic while it was held.
#[then(expr = "the folder was not pulled")]
fn not_pulled(world: &mut Accounts) {
    let happened = export(world)
        .script
        .happened
        .lock()
        .expect("what happened")
        .clone();
    assert_eq!(was_pulled(&happened), None, "It did: {happened:?}");
}

/// Checks the folder's history holds no merge.
///
/// # Panics
///
/// Where it holds one; where no folder for the export was made; or where Git cannot be run or
/// fails, as it does where the folder has no commit.
#[then(expr = "the folder has no merge")]
fn the_folder_has_no_merge(world: &mut Accounts) {
    let merges = git(
        &export(world).folder(),
        &["rev-list", "--merges", "--count", "HEAD"],
    );
    assert_eq!(merges.trim(), "0");
}

/// The lines Git answers with, each a name.
///
/// # Panics
///
/// As `git` does: where Git cannot be run, or ends in failure.
fn names_in(folder: &Path, args: &[&str]) -> Vec<String> {
    git(folder, args).lines().map(str::to_owned).collect()
}

/// The name of each file in the folder's last commit.
///
/// # Panics
///
/// Where the export was not stood up behind the world; and, as `git` does, where Git cannot be run
/// or ends in failure, as it does where the folder has no commit.
fn in_the_last_commit(world: &Accounts) -> Vec<String> {
    names_in(
        &export(world).folder(),
        &["show", "--name-only", "--format=", "HEAD"],
    )
}

/// The name of each file on the remote's main.
///
/// # Panics
///
/// Where the export was not stood up behind the world; and, as `git` does, where Git cannot be run
/// or ends in failure, as it does where the remote has no main.
fn on_the_remote(world: &Accounts) -> Vec<String> {
    names_in(
        &export(world).remote(),
        &["ls-tree", "-r", "--name-only", "main"],
    )
}

/// How many commits the repository in `folder` holds, on any branch.
///
/// # Panics
///
/// As `git` does: where Git cannot be run, or ends in failure.
fn commits_in(folder: &Path) -> String {
    git(folder, &["rev-list", "--count", "--all"])
        .trim()
        .to_owned()
}

/// Added or changed by it, and not taken away, which a name alone would not tell.
///
/// # Panics
///
/// Where the last commit neither added nor changed it; or, as `changed_by_the_last_commit` does,
/// where no folder for the export was made, or Git cannot be run or fails, as it does where the
/// folder has no commit.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder's last commit has the file {string}")]
fn last_commit_has(world: &mut Accounts, name: String) {
    let held = changed_by_the_last_commit(world);
    let has = [format!("A\t{name}"), format!("M\t{name}")];
    assert!(
        held.iter().any(|line| has.contains(line)),
        "The commit has {held:?}."
    );
}

/// Each file the last commit changed, by how and its name, with no rename read into it.
///
/// # Panics
///
/// Where the export was not stood up behind the world; and, as `git` does, where Git cannot be run
/// or ends in failure, as it does where the folder has no commit.
fn changed_by_the_last_commit(world: &Accounts) -> Vec<String> {
    names_in(
        &export(world).folder(),
        &["show", "--name-status", "--no-renames", "--format=", "HEAD"],
    )
}

/// Checks the folder's last commit does not have the file `name`.
///
/// # Panics
///
/// Where it has it; or, as `in_the_last_commit` does, where no folder for the export was made, or
/// Git cannot be run or fails, as it does where the folder has no commit.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder's last commit does not have the file {string}")]
fn last_commit_does_not_have(world: &mut Accounts, name: String) {
    let held = in_the_last_commit(world);
    assert!(!held.contains(&name), "The commit has {held:?}.");
}

/// Checks the folder's last commit removed the file `name`.
///
/// # Panics
///
/// Where it did not; or, as `changed_by_the_last_commit` does, where no folder for the export was
/// made, or Git cannot be run or fails, as it does where the folder has no commit.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder's last commit has removed the file {string}")]
fn last_commit_removed(world: &mut Accounts, name: String) {
    let held = changed_by_the_last_commit(world);
    let removed = format!("D\t{name}");
    assert!(held.contains(&removed), "The commit has {held:?}.");
}

/// Checks the message of the folder's last commit says `count` tournament was written.
///
/// # Panics
///
/// Where it does not; where no folder for the export was made; or where Git cannot be run or fails,
/// as it does where the folder has no commit.
#[then(expr = "the folder's last commit message says {int} tournament was written")]
fn last_commit_message_says(world: &mut Accounts, count: u32) {
    let message = git(&export(world).folder(), &["log", "-1", "--format=%B"]);
    let words = format!("{count} tournament was written");
    assert!(message.contains(&words), "The message is {message}");
}

/// Checks the file `name` of the folder is not staged.
///
/// # Panics
///
/// Where it is; where no folder for the export was made; or where Git cannot be run or fails.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} is not staged")]
fn is_not_staged(world: &mut Accounts, name: String) {
    let staged = names_in(
        &export(world).folder(),
        &["diff", "--cached", "--name-only"],
    );
    assert!(!staged.contains(&name), "{name} is staged.");
}

/// Checks the remote's main has the file `name`.
///
/// # Panics
///
/// Where it does not; or, as `on_the_remote` does, where no folder for the export was made, or Git
/// cannot be run or fails, as it does where the remote has no main.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the remote has the file {string}")]
fn the_remote_has(world: &mut Accounts, name: String) {
    let held = on_the_remote(world);
    assert!(held.contains(&name), "The remote has {held:?}.");
}

/// Checks the remote's main does not have the file `name`.
///
/// # Panics
///
/// Where it does; or, as `on_the_remote` does, where no folder for the export was made, or Git
/// cannot be run or fails, as it does where the remote has no main.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the remote does not have the file {string}")]
fn the_remote_does_not_have(world: &mut Accounts, name: String) {
    let held = on_the_remote(world);
    assert!(!held.contains(&name), "The remote has {held:?}.");
}

/// Checks the remote holds no commit.
///
/// # Panics
///
/// Where it holds one; where no folder for the export was made; or, as `commits_in` does, where Git
/// cannot be run or fails.
#[then(expr = "the remote has no commits")]
fn the_remote_has_no_commits(world: &mut Accounts) {
    assert_eq!(commits_in(&export(world).remote()), "0");
}

/// Checks the folder holds one commit.
///
/// # Panics
///
/// Where it holds another number; where no folder for the export was made; or, as `commits_in`
/// does, where Git cannot be run or fails.
#[then(expr = "the folder has 1 commit")]
fn the_folder_has_one_commit(world: &mut Accounts) {
    assert_eq!(commits_in(&export(world).folder()), "1");
}

/// Checks the folder holds no commit.
///
/// # Panics
///
/// Where it holds one; where no folder for the export was made; or where Git cannot be run or
/// fails.
#[then(expr = "the folder has no commits")]
fn the_folder_has_no_commits(world: &mut Accounts) {
    assert_eq!(commits_in(&export(world).folder()), "0");
}
