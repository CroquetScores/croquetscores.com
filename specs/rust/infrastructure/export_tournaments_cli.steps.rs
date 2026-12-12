//! The steps of `export_tournaments_cli.feature`: the export script, run as its own function over a
//! folder of the scenario's own, which is a Git repository with a remote that is a repository on
//! the same machine. Git is the computer's own, run for real, since what the script asks of it is
//! what the scenarios are about; the screen is the scenario's, so that what was said is read. The
//! tournaments are the application's over Postgres, stood up by
//! `infrastructure/support/postgres_accounts.rs` behind the application's steps in
//! `application/support`/, as the features of the public pages have them, since the script reads
//! what those pages read. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
#[path = "../application/support/accounts.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod accounts;
#[path = "../application/support/adding_blocks.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_blocks;
#[path = "../application/support/adding_competitions.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_competitions;
#[path = "../application/support/adding_knockouts.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_knockouts;
#[path = "../application/support/adding_players.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_players;
#[path = "../application/support/adding_swisses.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_swisses;
#[path = "../application/support/adding_team_players.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_team_players;
#[path = "../application/support/adding_teams.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_teams;
#[path = "../application/support/adding_tests.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod adding_tests;
#[path = "../application/support/archiving_competitions.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod archiving_competitions;
#[path = "../application/support/archiving_players.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod archiving_players;
#[path = "../application/support/archiving_team_players.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod archiving_team_players;
#[path = "../application/support/archiving_teams.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod archiving_teams;
#[path = "../application/support/archiving_tournaments.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod archiving_tournaments;
#[path = "../application/support/asking_games.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod asking_games;
#[path = "../application/support/changing_team_player_world_ranking_names.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod changing_team_player_world_ranking_names;
#[path = "../application/support/changing_world_ranking_names.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod changing_world_ranking_names;
#[path = "../application/support/commentaries.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod commentaries;
#[path = "../application/support/confirming.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod confirming;
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "../application/support/entering_players.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod entering_players;
#[path = "../application/support/identifying_api_keys.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod identifying_api_keys;
#[path = "support/kept_accounts.rs"]
#[allow(dead_code)]
mod kept_accounts;
#[path = "../application/support/making_api_keys.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod making_api_keys;
#[path = "../application/support/manager_notes.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod manager_notes;
#[path = "support/old_site.rs"]
#[allow(dead_code)]
mod old_site;
#[path = "../application/support/opaque.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod opaque;
#[path = "support/postgres_accounts.rs"]
#[allow(dead_code)]
mod postgres_accounts;
#[path = "../application/support/reading_public_block.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod reading_public_block;
#[path = "../application/support/reading_tournament_pages.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod reading_tournament_pages;
#[path = "../application/support/registering.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod registering;
#[path = "../application/support/resetting.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod resetting;
#[path = "../application/support/sending_again.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod sending_again;
#[path = "../application/support/signing_in.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod signing_in;
#[path = "../application/support/signing_in_with_google.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod signing_in_with_google;
#[path = "../application/support/team_player_requests.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod team_player_requests;
#[path = "../application/support/team_requests.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod team_requests;
#[path = "../application/support/tournaments.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod tournaments;
#[path = "../application/support/updating_competitions.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod updating_competitions;
#[path = "../application/support/updating_teams.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod updating_teams;
#[path = "../application/support/updating_tests.rs"]
// The application's support is held to its own layer's lints, not these.
#[allow(clippy::pedantic)]
#[allow(dead_code)]
mod updating_tests;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use accounts::{Accounts, TournamentSaid};
use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::operations::tournaments::update_tournament::UpdateTournament;
use croquetscores_infrastructure::backup_cli::EmailToSend;
use croquetscores_infrastructure::export_tournaments_cli::{
    ExportSettings, ExportWorld, GitEnded, run_export_tournaments,
};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

/// The folders the scenarios of this run have made, counted so that no two have one name.
static FOLDERS: AtomicU32 = AtomicU32::new(0);

/// Git run in `folder`, as the script's world runs it and as the scenario sets its folder up.
fn run_git(folder: &Path, args: &[&str], input: Option<&str>) -> std::io::Result<GitEnded> {
    let mut child = Command::new("git")
        .args(["-c", "safe.bareRepository=all"])
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Written beside the reading of what Git says, since Git may say more than a pipe holds
    // before it has read what it was given, and each would wait on the other.
    let input = input.unwrap_or_default().to_owned();
    let writing = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            // Git may end before it has read what it was given, which is not a failure of ours:
            // its own exit says how it went.
            let _ = stdin.write_all(input.as_bytes());
        })
    });
    let ended = child.wait_with_output()?;
    if let Some(writing) = writing {
        let _ = writing.join();
    }
    Ok(GitEnded {
        code: ended.status.code().unwrap_or(1),
        said: String::from_utf8_lossy(&ended.stdout).into_owned(),
        complaint: String::from_utf8_lossy(&ended.stderr).into_owned(),
    })
}

/// Git as the scenario sets it up, which has to work.
///
/// # Panics
///
/// Where Git cannot be run, or ends in failure.
fn git(folder: &Path, args: &[&str]) -> String {
    let ended = run_git(folder, args, None).expect("Git could not be run.");
    assert_eq!(ended.code, 0, "git {args:?} failed: {}", ended.complaint);
    ended.said
}

/// What the script did, in the order it did it, so that a scenario can ask what came first.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Happened {
    /// Git was run with these arguments.
    Git(Vec<String>),
    /// A file was written at this path.
    Write(PathBuf),
}

/// What the script's world keeps from one run to the next: the scenario's screen, each Git command
/// it ran, each file it wrote and each email it sent, and whether writing or sending is to fail.
#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a failure a scenario sets on its own, and any of them may be set together"
)]
struct Script {
    said: Mutex<Vec<String>>,
    happened: Mutex<Vec<Happened>>,
    write_fails: bool,
    /// Leaving half the file behind as it fails, as a full disk would.
    write_fails_partway: bool,
    /// Git refusing as it would where the remote will not take the commit, or the folder's own
    /// repository cannot be written.
    push_fails: bool,
    /// What the remote says as it refuses, where the scenario says.
    push_fails_because: Option<String>,
    commit_fails: bool,
    emails: Mutex<Vec<EmailToSend>>,
    email_fails: bool,
    /// The address the remote is said to have, where the scenario gives it one with a password in.
    remotes_address_holds: Option<String>,
    /// A change to send while the tournaments are read: once the first has been read, after the
    /// marks were, which the run says as it goes.
    change_while_reading: Mutex<Option<UpdateTournament>>,
}

/// An address with a password in it, as a remote that is pushed to over HTTPS may have.
const PASSWORD_ADDRESS: &str = "https://deploy:{password}@git.example.com/data.git";

/// The world the script is given for a run: the computer's Git and files, the application the
/// scenario stood up, and the scenario's screen.
struct Run<'a> {
    script: &'a Script,
    mediator: &'a Mediator,
}

