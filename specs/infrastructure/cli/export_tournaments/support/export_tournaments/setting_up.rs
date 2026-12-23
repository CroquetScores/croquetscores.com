//! The steps of the features in `cli/export_tournaments/` that set up what the script is run in:
//! the folder and what it holds, its remote, the administrator, and how Git and the email answer.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use super::{Export, FOLDERS, PASSWORD_ADDRESS, Script, export, export_mut, git, run_git};
use crate::accounts::{Accounts, TournamentSaid};
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use cucumber::given;

/// Makes a folder of the scenario's own for the export, a Git repository with nothing in it, and a
/// bare repository beside it to be its remote.
///
/// # Panics
///
/// Where either folder cannot be made, or Git cannot be run or fails to set either repository up.
#[given(expr = "a folder for the export that is a Git repository, there and empty")]
fn a_folder_for_the_export(world: &mut Accounts) {
    let root = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_export_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    // One of the name left by a run that was stopped would already have a remote.
    let _ = std::fs::remove_dir_all(&root);
    let made = Export {
        root,
        administrator_email_address: String::new(),
        script: Script::default(),
        exit: None,
        read: None,
        before: BTreeMap::new(),
    };
    std::fs::create_dir_all(made.remote()).expect("the remote's folder");
    std::fs::create_dir_all(made.folder()).expect("the folder");
    git(&made.remote(), &["init", "--bare", "-q", "-b", "main"]);
    let folder = made.folder();
    git(&folder, &["init", "-q", "-b", "main"]);
    // Its own, so that what the computer's settings say does not decide a scenario: who made a
    // commit, how lines end, and whether it is signed.
    git(&folder, &["config", "user.name", "Exporter"]);
    git(&folder, &["config", "user.email", "exporter@example.com"]);
    git(&folder, &["config", "core.autocrlf", "false"]);
    git(&folder, &["config", "commit.gpgsign", "false"]);
    world.script.put(made);
}

/// Makes the repository beside the folder its remote, called `origin`.
///
/// # Panics
///
/// Where no folder for the export was made; where the remote's path cannot be written as text; or
/// where Git cannot be run or fails to add the remote.
#[given(expr = "the folder has a remote of its own")]
fn the_folder_has_a_remote(world: &mut Accounts) {
    let made = export(world);
    let remote = made.remote();
    let remote = remote.to_str().expect("a path that can be written");
    git(&made.folder(), &["remote", "add", "origin", remote]);
}

/// Has the script tell `address` of a failure.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "the administrator is {string}")]
fn the_administrator_is(world: &mut Accounts, address: String) {
    export_mut(world).administrator_email_address = address;
}

/// Removes the folder for the export.
///
/// # Panics
///
/// Where no folder for the export was made, or the folder cannot be removed.
#[given(expr = "the folder for the export is not there")]
fn the_folder_is_not_there(world: &mut Accounts) {
    std::fs::remove_dir_all(export(world).folder()).expect("the folder removed");
}

/// Removes the folder's Git directory, so that it is a folder and nothing more.
///
/// # Panics
///
/// Where no folder for the export was made, or its Git directory cannot be removed.
#[given(expr = "the folder for the export is not a Git repository")]
fn the_folder_is_not_a_repository(world: &mut Accounts) {
    std::fs::remove_dir_all(export(world).folder().join(".git"))
        .expect("its Git directory removed");
}

/// Writes the file `name` of the folder, saying `text`, with any folder it is in.
///
/// # Panics
///
/// Where no folder for the export was made; where `name` names no file; or where the file or its
/// folder cannot be written.
#[given(expr = "the folder has the file {string} containing {string}")]
fn the_folder_has_the_file_containing(world: &mut Accounts, name: String, text: String) {
    let path = export(world).folder().join(name);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
    std::fs::write(path, text).expect("the file written");
}

/// Has every file the script writes fail, as a full disk would.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "writing a file fails")]
fn writing_fails(world: &mut Accounts) {
    export_mut(world).script.write_fails = true;
}

/// Has the files the script writes be written again.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "writing a file works")]
fn writing_works(world: &mut Accounts) {
    let script = &mut export_mut(world).script;
    script.write_fails = false;
    script.write_fails_partway = false;
}

/// Deletes the file `name` of the folder.
///
/// # Panics
///
/// Where no folder for the export was made, or the folder has no file `name`.
#[given(expr = "the file {string} is deleted")]
fn the_file_is_deleted(world: &mut Accounts, name: String) {
    std::fs::remove_file(export(world).folder().join(name)).expect("the file deleted");
}

/// Of the layout before this one, as a record left by an older script would be.
///
/// # Panics
///
/// Where no folder for the export was made; where the folder has no record of what was exported, or
/// the record is not a JSON object; or where the record cannot be written again.
#[given(expr = "the folder's record of what was exported is of another layout")]
fn the_record_is_of_another_layout(world: &mut Accounts) {
    let record = export(world)
        .folder()
        .join(".git")
        .join("export-record.json");
    let text = std::fs::read_to_string(&record).expect("the record");
    let mut kept: serde_json::Value = serde_json::from_str(&text).expect("a record");
    kept["layout"] = serde_json::json!(1);
    std::fs::write(record, kept.to_string()).expect("the record written");
}

