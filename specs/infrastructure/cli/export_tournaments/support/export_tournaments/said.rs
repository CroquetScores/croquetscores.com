//! The steps of the features in `cli/export_tournaments/` that check how the script ended and what
//! it said.

use super::{Happened, export};
use crate::accounts::Accounts;
use croquetscores_infrastructure::cli::Exit;
use cucumber::then;

/// How the script ended.
///
/// # Panics
///
/// Where the export was not stood up behind the world, or the script has not been run yet.
fn exit(world: &Accounts) -> Exit {
    export(world).exit.expect("The script has not been run.")
}

/// Checks the script ended in failure.
///
/// # Panics
///
/// Where it ended in success; or, as `exit` does, where no folder for the export was made or the
/// script has not been run.
#[then(expr = "the export script exits with failure")]
fn exits_with_failure(world: &mut Accounts) {
    assert_eq!(exit(world), Exit::Failure, "{}", export(world).said());
}

/// Checks the script ended in success.
///
/// # Panics
///
/// Where it ended in failure; or, as `exit` does, where no folder for the export was made or the
/// script has not been run.
#[then(expr = "the export script exits with success")]
fn exits_with_success(world: &mut Accounts) {
    assert_eq!(exit(world), Exit::Success, "{}", export(world).said());
}

/// Asserts that the script said `words`, within any of its lines.
///
/// # Panics
///
/// Where the script did not say `words`; where the export was not stood up behind the world; and
/// where the lock on what was said has been poisoned by a panic while it was held.
fn says(world: &Accounts, words: &str) {
    let said = export(world).said();
    assert!(said.contains(words), "It said: {said}");
}

/// A line of its own, and not words within one, so that "0 tournaments were written." is not found
/// in "10 tournaments were written.".
///
/// # Panics
///
/// Where the script did not say `line`; where the export was not stood up behind the world; and
/// where the lock on what was said has been poisoned by a panic while it was held.
fn says_the_line(world: &Accounts, line: &str) {
    let made = export(world);
    let said = made.script.said.lock().expect("what was said");
    assert!(said.iter().any(|each| each == line), "It said: {said:?}");
}

/// Checks the script said `line`, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the export script says {string}")]
fn says_the_words(world: &mut Accounts, line: String) {
    says_the_line(world, &line);
}

/// Checks the script said that `count` tournament was read, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournament was read")]
fn says_one_read(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} tournament was read."));
}

/// Checks the script said that `count` tournaments were read, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournaments were read")]
fn says_read(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} tournaments were read."));
}

/// Checks the script said that `count` tournament was written, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournament was written")]
fn says_one_written(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} tournament was written."));
}

/// Checks the script said that `count` tournaments were written, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournaments were written")]
fn says_written(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} tournaments were written."));
}

/// Checks the script said that `count` tournament was already as it should be, as a line of its
/// own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournament was already as it should be")]
fn says_one_already(world: &mut Accounts, count: u32) {
    says_the_line(
        world,
        &format!("{count} tournament was already as it should be."),
    );
}

/// Checks the script said that `count` tournaments were already as they should be, as a line of its
/// own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} tournaments were already as they should be")]
fn says_already(world: &mut Accounts, count: u32) {
    says_the_line(
        world,
        &format!("{count} tournaments were already as they should be."),
    );
}

/// Checks the script said that `count` file was removed, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} file was removed")]
fn says_one_removed(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} file was removed."));
}

/// Checks the script said that `count` files were removed, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says {int} files were removed")]
fn says_removed(world: &mut Accounts, count: u32) {
    says_the_line(world, &format!("{count} files were removed."));
}

/// Checks the script said the failure was pulling the folder, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the folder could not be pulled")]
fn says_not_pulled(world: &mut Accounts) {
    says(world, "The failure was pulling the folder.");
}

/// Checks the script said the failure was committing the folder, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says committing failed")]
fn says_committing_failed(world: &mut Accounts) {
    says(world, "The failure was committing the folder.");
}

/// Checks the script said the failure was pushing the folder, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says pushing failed")]
fn says_pushing_failed(world: &mut Accounts) {
    says(world, "The failure was pushing the folder.");
}

/// Checks the script said there was nothing to commit, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says there was nothing to commit")]
fn says_nothing_to_commit(world: &mut Accounts) {
    says_the_line(world, "There was nothing to commit.");
}

/// Checks the script said the files were pushed, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the files were pushed")]
fn says_pushed(world: &mut Accounts) {
    says_the_line(world, "The files were pushed.");
}

/// Checks the script said the failure was writing a file, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says writing a file failed")]
fn says_writing_failed(world: &mut Accounts) {
    says(world, "The failure was writing a file.");
}

/// Checks the script said the folder is needed, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the folder is needed")]
fn says_the_folder_is_needed(world: &mut Accounts) {
    says(world, "The folder is needed");
}

/// Checks the script said the folder is not a Git repository, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the folder is not a Git repository")]
fn says_not_a_repository(world: &mut Accounts) {
    says(world, "the folder is not a Git repository");
}

/// Checks the script said the folder has no remote, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the folder has no remote")]
fn says_no_remote(world: &mut Accounts) {
    says(world, "the folder has no remote");
}

/// Checks the script said it was a test run, in which no Git command was run, as a line of its own.
///
/// # Panics
///
/// Where it did not; or, as `says_the_line` does, where no folder for the export was made or a lock
/// on what was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says it was a test run")]
fn says_it_was_a_test(world: &mut Accounts) {
    says_the_line(world, "This was a test run: no Git command was run.");
}

/// Checks the script ran no Git command.
///
/// # Panics
///
/// Where it ran one; where no folder for the export was made; or where a lock on what happened has
/// been poisoned by a panic while it was held.
#[then(expr = "no Git command was run")]
fn no_git_command_was_run(world: &mut Accounts) {
    let happened = export(world).script.happened.lock().expect("what happened");
    let ran: Vec<&Happened> = happened
        .iter()
        .filter(|each| matches!(each, Happened::Git(_)))
        .collect();
    assert!(ran.is_empty(), "Git was run: {ran:?}");
}

/// Checks the script said the administrator could not be told, within any of its lines.
///
/// # Panics
///
/// Where it did not; or, as `says` does, where no folder for the export was made or a lock on what
/// was said has been poisoned by a panic while it was held.
#[then(expr = "the export script says the administrator could not be told")]
fn says_not_told(world: &mut Accounts) {
    says(world, "The administrator could not be told");
}