#[async_trait]
impl ExportWorld for Run<'_> {
    /// Runs Git in `folder` with `args`, keeping that it was asked, or refuses as the scenario said
    /// the remote or the repository would.
    ///
    /// # Panics
    ///
    /// Where a lock on what happened has been poisoned by a panic while it was held.
    async fn git(
        &self,
        folder: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> std::io::Result<GitEnded> {
        let named: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.script
            .happened
            .lock()
            .expect("what happened")
            .push(Happened::Git(named.clone()));
        let refused = |what: &str| GitEnded {
            code: 1,
            said: String::new(),
            complaint: format!("fatal: {what}"),
        };
        // Said as a remote with a password in its address would say it, which the scenario's
        // remote, a folder, cannot.
        if let Some(address) = &self.script.remotes_address_holds
            && named.starts_with(&["remote".to_owned(), "get-url".to_owned()])
        {
            return Ok(GitEnded {
                code: 0,
                said: format!("{address}\n"),
                complaint: String::new(),
            });
        }
        if self.script.push_fails && named.iter().any(|arg| arg == "push") {
            let because = self.script.push_fails_because.as_deref();
            return Ok(match &self.script.remotes_address_holds {
                Some(address) => refused(&format!(
                    "unable to access '{address}': {}",
                    because.unwrap_or("The remote is not taking pushes.")
                )),
                // In the remote's own words, where the scenario gives them.
                None => because.map_or_else(
                    || refused("The remote is not taking pushes."),
                    |because| GitEnded {
                        code: 1,
                        said: String::new(),
                        complaint: because.to_owned(),
                    },
                ),
            });
        }
        if self.script.commit_fails && named.iter().any(|arg| arg == "commit") {
            return Ok(refused("The repository cannot be written."));
        }
        run_git(folder, args, input)
    }

    fn mediator(&self) -> &Mediator {
        self.mediator
    }

    /// Writes `text` to `path`, or fails as the scenario said a full disk would, keeping that it
    /// was asked.
    ///
    /// # Panics
    ///
    /// Where a lock on what happened has been poisoned by a panic while it was held.
    fn write(&self, path: &Path, text: &str) -> std::io::Result<()> {
        self.script
            .happened
            .lock()
            .expect("what happened")
            .push(Happened::Write(path.to_owned()));
        if self.script.write_fails {
            if self.script.write_fails_partway {
                std::fs::write(path, &text.as_bytes()[..text.len() / 2])?;
            }
            return Err(std::io::Error::other("The disk is full."));
        }
        std::fs::write(path, text)
    }

    /// Sends the email, or fails as the scenario said the mail sender would.
    ///
    /// # Panics
    ///
    /// Where a lock on the emails sent has been poisoned by a panic while it was held.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        if self.script.email_fails {
            return Err("The mail sender is down.".into());
        }
        self.script
            .emails
            .lock()
            .expect("the emails")
            .push(email.clone());
        Ok(())
    }

    /// Writes `line` where the scenario can read it back, and sends the change the scenario holds
    /// once the first tournament has been read.
    ///
    /// # Panics
    ///
    /// Where a lock on the change to send, or on what was said has been poisoned by a panic while
    /// it was held. Where there is a change to send as the first tournament is read: where it is
    /// sent from a runtime of one thread, which `block_in_place` cannot leave, and where the
    /// tournament could not be changed.
    fn say(&self, line: &str) {
        if line.starts_with("Read 1 of ") {
            let change = self
                .script
                .change_while_reading
                .lock()
                .expect("the change")
                .take();
            if let Some(change) = change {
                // Sent here, while the run waits on what it said, since nothing else of the run is
                // the scenario's while the tournaments are read. Waiting on it blocks the thread
                // the scenarios are run on, which needs a runtime of more than one thread, and
                // holds up every other scenario running beside it, which is why the scenarios that
                // ask for it are run alone (@serial). The mediator keeps its own unit of work for
                // the change, as it does for each request.
                tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(self.mediator.send(change))
                })
                .expect("The tournament was changed.");
            }
        }
        self.script
            .said
            .lock()
            .expect("what was said")
            .push(line.to_owned());
    }
}

/// What a scenario keeps of the script and its run, behind the application's world.
struct Export {
    /// The folder made for the scenario, which holds the folder for the export, called "export",
    /// and its remote beside it.
    root: PathBuf,
    /// Who is told of a failure.
    administrator_email_address: String,
    script: Script,
    exit: Option<Exit>,
    /// What the file last read says, once one has been read.
    read: Option<serde_json::Value>,
    /// What each file of the folder said as the last run began, by its name from the folder.
    before: BTreeMap<String, String>,
}

// The folder made for the scenario is its own and goes with it, whether it passed or not.
impl Drop for Export {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Export {
    /// The folder for the export.
    fn folder(&self) -> PathBuf {
        self.root.join("export")
    }

    /// The bare repository beside the folder, which the scenarios make its remote.
    fn remote(&self) -> PathBuf {
        self.root.join("remote.git")
    }

    /// Everything the script said, a line each.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn said(&self) -> String {
        self.script.said.lock().expect("what was said").join("\n")
    }

    /// Every file the folder holds, by its name from the folder, leaving out what Git keeps of its
    /// own. Nothing where the folder is not there. Named with "/" whatever the computer separates
    /// folders with, as the features name them, so that they read the same on Windows.
    ///
    /// # Panics
    ///
    /// As `held` does: where a file of the folder cannot be read, which is never in practice once
    /// the folder could be.
    fn files(&self) -> Vec<String> {
        /// Adds the name of every file under `folder`, from `from`, to `files`, leaving out what
        /// Git keeps of its own.
        ///
        /// # Panics
        ///
        /// Where a file of `folder` cannot be read; and, never in practice, where a file found
        /// under `from` is not under it.
        fn held(folder: &Path, from: &Path, files: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(folder) else {
                return;
            };
            for entry in entries {
                let path = entry.expect("a file of the folder").path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|name| name != ".git") {
                        held(&path, from, files);
                    }
                } else {
                    let name = path.strip_prefix(from).expect("under the folder");
                    let parts: Vec<_> = name
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy().into_owned())
                        .collect();
                    files.push(parts.join("/"));
                }
            }
        }
        let mut files = Vec::new();
        held(&self.folder(), &self.folder(), &mut files);
        files.sort();
        files
    }
}

/// What the scenario keeps of the script and its run.
///
/// # Panics
///
/// Where the export was not stood up behind the world, as `Opaque::get` says.
fn export(world: &Accounts) -> &Export {
    world.script.get::<Export>()
}

/// What the scenario keeps of the script and its run, to be told otherwise.
///
/// # Panics
///
/// Where the export was not stood up behind the world, as `Opaque::get_mut` says.
fn export_mut(world: &mut Accounts) -> &mut Export {
    world.script.get_mut::<Export>()
}

// The folder and what it is told ----------------------------------------------------------------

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
/// held.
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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

// The run ---------------------------------------------------------------------------------------