/// Deletes the folder's record of what was exported.
///
/// # Panics
///
/// Where no folder for the export was made, or the folder has no record of what was exported.
#[given(expr = "the folder's record of what was exported is deleted")]
fn the_record_is_deleted(world: &mut Accounts) {
    let record = export(world)
        .folder()
        .join(".git")
        .join("export-record.json");
    std::fs::remove_file(record).expect("the record deleted");
}

/// By the tournament's first manager, who created it, as a change made on the website would be.
///
/// # Panics
///
/// Where the scenario looks at no tournament, or nothing is kept of it, as
/// `Accounts::the_tournament` says; where the tournament has no manager; where no folder for the
/// export was made; or where a lock on the change to send has been poisoned by a panic while it was
/// held. Otherwise never in practice: only where `update_of` does, and it says why it does not.
#[given(expr = "the tournament is renamed {string} while it is being read")]
async fn renamed_while_read(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let changed = TournamentSaid {
        name: Some(name),
        ..TournamentSaid::default()
    };
    let request = world.update_of(&tournament, &changed, false);
    let manager = tournament
        .managers()
        .first()
        .cloned()
        .expect("a tournament has a manager");
    let change = UpdateTournament::new(
        manager.value(),
        tournament.id().value(),
        request,
        world.moment(),
    );
    *export(world)
        .script
        .change_while_reading
        .lock()
        .expect("the change") = Some(change);
}

/// Has every file the script writes fail partway, leaving half of it behind, as a full disk would.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "writing a file fails partway")]
fn writing_fails_partway(world: &mut Accounts) {
    let script = &mut export_mut(world).script;
    script.write_fails = true;
    script.write_fails_partway = true;
}

/// Committed and pushed from a folder of somebody else's, as another writer of the remote would.
///
/// # Panics
///
/// Where the export was not stood up behind the world; where the other folder or the file cannot be
/// written; where the path of the remote is not one that can be written as text; and where Git
/// cannot be run or one of the commands it has to carry out fails.
fn committed_to_the_remote(world: &Accounts, name: &str, text: &str) {
    let made = export(world);
    let elsewhere = made.root.join("elsewhere");
    let _ = std::fs::remove_dir_all(&elsewhere);
    std::fs::create_dir_all(&elsewhere).expect("the other folder");
    git(&elsewhere, &["init", "-q", "-b", "main"]);
    git(&elsewhere, &["config", "user.name", "Somebody Else"]);
    git(
        &elsewhere,
        &["config", "user.email", "somebody@example.com"],
    );
    git(&elsewhere, &["config", "core.autocrlf", "false"]);
    git(&elsewhere, &["config", "commit.gpgsign", "false"]);
    let remote = made.remote();
    let remote = remote.to_str().expect("a path that can be written");
    git(&elsewhere, &["remote", "add", "origin", remote]);
    let fetched = run_git(&elsewhere, &["fetch", "-q", "origin"], None).expect("Git run");
    let has = run_git(&elsewhere, &["rev-parse", "origin/main"], None).expect("Git run");
    if fetched.code == 0 && has.code == 0 {
        git(&elsewhere, &["reset", "-q", "--hard", "origin/main"]);
    }
    std::fs::write(elsewhere.join(name), text).expect("the file written");
    git(&elsewhere, &["add", "--", name]);
    git(&elsewhere, &["commit", "-q", "-m", &format!("Add {name}")]);
    git(&elsewhere, &["push", "-q", "origin", "main"]);
}

/// Commits the file `name` to the remote from a folder of somebody else's, so that the remote has
/// it and the folder for the export does not.
///
/// # Panics
///
/// As `committed_to_the_remote` does: where no folder for the export was made, a folder or a file
/// cannot be written, or Git cannot be run or fails.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the remote has the file {string} that the folder does not")]
fn the_remote_has_the_file(world: &mut Accounts, name: String) {
    committed_to_the_remote(world, &name, "Notes somebody else wrote");
}

/// Commits a file to the remote from a folder of somebody else's, so that the remote has a commit
/// the folder for the export does not.
///
/// # Panics
///
/// As `committed_to_the_remote` does: where no folder for the export was made, a folder or a file
/// cannot be written, or Git cannot be run or fails.
#[given(expr = "the remote has a commit that the folder does not")]
fn the_remote_has_a_commit(world: &mut Accounts) {
    committed_to_the_remote(world, "THEIRS.md", "The remote's own");
}

// After one both have, so that the two have gone their own way from a commit they share, as a
// folder and its remote do; two histories with nothing in common Git refuses to pull whether or
// not it is told to go only forward.
/// Commits a file to the folder that the remote does not have, after a commit both have.
///
/// # Panics
///
/// As `committed_to_the_remote` does: where no folder for the export was made, a folder or a file
/// cannot be written, or Git cannot be run or fails; and where the folder cannot pull from its
/// remote, or its own file cannot be written or committed.
#[given(expr = "the folder has a commit that the remote does not")]
fn the_folder_has_a_commit(world: &mut Accounts) {
    committed_to_the_remote(world, "BOTH.md", "What both have");
    let folder = export(world).folder();
    git(&folder, &["pull", "-q", "origin", "main"]);
    std::fs::write(folder.join("OURS.md"), "The folder's own").expect("the file written");
    git(&folder, &["add", "--", "OURS.md"]);
    git(&folder, &["commit", "-q", "-m", "Add OURS.md"]);
}

