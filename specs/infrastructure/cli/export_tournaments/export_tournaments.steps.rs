//! The steps of the features in `cli/export_tournaments/`: the export script, run as its own
//! function over a folder of the scenario's own, which is a Git repository with a remote that is a
//! repository on the same machine. Git is the computer's own, run for real, since what the script
//! asks of it is what the scenarios are about; the screen is the scenario's, so that what was said
//! is read. The tournaments are the application's over Postgres, stood up by
//! `infrastructure/support/postgres/postgres_accounts.rs` behind the application's steps in
//! `application/support`/, as the features of the public pages have them, since the script reads
//! what those pages read. Not a harness of cargo's: cucumber reads the feature and calls them, and
//! there are no tests besides (AI.md section 1).
use crate::accounts;
use crate::postgres_accounts;

// The steps of each part of what the feature checks, kept apart so that each can be read alone.
// They are this file's own, and stand on what it has, so they are its modules and not the
// runner's.
#[path = "support/export_tournaments/competitions.rs"]
mod competitions;
#[path = "support/export_tournaments/email.rs"]
mod email;
#[path = "support/export_tournaments/file.rs"]
mod file;
#[path = "support/export_tournaments/folder.rs"]
mod folder;
#[path = "support/export_tournaments/players.rs"]
mod players;
#[path = "support/export_tournaments/said.rs"]
mod said;
#[path = "support/export_tournaments/setting_up.rs"]
mod setting_up;
#[path = "support/export_tournaments/teams_and_tests.rs"]
mod teams_and_tests;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;

use accounts::Accounts;
use async_trait::async_trait;
use croquetscores_application::mediator::Mediator;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::itself::update_tournament::UpdateTournament;
use croquetscores_infrastructure::cli::Exit;
use croquetscores_infrastructure::cli::backup::EmailToSend;
use croquetscores_infrastructure::cli::export_tournaments::{
    ExportSettings, ExportWorld, GitEnded, run_export_tournaments,
};
use cucumber::{World, given, when};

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
#[expect(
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

/// What the runner carries out of these steps: the features in `cli/export_tournaments/`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/cli/export_tournaments",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed. Four at
                // a time, each in its own database, as making and dropping them is mostly waiting
                // on the disk. A database is dropped once its scenario is over, whether it passed
                // or not.
                let writer = Accounts::cucumber()
                    .with_default_cli()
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
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