/// Told what the command line would give it, each word an argument, from the folder made for the
/// scenario, so that "export" names the folder for the export.
///
/// # Panics
///
/// Where no folder for the export was made; where a file of the folder cannot be read; where a lock
/// on what was said has been poisoned by a panic while it was held; where no part of the
/// application has been stood up, as `Accounts::mediator` says; and where the script's world panics
/// as it runs, as the methods of `Run` say.
#[when(expr = "the export script is run with {string}")]
#[when(expr = "the export script is run again with {string}")]
#[given(expr = "the export script has been run with {string}")]
async fn the_script_is_run(world: &mut Accounts, arguments: String) {
    let args: Vec<String> = arguments.split_whitespace().map(str::to_owned).collect();
    let made = export_mut(world);
    made.script.said.lock().expect("what was said").clear();
    made.before = made
        .files()
        .into_iter()
        .map(|name| {
            let text = std::fs::read_to_string(made.folder().join(&name)).expect("a file's text");
            (name, text)
        })
        .collect();
    let made = export(world);
    let settings = ExportSettings {
        administrator: made.administrator_email_address.clone(),
        working_folder: made.root.clone(),
    };
    let run = Run {
        script: &made.script,
        mediator: world.mediator(),
    };
    let exit = run_export_tournaments(&args, &settings, &run).await;
    export_mut(world).exit = Some(exit);
}

// How it ended and what it said -----------------------------------------------------------------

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
#[allow(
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

// The email -------------------------------------------------------------------------------------

impl Export {
    /// The email sent last.
    ///
    /// # Panics
    ///
    /// Where a lock on the emails sent has been poisoned by a panic while it was held, or where
    /// no email was sent.
    fn last_email(&self) -> EmailToSend {
        self.script
            .emails
            .lock()
            .expect("the emails")
            .last()
            .cloned()
            .expect("No email was sent.")
    }

    /// The subject and the body of the email sent last.
    ///
    /// # Panics
    ///
    /// As `last_email` does: where no email was sent, or the lock on the emails has been poisoned.
    fn email_text(&self) -> String {
        let email = self.last_email();
        format!("{}\n{}", email.subject, email.body)
    }
}

/// Asserts that the email sent last says `words`, in its subject or its body.
///
/// # Panics
///
/// Where the email sent last does not say `words`; where the export was not stood up behind the
/// world; and, as `Export::last_email` does, where no email was sent.
fn the_email_says(world: &Accounts, words: &str) {
    let text = export(world).email_text();
    assert!(text.contains(words), "The email says {text}");
}

/// Checks the email sent last was sent to `to`.
///
/// # Panics
///
/// Where it was sent to another address; or, as `Export::last_email` does, where no folder for the
/// export was made, no email was sent, or a lock on the emails has been poisoned by a panic while
/// it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email was sent to {string}")]
fn an_email_was_sent_to(world: &mut Accounts, to: String) {
    assert_eq!(export(world).last_email().to, to);
}

/// Checks the email sent last says the folder is not there.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the folder is not there")]
fn the_email_says_not_there(world: &mut Accounts) {
    the_email_says(world, "the folder is not there");
}

/// Checks the email sent last says the failure was pulling the folder.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was pulling the folder")]
fn the_email_says_not_pulled(world: &mut Accounts) {
    the_email_says(world, "The failure was pulling the folder.");
}

/// Checks the email sent last says the failure was writing a file.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was writing a file")]
fn the_email_says_writing_failed(world: &mut Accounts) {
    the_email_says(world, "The failure was writing a file.");
}

/// Checks the email sent last says the failure was pushing the folder.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[then(expr = "the email says the failure was pushing the folder")]
fn the_email_says_pushing_failed(world: &mut Accounts) {
    the_email_says(world, "The failure was pushing the folder.");
}

/// Checks the email sent last says why, in the words `why`.
///
/// # Panics
///
/// Where it does not; or, as `the_email_says` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says why: {string}")]
fn the_email_says_why(world: &mut Accounts, why: String) {
    the_email_says(world, &format!("Why: {why}"));
}

/// Checks the subject of the email sent last is `subject`.
///
/// # Panics
///
/// Where it is another; or, as `Export::last_email` does, where no folder for the export was made,
/// no email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email subject is {string}")]
fn the_email_subject_is(world: &mut Accounts, subject: String) {
    assert_eq!(export(world).last_email().subject, subject);
}

/// Checks the email sent last does not say `text`, in its subject or its body.
///
/// # Panics
///
/// Where it does; or, as `Export::email_text` does, where no folder for the export was made, no
/// email was sent, or a lock on the emails has been poisoned by a panic while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email does not contain {string}")]
fn the_email_does_not_contain(world: &mut Accounts, text: String) {
    let said = export(world).email_text();
    assert!(!said.contains(&text), "The email says {said}");
}

/// Checks the script sent no email.
///
/// # Panics
///
/// Where it sent one; where no folder for the export was made; or where a lock on the emails has
/// been poisoned by a panic while it was held.
#[then(expr = "no email was sent")]
fn no_email_was_sent(world: &mut Accounts) {
    let emails = export(world)
        .script
        .emails
        .lock()
        .expect("the emails")
        .len();
    assert_eq!(emails, 0);
}

// What the folder holds -------------------------------------------------------------------------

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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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
#[allow(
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

// What a file says -------------------------------------------------------------------------------

/// What the file `name` of the folder says.
///
/// # Panics
///
/// Where the export was not stood up behind the world, or the file `name` of the folder cannot be
/// read.
fn text_of(world: &Accounts, name: &str) -> String {
    std::fs::read_to_string(export(world).folder().join(name))
        .unwrap_or_else(|failure| panic!("{name} could not be read: {failure}"))
}

/// The text itself, and not what it says read as JSON, so that nothing is missed for being under a
/// name the scenario did not think to look at.
///
/// # Panics
///
/// Where the file says `words`; or, as `text_of` does, where no folder for the export was made or
/// the file cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} does not contain {string}")]
fn does_not_contain(world: &mut Accounts, name: String, words: String) {
    let text = text_of(world, &name);
    assert!(!text.contains(&words), "{name} says {words}: {text}");
}

/// Reads the file `name` of the folder as JSON, for the steps that ask what the file last read
/// says.
///
/// # Panics
///
/// Where the file is not JSON; or, as `text_of` does, where no folder for the export was made or
/// the file cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the file {string} is read")]
fn the_file_is_read(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    let said = serde_json::from_str(&text).unwrap_or_else(|failure| panic!("{name}: {failure}"));
    export_mut(world).read = Some(said);
}

/// Checks the file `name` of the folder is JSON.
///
/// # Panics
///
/// Where it is not; or, as `text_of` does, where no folder for the export was made or the file
/// cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} is JSON")]
fn the_file_is_json(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    serde_json::from_str::<serde_json::Value>(&text)
        .unwrap_or_else(|failure| panic!("{name}: {failure}"));
}