/// Pointed at a remote that is not there, as one whose address was mistyped would be.
///
/// # Panics
///
/// Where no folder for the export was made; where the path given cannot be written as text; or
/// where Git cannot be run or fails to change the remote's address.
#[given(expr = "the remote cannot be pulled from")]
fn the_remote_cannot_be_pulled_from(world: &mut Accounts) {
    let made = export(world);
    let nowhere = made.root.join("nowhere.git");
    let nowhere = nowhere.to_str().expect("a path that can be written");
    git(&made.folder(), &["remote", "set-url", "origin", nowhere]);
}

/// Adds the remote `name` to the folder, at a path where there is no repository.
///
/// # Panics
///
/// Where no folder for the export was made; where the path given cannot be written as text; or
/// where Git cannot be run or fails to add the remote.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the folder also has the remote {string}, which is not there")]
fn also_has_a_remote_not_there(world: &mut Accounts, name: String) {
    let made = export(world);
    let nowhere = made.root.join("nowhere.git");
    let nowhere = nowhere.to_str().expect("a path that can be written");
    git(&made.folder(), &["remote", "add", &name, nowhere]);
}

/// Commits a file to the folder and leaves its branch for the commit itself, so that the folder is
/// on no branch.
///
/// # Panics
///
/// Where no folder for the export was made; where the file cannot be written; or where Git cannot
/// be run or fails to commit it or to leave the branch.
#[given(expr = "the folder is not on a branch")]
fn not_on_a_branch(world: &mut Accounts) {
    let folder = export(world).folder();
    std::fs::write(folder.join("OURS.md"), "The folder's own").expect("the file written");
    git(&folder, &["add", "--", "OURS.md"]);
    git(&folder, &["commit", "-q", "-m", "Add OURS.md"]);
    git(&folder, &["checkout", "-q", "--detach"]);
}

/// Has Git refuse every push, as a remote that will not take one would.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "pushing to the remote fails")]
fn pushing_fails(world: &mut Accounts) {
    export_mut(world).script.push_fails = true;
}

/// Has Git refuse every push, saying `because` as the remote's own words.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "pushing to the remote fails because {string}")]
fn pushing_fails_because(world: &mut Accounts, because: String) {
    let script = &mut export_mut(world).script;
    script.push_fails = true;
    script.push_fails_because = Some(because);
}

/// Has the remote's address hold `password`, as an address pushed to over HTTPS may.
///
/// # Panics
///
/// Where no folder for the export was made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the remote's address holds the password {string}")]
fn the_address_holds_a_password(world: &mut Accounts, password: String) {
    export_mut(world).script.remotes_address_holds =
        Some(PASSWORD_ADDRESS.replace("{password}", &password));
}

/// Has every email the script sends fail, as a mail sender that is down would.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "email cannot be sent")]
fn email_cannot_be_sent(world: &mut Accounts) {
    export_mut(world).script.email_fails = true;
}

/// Has Git push again.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "pushing to the remote works")]
fn pushing_works(world: &mut Accounts) {
    export_mut(world).script.push_fails = false;
}

/// Has Git refuse every commit, as a repository that cannot be written would.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "committing fails")]
fn committing_fails(world: &mut Accounts) {
    export_mut(world).script.commit_fails = true;
}

/// Has Git commit again.
///
/// # Panics
///
/// Where no folder for the export was made.
#[given(expr = "committing works")]
fn committing_works(world: &mut Accounts) {
    export_mut(world).script.commit_fails = false;
}

/// In the repository's own list, which is not a file of the folder, so that nothing else changes.
///
/// # Panics
///
/// Where no folder for the export was made, or the repository's list of what to ignore, or its
/// folder, cannot be written.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the folder's Git is told to ignore {string}")]
fn told_to_ignore(world: &mut Accounts, pattern: String) {
    let exclude = export(world)
        .folder()
        .join(".git")
        .join("info")
        .join("exclude");
    std::fs::create_dir_all(exclude.parent().expect("its folder")).expect("its folder made");
    std::fs::write(exclude, format!("{pattern}\n")).expect("the list written");
}

/// Stages the file `name` of the folder.
///
/// # Panics
///
/// Where no folder for the export was made, or Git cannot be run or fails to stage it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the file {string} is staged")]
fn the_file_is_staged(world: &mut Accounts, name: String) {
    git(&export(world).folder(), &["add", "--", &name]);
}

/// Removes the folder's remote, `origin`.
///
/// # Panics
///
/// Where no folder for the export was made, or Git cannot be run or fails to remove it, as it does
/// where the folder has no remote called `origin`.
#[given(expr = "the folder has no remote")]
fn the_folder_has_no_remote(world: &mut Accounts) {
    git(&export(world).folder(), &["remote", "remove", "origin"]);
}