/// What the text given says with each id put in where the text names it: the ids are the site's
/// own and new each scenario, so the text says "the id" where the tournament's goes, and "the id
/// of" a player or a competition, by its name, or "the id of the last game", where theirs go.
///
/// # Panics
///
/// Where no tournament called `called` was created, nothing keeps tournaments, or nothing is kept
/// of the tournament.
async fn with_the_ids(world: &Accounts, given: &str, called: &str) -> String {
    let id = world.tournament_named(called);
    let tournament = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {called}."));
    let mut ids: Vec<(String, String)> = tournament
        .players()
        .into_iter()
        .map(|player| (player.name().to_string(), player.id().to_string()))
        .collect();
    for competition in tournament.competitions() {
        let reference = &competition.reference;
        ids.push((reference.name().to_string(), reference.id().to_string()));
    }
    if let Some(game) = &world.tournaments.last_game {
        ids.push(("the last game".to_owned(), game.to_string()));
    }
    // The longest name first, so that a name that starts another does not take its place; and
    // each of them before the tournament, since the words for their ids end with the words for
    // the tournament's.
    ids.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let mut text = given.to_owned();
    for (name, id) in ids {
        text = text.replace(&format!("the id of {name}"), &id);
    }
    text.replace("the id", id.value())
}

/// The whole of the file, to the letter, since a folder is the same whichever site wrote it: the
/// names in their order, two spaces a step in, and a new line at its end.
///
/// # Panics
///
/// Where the file says anything else; where the step has no text; where no folder for the export
/// was made or the file cannot be read; or, as `with_the_ids` does, where no tournament called
/// `called` was created, nothing keeps tournaments, or nothing is kept of the tournament.
#[then(expr = "the file {string} is, with the id the site keeps {string} by:")]
async fn the_file_is(
    world: &mut Accounts,
    name: String,
    called: String,
    step: &cucumber::gherkin::Step,
) {
    let given = step.docstring.as_ref().expect("the text of the file");
    let expected = with_the_ids(world, given.trim(), &called).await;
    assert_eq!(text_of(world, &name), format!("{expected}\n"));
}

/// The end of the file, to the letter, from where its competitions start: the lines are given as
/// the file has them, two spaces in, which the feature's own layout takes off the first of them.
///
/// # Panics
///
/// Where the end of the file says anything else, or the file says nothing of its competitions;
/// where the step has no text; where no folder for the export was made or the file cannot be read;
/// or, as `with_the_ids` does, where no tournament called `called` was created, nothing keeps
/// tournaments, or nothing is kept of the tournament.
#[then(
    expr = "the file {string} says of its competitions, with the ids the site keeps {string} by:"
)]
async fn says_of_its_competitions(
    world: &mut Accounts,
    name: String,
    called: String,
    step: &cucumber::gherkin::Step,
) {
    let given = step.docstring.as_ref().expect("the end of the file");
    let expected = with_the_ids(world, given.trim(), &called).await;
    let text = text_of(world, &name);
    let from = text
        .find("\"competitions\"")
        .unwrap_or_else(|| panic!("{name} says nothing of its competitions: {text}"));
    assert_eq!(text[from..], format!("{expected}\n"));
}

/// What the file last read says under `name`.
///
/// # Panics
///
/// Where the export was not stood up behind the world, no file has been read, or the file says
/// nothing under `name`.
fn said_of(world: &Accounts, name: &str) -> serde_json::Value {
    let read = export(world).read.as_ref().expect("No file has been read.");
    read.get(name)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {name}: {read}"))
}

/// Checks the file last read says the tournament's name is `name`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the tournament's name is {string}")]
fn says_the_name(world: &mut Accounts, name: String) {
    assert_eq!(said_of(world, "name"), name);
}

/// Checks the file last read says the sport is `sport`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `sport`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the sport is {string}")]
fn says_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(said_of(world, "sport"), sport);
}

/// Checks the file last read says the first day is `day`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `firstDay`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the first day is {string}")]
fn says_the_first_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "firstDay"), day);
}

/// Checks the file last read says the last day is `day`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `lastDay`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the last day is {string}")]
fn says_the_last_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "lastDay"), day);
}

/// Checks the file last read says the country is `country`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `country`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the country is {string}")]
fn says_the_country(world: &mut Accounts, country: String) {
    assert_eq!(said_of(world, "country"), country);
}

/// Checks the file last read says the region is `region`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `region`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the region is {string}")]
fn says_the_region(world: &mut Accounts, region: String) {
    assert_eq!(said_of(world, "region"), region);
}

/// Checks the file last read says the layout is version `layout`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `layout`.
#[then(expr = "the file says the layout is version {int}")]
fn says_the_layout(world: &mut Accounts, layout: u32) {
    assert_eq!(said_of(world, "layout"), layout);
}

/// Checks the file last read says the tournament's id is the one the site keeps the tournament
/// `name` by.
///
/// # Panics
///
/// Where it says another; where no tournament called `name` was created; or, as `said_of` does,
/// where no folder for the export was made, no file has been read, or it says no id.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the tournament's id is the one the site keeps {string} by")]
fn says_the_id(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(said_of(world, "tournamentId"), id.value());
}

/// Checks the file last read says the tournament is, or is not, national or international, as the
/// step says.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `level`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the file says the tournament is (not )?(national|international)$")]
fn says_whether(world: &mut Accounts, not: String, level: String) {
    assert_eq!(said_of(world, &level), not.is_empty());
}

// Who played ------------------------------------------------------------------------------------

/// The text itself, since a list of nothing read as JSON is the same however it was written.
///
/// # Panics
///
/// Where the line says them otherwise, or the file has no line of its players; or, as `text_of`
/// does, where no folder for the export was made or the file cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} writes its players as {string}")]
fn writes_its_players_as(world: &mut Accounts, name: String, written: String) {
    let text = text_of(world, &name);
    let line = text
        .lines()
        .find(|line| line.starts_with("  \"players\": "))
        .unwrap_or_else(|| panic!("{name} does not say who played: {text}"));
    // Without the comma that says more follows, which is not what the scenario is about.
    assert_eq!(
        line.trim_end_matches(','),
        format!("  \"players\": {written}")
    );
}

/// The player the file last read calls `name`, or nothing where it names none.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the players; and where the
/// players are not a list.
fn player_said(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "players")
        .as_array()
        .expect("The players are not a list.")
        .iter()
        .find(|player| player["name"] == name)
        .cloned()
}

/// What the file last read says under `of` of the player it calls `name`.
///
/// # Panics
///
/// As `player_said` does, where no file has been read or its players are not a list; where the file
/// does not name the player; and where it says nothing under `of` for them.
fn said_of_player(world: &Accounts, name: &str, of: &str) -> serde_json::Value {
    let player = player_said(world, name)
        .unwrap_or_else(|| panic!("The file does not name the player {name}."));
    player
        .get(of)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {of} for {name}: {player}"))
}

/// Checks the first player the file last read names is `name`.
///
/// # Panics
///
/// Where it is another, or there is none; or, as `said_of` does, where no folder for the export was
/// made, no file has been read, or it says nothing of the players.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player named is {string}")]
fn first_player_named(world: &mut Accounts, name: String) {
    let players = said_of(world, "players");
    assert_eq!(players[0]["name"], name);
}

/// Checks the file last read names the player `name`.
///
/// # Panics
///
/// Where it does not; or, as `player_said` does, where no folder for the export was made, no file
/// has been read, or it says nothing of the players or they are not a list.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the player {string}")]
fn names_the_player(world: &mut Accounts, name: String) {
    assert!(player_said(world, &name).is_some());
}

/// Checks the file last read does not name the player `name`.
///
/// # Panics
///
/// Where it does; or, as `player_said` does, where no folder for the export was made, no file has
/// been read, or it says nothing of the players or they are not a list.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the player {string}")]
fn does_not_name_the_player(world: &mut Accounts, name: String) {
    assert_eq!(player_said(world, &name), None);
}

/// Checks the file last read says the id of the player `name` is the one the tournament keeps them
/// by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `said_of_player` does, where no folder for the
/// export was made, no file has been read, it does not name the player, or it says no id for them.
#[then(
    expr = "the file says the id of the player {string} is the one the tournament keeps them by"
)]
async fn says_the_players_id(world: &mut Accounts, name: String) {
    let kept = world.tournament_player_called(&name).await;
    assert_eq!(said_of_player(world, &name, "playerId"), kept.to_string());
}

/// Checks the file last read says the player `name` represents `representing`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `representing` for
/// them.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} represents {string}")]
fn says_represents(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(said_of_player(world, &name, "representing"), representing);
}

/// Checks the file last read says the player `name` represents nothing.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `representing` for
/// them.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} represents nothing")]
fn says_represents_nothing(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "representing").is_null());
}

/// Checks the file last read says the world rankings know the player `name` as `known_as`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `worldRankingName`
/// for them.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the world rankings know {string} as {string}")]
fn says_the_world_rankings_know(world: &mut Accounts, name: String, known_as: String) {
    assert_eq!(said_of_player(world, &name, "worldRankingName"), known_as);
}

/// Checks the file last read says the player `name` has the handicap `handicap`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `handicap` for
/// them.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} has the handicap {string}")]
fn says_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(said_of_player(world, &name, "handicap"), handicap);
}

/// Checks the file last read says the player `name` has no handicap.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of_player` does, where no folder for the export was made,
/// no file has been read, it does not name the player, or it says nothing under `handicap` for
/// them.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says {string} has no handicap")]
fn says_no_handicap(world: &mut Accounts, name: String) {
    assert!(said_of_player(world, &name, "handicap").is_null());
}

// What was played -------------------------------------------------------------------------------

/// The competition the file last read calls `name`, where it names one.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the competitions; and where
/// the competitions are not a list.
fn competition_found(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "competitions")
        .as_array()
        .expect("The competitions are not a list.")
        .iter()
        .find(|competition| competition["name"] == name)
        .cloned()
}

/// The competition the file last read calls `name`.
///
/// # Panics
///
/// As `competition_found` does, where no file has been read or its competitions are not a list; and
/// where the file does not name the competition.
fn competition_said(world: &Accounts, name: &str) -> serde_json::Value {
    competition_found(world, name)
        .unwrap_or_else(|| panic!("The file does not name the competition {name}."))
}

/// Checks the file last read does not name the competition `name`.
///
/// # Panics
///
/// Where it does; or, as `competition_found` does, where no folder for the export was made, no file
/// has been read, or it says nothing of the competitions or they are not a list.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the competition {string}")]
fn does_not_name_the_competition(world: &mut Accounts, name: String) {
    assert_eq!(competition_found(world, &name), None);
}

/// The one of `things` under `of` that `place` says, as "first".
///
/// # Panics
///
/// Where `thing` has no list under `of`; where `place` is not a place a scenario says, as
/// `adding_competitions::round_index` says; and where the list has nothing in that place.
fn placed(thing: &serde_json::Value, of: &str, place: &str) -> serde_json::Value {
    let things = thing[of]
        .as_array()
        .unwrap_or_else(|| panic!("There is no list of {of}: {thing}"));
    things
        .get(adding_competitions::round_index(place))
        .cloned()
        .unwrap_or_else(|| panic!("There is no {place} of {of}: {thing}"))
}

/// The game of the competition the file last read calls `competition` that `place` says, as
/// "first".
///
/// # Panics
///
/// As `competition_said` and `placed` do: where the file last read does not name the competition,
/// or has no game in that place.
fn game_said(world: &Accounts, place: &str, competition: &str) -> serde_json::Value {
    placed(&competition_said(world, competition), "games", place)
}

/// The match of the competition the file last read calls `competition` that `place` says, as
/// "first".
///
/// # Panics
///
/// As `competition_said` and `placed` do: where the file last read does not name the competition,
/// or has no match in that place.
fn match_said(world: &Accounts, place: &str, competition: &str) -> serde_json::Value {
    placed(&competition_said(world, competition), "matches", place)
}

/// The names of the two a game or a match is between, in the order it has them.
///
/// # Panics
///
/// Where `thing` has no list of players.
fn between(thing: &serde_json::Value) -> Vec<serde_json::Value> {
    let players = thing["players"].as_array().expect("its players");
    players.iter().map(|each| each["name"].clone()).collect()
}

/// What `game` says under `of` of the player it calls `name`.
///
/// # Panics
///
/// Where `game` has no list of players, or `name` did not play in it.
fn said_of_side(game: &serde_json::Value, name: &str, of: &str) -> serde_json::Value {
    let players = game["players"].as_array().expect("its players");
    let player = players
        .iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("{name} did not play: {game}"));
    player[of].clone()
}

/// The id of the game the scenario played last.
///
/// # Panics
///
/// Where the scenario has no game.
fn last_game(world: &Accounts) -> String {
    let game = world.tournaments.last_game.as_ref();
    game.expect("The scenario has no game.").to_string()
}

/// Checks the file last read names the competition `name`.
///
/// # Panics
///
/// As `competition_said` does: where no folder for the export was made, no file has been read, its
/// competitions are not a list, or it does not name the competition.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the competition {string}")]
fn names_the_competition(world: &mut Accounts, name: String) {
    competition_said(world, &name);
}

/// Checks the file last read says the id of the competition `name` is the one the tournament keeps
/// it by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says; or, as `competition_said` does, where no folder for the
/// export was made, no file has been read, or it does not name the competition.
#[then(
    expr = "the file says the id of the competition {string} is the one the tournament keeps it by"
)]
async fn says_the_competitions_id(world: &mut Accounts, name: String) {
    let kept = world.competition_called(&name).await;
    assert_eq!(
        competition_said(world, &name)["competitionId"],
        kept.reference.id().to_string()
    );
}

/// Checks the file last read gives the competitions `first` and `second` ids of their own.
///
/// # Panics
///
/// Where they are the same; or, as `competition_said` does, where no folder for the export was
/// made, no file has been read, or it does not name either competition.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the ids of the competitions {string} and {string} differ")]
fn competition_ids_differ(world: &mut Accounts, first: String, second: String) {
    assert_ne!(
        competition_said(world, &first)["competitionId"],
        competition_said(world, &second)["competitionId"]
    );
}

/// Checks the file last read says the competition `name` is of the kind `kind`.
///
/// # Panics
///
/// Where it says another; or, as `competition_said` does, where no folder for the export was made,
/// no file has been read, or it does not name the competition.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the file says "([^"]*)" is a (block|knockout|Swiss)$"#)]
fn says_the_kind(world: &mut Accounts, name: String, kind: String) {
    assert_eq!(competition_said(world, &name)["kind"], kind.to_lowercase());
}

/// Checks the `place` game of the competition `competition` in the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `game_said` does, where no folder for the export was made, no
/// file has been read, it does not name the competition, or the competition has no game in that
/// place, `place` is not a place a scenario says, or the game has no list of players, as `between`
/// says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of {string} is between {string} and {string}")]
fn game_is_between(
    world: &mut Accounts,
    place: String,
    competition: String,
    first: String,
    second: String,
) {
    assert_eq!(
        between(&game_said(world, &place, &competition)),
        [first, second]
    );
}

/// Checks the first game of the competition `competition` in the file last read has the id the
/// competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as `game_said`
/// does, where no folder for the export was made, no file has been read, it does not name the
/// competition, or the competition has no game in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game of {string} has the id the competition keeps its last game by")]
fn game_has_the_id(world: &mut Accounts, competition: String) {
    assert_eq!(
        game_said(world, "first", &competition)["gameId"],
        last_game(world)
    );
}

/// Checks the first and second games of the competition `competition` in the file last read have
/// ids of their own.
///
/// # Panics
///
/// Where they are the same; or, as `game_said` does, where no folder for the export was made, no
/// file has been read, it does not name the competition, or the competition has no game in that
/// place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the ids of the first and second games of {string} differ")]
fn game_ids_differ(world: &mut Accounts, competition: String) {
    assert_ne!(
        game_said(world, "first", &competition)["gameId"],
        game_said(world, "second", &competition)["gameId"]
    );
}

/// Checks the first game of the competition `competition` in the file last read gives the player
/// `name` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `game_said` does, where no folder for the
/// export was made, no file has been read, it does not name the competition, or the competition has
/// no game in that place, or `name` did not play in the game, as `said_of_side` says.
#[then(
    expr = "in the first game of {string} the id of {string} is the one the tournament keeps them by"
)]
async fn game_says_the_players_id(world: &mut Accounts, competition: String, name: String) {
    let kept = world.tournament_player_called(&name).await;
    let game = game_said(world, "first", &competition);
    assert_eq!(said_of_side(&game, &name, "playerId"), kept.to_string());
}

/// Checks the player `name` scored `score` in the first game of the competition `competition`, as
/// the file last read says.
///
/// # Panics
///
/// Where it says another score; or, as `game_said` does, where no folder for the export was made,
/// no file has been read, it does not name the competition, or the competition has no game in that
/// place, or `name` did not play in the game, as `said_of_side` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "in the first game of {string} {string} scored {int}")]
fn game_says_the_score(world: &mut Accounts, competition: String, name: String, score: u32) {
    let game = game_said(world, "first", &competition);
    assert_eq!(said_of_side(&game, &name, "score"), score.to_string());
}

/// Checks the first game of the competition `competition` in the file last read is, or is not,
/// withdrawn or drawn, as the step says.
///
/// # Panics
///
/// Where it is otherwise; or, as `game_said` does, where no folder for the export was made, no file
/// has been read, it does not name the competition, or the competition has no game in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the first game of "([^"]*)" is (not )?(withdrawn|drawn)$"#)]
fn game_is(world: &mut Accounts, competition: String, not: String, which: String) {
    assert_eq!(
        game_said(world, "first", &competition)[which.as_str()],
        not.is_empty()
    );
}

/// Checks the competition `competition` in the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `competition_said` does, where no
/// folder for the export was made, no file has been read, or it does not name the competition.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} has {int} game")]
fn has_games(world: &mut Accounts, competition: String, count: usize) {
    let said = competition_said(world, &competition);
    assert_eq!(said["games"].as_array().expect("its games").len(), count);
}

/// Checks the `place` match of the competition `competition` in the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_said` does, where no folder for the export was made,
/// no file has been read, or it does not name the competition, `place` is not a place a scenario
/// says, or the competition has no match in that place; or where the match has no list of players,
/// as `between` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of {string} is between {string} and {string}")]
fn match_is_between(
    world: &mut Accounts,
    place: String,
    competition: String,
    first: String,
    second: String,
) {
    assert_eq!(
        between(&match_said(world, &place, &competition)),
        [first, second]
    );
}

/// Checks the second game of the first match of the competition `competition` in the file last read
/// is between `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_said` and `placed` do, where no folder for the export
/// was made, no file has been read, or it does not name the competition, the competition has no
/// first match, or the match no second game; or where the game has no list of players, as `between`
/// says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second game of the first match of {string} is between {string} and {string}")]
fn game_of_match_is_between(
    world: &mut Accounts,
    competition: String,
    first: String,
    second: String,
) {
    let game = placed(&match_said(world, "first", &competition), "games", "second");
    assert_eq!(between(&game), [first, second]);
}

/// Checks the first game of the first match of the competition `competition` in the file last read
/// has the id the competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as `match_said`
/// and `placed` do, where no folder for the export was made, no file has been read, or it does not
/// name the competition, the competition has no first match, or the match no first game.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first game of the first match of {string} has the id the competition keeps its last game by"
)]
fn game_of_match_has_the_id(world: &mut Accounts, competition: String) {
    let game = placed(&match_said(world, "first", &competition), "games", "first");
    assert_eq!(game["gameId"], last_game(world));
}

/// Checks the first game of the first match of the competition `competition` in the file last read
/// gives the player `name` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `match_said`, `placed` and `said_of_side` do,
/// where no folder for the export was made, no file has been read, or it does not name the
/// competition, the competition has no first match, the match no first game, or `name` did not play
/// in it.
#[then(
    expr = "in the first game of the first match of {string} the id of {string} is the one the tournament keeps them by"
)]
async fn game_of_match_says_the_players_id(
    world: &mut Accounts,
    competition: String,
    name: String,
) {
    let kept = world.tournament_player_called(&name).await;
    let game = placed(&match_said(world, "first", &competition), "games", "first");
    assert_eq!(said_of_side(&game, &name, "playerId"), kept.to_string());
}

/// Checks the first match of the competition `competition` in the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `match_said` does, where no folder for
/// the export was made, no file has been read, or it does not name the competition, or the
/// competition has no first match.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first match of {string} has {int} games")]
fn match_has_games(world: &mut Accounts, competition: String, count: usize) {
    let said = match_said(world, "first", &competition);
    assert_eq!(said["games"].as_array().expect("its games").len(), count);
}

// The teams and the tests -----------------------------------------------------------------------

/// The team the file last read calls `name`, where it names one.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the teams; and where the
/// teams are not a list.
fn team_found(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "teams")
        .as_array()
        .expect("The teams are not a list.")
        .iter()
        .find(|team| team["name"] == name)
        .cloned()
}

/// The team the file last read calls `name`.
///
/// # Panics
///
/// As `team_found` does, where no file has been read or its teams are not a list; and where the
/// file does not name the team.
fn team_said(world: &Accounts, name: &str) -> serde_json::Value {
    team_found(world, name).unwrap_or_else(|| panic!("The file does not name the team {name}."))
}

/// The player of the team `team` the file calls `name`, where it names one.
///
/// # Panics
///
/// As `team_said` does, where the file last read does not name the team; and where the team's
/// players are not a list.
fn team_player_found(world: &Accounts, team: &str, name: &str) -> Option<serde_json::Value> {
    team_said(world, team)["players"]
        .as_array()
        .expect("The team's players are not a list.")
        .iter()
        .find(|player| player["name"] == name)
        .cloned()
}

/// The player of the team `team` the file last read calls `name`.
///
/// # Panics
///
/// As `team_player_found` does, where the file last read does not name the team; and where it does
/// not name the player of the team.
fn team_player_said(world: &Accounts, team: &str, name: &str) -> serde_json::Value {
    team_player_found(world, team, name)
        .unwrap_or_else(|| panic!("The file does not name {name} of the team {team}."))
}

/// What the tournament keeps the player of the team `team` called `name` by.
///
/// # Panics
///
/// Where nothing keeps tournaments; where no tournament has a team called `team`; and where the
/// team has no player called `name`.
async fn team_player_kept(world: &Accounts, team: &str, name: &str) -> String {
    let kept = world
        .team_called(team)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {team}."));
    kept.players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The team {team} has no player called {name}."))
        .id()
        .to_string()
}

/// The test that `place` says, as "first", of the file last read.
///
/// # Panics
///
/// Where the export was not stood up behind the world or no file has been read; and, as `placed`
/// does, where the file has no list of tests or no test in that place.
fn test_said(world: &Accounts, place: &str) -> serde_json::Value {
    let read = export(world).read.clone().expect("No file has been read.");
    placed(&read, "tests", place)
}

/// The match that `place` says of the first test of the file last read.
///
/// # Panics
///
/// As `test_said` and `placed` do: where no file has been read, or it has no first test or no match
/// of it in that place.
fn match_of_test(world: &Accounts, place: &str) -> serde_json::Value {
    placed(&test_said(world, "first"), "matches", place)
}

/// The first game of the first match of the first test of the file last read.
///
/// # Panics
///
/// As `match_of_test` and `placed` do: where no file has been read, or it has no first test, or its
/// first match has no first game.
fn first_game_of_test(world: &Accounts) -> serde_json::Value {
    placed(&match_of_test(world, "first"), "games", "first")
}

/// Checks the file last read names the team `name`.
///
/// # Panics
///
/// As `team_said` does: where no folder for the export was made, no file has been read, it says
/// nothing of the teams or they are not a list, or it does not name the team.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the team {string}")]
fn names_the_team(world: &mut Accounts, name: String) {
    team_said(world, &name);
}

/// Checks the file last read does not name the team `name`.
///
/// # Panics
///
/// Where it does; or, as `team_found` does, where no folder for the export was made, no file has
/// been read, or it says nothing of the teams or they are not a list.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the team {string}")]
fn does_not_name_the_team(world: &mut Accounts, name: String) {
    assert_eq!(team_found(world, &name), None);
}

/// Checks the file last read says the team `name` is known for short as `short`.
///
/// # Panics
///
/// Where it says otherwise; or, as `team_said` does, where no folder for the export was made, no
/// file has been read, it says nothing of the teams or they are not a list, or it does not name the
/// team.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} is known for short as {string}")]
fn team_known_for_short(world: &mut Accounts, name: String, short: String) {
    assert_eq!(team_said(world, &name)["shortName"], short);
}

/// Checks the file last read names the player `name` of the team `team`.
///
/// # Panics
///
/// As `team_player_said` does: where no folder for the export was made, no file has been read, it
/// does not name the team, the team's players are not a list, or it does not name the player of the
/// team.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} has the player {string}")]
fn team_has_the_player(world: &mut Accounts, team: String, name: String) {
    team_player_said(world, &team, &name);
}

/// Checks the file last read does not name the player `name` of the team `team`.
///
/// # Panics
///
/// Where it does; or, as `team_player_found` does, where no folder for the export was made, no file
/// has been read, it does not name the team, or the team's players are not a list.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} does not have the player {string}")]
fn team_does_not_have_the_player(world: &mut Accounts, team: String, name: String) {
    assert_eq!(team_player_found(world, &team, &name), None);
}

/// Checks the file last read says the world rankings know the player `name` of the team `team` as
/// `known_as`.
///
/// # Panics
///
/// Where it says otherwise; or, as `team_player_said` does, where no folder for the export was
/// made, no file has been read, or it does not name the team or the player of it.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the world rankings know {string} of the team {string} as {string}")]
fn team_player_known_as(world: &mut Accounts, name: String, team: String, known_as: String) {
    assert_eq!(
        team_player_said(world, &team, &name)["worldRankingName"],
        known_as
    );
}

/// Checks the file last read names no player outside a team.
///
/// # Panics
///
/// Where it names some; or where no folder for the export was made, no file has been read.
#[then(expr = "the file does not name a player outside a team")]
fn no_player_outside_a_team(world: &mut Accounts) {
    let read = export(world).read.as_ref().expect("No file has been read.");
    assert_eq!(read.get("players"), None);
}

/// Checks the file last read says the id of the player `name` of the team `team` is the one the
/// tournament keeps them by.
///
/// # Panics
///
/// Where it says another; as `team_player_kept` does, where nothing keeps tournaments, no
/// tournament has a team called `team`, or the team has no player called `name`; or, as
/// `team_player_said` does, where no folder for the export was made, no file has been read, or it
/// does not name the team or the player of it.
#[then(
    expr = "the file says the id of the player {string} of the team {string} is the one the tournament keeps them by"
)]
async fn says_the_team_players_id(world: &mut Accounts, name: String, team: String) {
    let kept = team_player_kept(world, &team, &name).await;
    assert_eq!(team_player_said(world, &team, &name)["playerId"], kept);
}

/// Checks the `place` test of the file last read is between the teams `first` and `second`, in that
/// order.
///
/// # Panics
///
/// Where it is between others; or, as `test_said` does, where no folder for the export was made, no
/// file has been read, `place` is not a place a scenario says, or the file has no list of tests or
/// no test in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is between {string} and {string}")]
fn test_is_between(world: &mut Accounts, place: String, first: String, second: String) {
    assert_eq!(
        test_said(world, &place)["teams"],
        serde_json::json!([first, second])
    );
}

/// Checks the first team of the first test of the file last read is `name`.
///
/// # Panics
///
/// Where it is another; or, as `test_said` does, where no folder for the export was made, no file
/// has been read, the file has no list of tests or no test in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first team of the first test is {string}")]
fn first_team_of_the_test(world: &mut Accounts, name: String) {
    assert_eq!(test_said(world, "first")["teams"][0], name);
}

/// Checks the first test of the file last read says each match is the best of `best_of` games.
///
/// # Panics
///
/// Where it says otherwise; or, as `test_said` does, where no folder for the export was made, no
/// file has been read, the file has no list of tests or no test in that place.
#[then(expr = "the first test says each match is the best of {int}")]
fn test_is_the_best_of(world: &mut Accounts, best_of: u32) {
    assert_eq!(test_said(world, "first")["bestOf"], best_of);
}

/// Checks the `place` match of the first test of the file last read is between `first` and
/// `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_of_test` does, where no folder for the export was
/// made, no file has been read, `place` is not a place a scenario says, or the file has no first
/// test or the test no match in that place; or where the match has no list of players, as `between`
/// says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of the first test is between {string} and {string}")]
fn match_of_test_is_between(world: &mut Accounts, place: String, first: String, second: String) {
    assert_eq!(between(&match_of_test(world, &place)), [first, second]);
}

/// Checks the first match of the first test of the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `match_of_test` does, where no folder
/// for the export was made, no file has been read, or the file has no first test or the test no
/// first match.
#[then(expr = "the first match of the first test has {int} game(s)")]
fn match_of_test_has_games(world: &mut Accounts, count: usize) {
    let games = match_of_test(world, "first")["games"].clone();
    assert_eq!(games.as_array().expect("its games").len(), count);
}

/// Checks the player `name` scored `score` in the first game of the first match of the first test,
/// as the file last read says.
///
/// # Panics
///
/// Where it says another score; or, as `first_game_of_test` does, where no folder for the export
/// was made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game; or where `name` did not play in the game, as `said_of_side` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "in the first game of the first match of the first test {string} scored {int}")]
fn scored_in_test(world: &mut Accounts, name: String, score: u32) {
    let game = first_game_of_test(world);
    assert_eq!(said_of_side(&game, &name, "score"), score.to_string());
}

/// Checks the file last read says the id of the first test is the one the tournament keeps the
/// competition `name` by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says; or, as `test_said` does, where no folder for the export was
/// made, no file has been read, the file has no list of tests or no test in that place.
#[then(expr = "the file says the id of the first test is the one the tournament keeps {string} by")]
async fn says_the_tests_id(world: &mut Accounts, name: String) {
    let kept = world.competition_called(&name).await;
    assert_eq!(
        test_said(world, "first")["competitionId"],
        kept.reference.id().to_string()
    );
}

/// Checks the first game of the first match of the first test of the file last read gives the
/// player `name` of the team `team` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; as `team_player_kept` does, where nothing keeps tournaments, no
/// tournament has a team called `team`, or the team has no player called `name`; or, as
/// `first_game_of_test` does, where no folder for the export was made, no file has been read, or
/// the file has no first test, the test no first match, or the match no first game, or `name` did
/// not play in the game, as `said_of_side` says.
#[then(
    expr = "in the first game of the first match of the first test the id of {string} of the team {string} is the one the tournament keeps them by"
)]
async fn test_game_says_the_players_id(world: &mut Accounts, name: String, team: String) {
    let kept = team_player_kept(world, &team, &name).await;
    let game = first_game_of_test(world);
    assert_eq!(said_of_side(&game, &name, "playerId"), kept);
}

/// Checks the first game of the first match of the first test of the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `first_game_of_test` does, where no folder for the export was
/// made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game, or the game has no list of players, as `between` says.
#[then(
    expr = "the first game of the first match of the first test is between {string} and {string}"
)]
fn test_game_is_between(world: &mut Accounts, first: String, second: String) {
    assert_eq!(between(&first_game_of_test(world)), [first, second]);
}

/// Checks the first game of the first match of the first test of the file last read has the id the
/// competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as
/// `first_game_of_test` does, where no folder for the export was made, no file has been read, or
/// the file has no first test, the test no first match, or the match no first game.
#[then(
    expr = "the first game of the first match of the first test has the id the competition keeps its last game by"
)]
fn test_game_has_the_id(world: &mut Accounts) {
    assert_eq!(first_game_of_test(world)["gameId"], last_game(world));
}

/// Checks the first game of the first match of the first test of the file last read is not
/// withdrawn.
///
/// # Panics
///
/// Where it is, or does not say; or, as `first_game_of_test` does, where no folder for the export
/// was made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game.
#[then(expr = "the first game of the first match of the first test is not withdrawn")]
fn test_game_not_withdrawn(world: &mut Accounts) {
    assert_eq!(first_game_of_test(world)["withdrawn"], false);
}

/// Checks the `place` test of the file last read is in the group `group`.
///
/// # Panics
///
/// Where it is in another, or in none; or, as `test_said` does, where no folder for the export was
/// made, no file has been read, `place` is not a place a scenario says, or the file has no list of
/// tests or no test in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is in the group {string}")]
fn test_in_the_group(world: &mut Accounts, place: String, group: String) {
    assert_eq!(test_said(world, &place)["group"], group);
}

/// Checks the `place` test of the file last read is in no group.
///
/// # Panics
///
/// Where it is in one; or, as `test_said` does, where no folder for the export was made, no file
/// has been read, `place` is not a place a scenario says, or the file has no list of tests or no
/// test in that place.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is in no group")]
fn test_in_no_group(world: &mut Accounts, place: String) {
    assert!(test_said(world, &place)["group"].is_null());
}

/// Checks the file last read has `count` tests.
///
/// # Panics
///
/// Where it has another number; or, as `said_of` does, where no folder for the export was made, no
/// file has been read, or it says nothing of the tests; or where the tests are not a list.
#[then(expr = "the file has {int} tests")]
fn has_tests(world: &mut Accounts, count: usize) {
    let tests = said_of(world, "tests");
    assert_eq!(
        tests.as_array().expect("The tests are not a list.").len(),
        count
    );
}

/// Not in any of the words the summary of the teams says it in, wherever in the file.
///
/// # Panics
///
/// Where the file says one of them; or where no folder for the export was made, no file has been
/// read.
#[then(expr = "the file does not say how the teams stand")]
fn does_not_say_how_the_teams_stand(world: &mut Accounts) {
    let read = export(world).read.as_ref().expect("No file has been read.");
    let text = read.to_string();
    for word in ["standing", "ranked", "testsWon", "matchesWon"] {
        assert!(!text.contains(word), "The file says {word}.");
    }
}

/// Checks the file read says no flag. Looked for under every key of the file, as a flag could be
/// said of a team, of a team's player or of a player in a game.
///
/// # Panics
///
/// Where it says one under any key, where no folder for the export was made, or where no file has
/// been read.
#[then(expr = "the file says no flag")]
fn says_no_flag(world: &mut Accounts) {
    fn has_flag(said: &serde_json::Value) -> bool {
        match said {
            serde_json::Value::Object(keys) => keys
                .iter()
                .any(|(key, value)| key == "flag" || has_flag(value)),
            serde_json::Value::Array(items) => items.iter().any(has_flag),
            _ => false,
        }
    }
    let read = export(world).read.as_ref().expect("No file has been read.");
    assert!(!has_flag(read), "The file says a flag: {read}");
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = Accounts::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world.and_then(|world| {
                    world
                        .behind
                        .0
                        .as_ref()?
                        .downcast_ref::<std::sync::Arc<postgres_accounts::PostgresAccounts>>()
                        .map(|postgres| postgres.database())
                }) {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/export_tournaments_cli.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
