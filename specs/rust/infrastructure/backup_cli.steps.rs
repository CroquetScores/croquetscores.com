//! The steps of `backup_cli.feature`: the backup script, run as its own function over a folder of
//! the scenario's own. `pg_dump` is the scenario's, so that what was asked of it is read and it can
//! be made to write a file or to fail; the mail sender is the scenario's for the same reason, and
//! the clock is the moment the scenario gives. Not a harness of cargo's: cucumber reads the feature
//! and calls them, and there are no tests besides (AI.md section 1).
#![warn(clippy::pedantic)]
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use async_trait::async_trait;
use croquetscores_application::failure::Failure;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_infrastructure::backup_cli::{
    BackupSettings, BackupWorld, DumpAsked, EmailToSend, run_backup,
};
use croquetscores_infrastructure::maintenance::Exit;
use cucumber::{World, given, then, when};

/// On the tunnel's port, which is the only place the script will dump from.
const WEBSITES_ADDRESS: &str = "postgres://backup:secret-word@127.0.0.1:55432/croquetscores";

/// The folders the scenarios of this run have made, counted so that no two have one name.
static FOLDERS: AtomicU32 = AtomicU32::new(0);

/// What `pg_dump` does when it is asked, as the scenario said it would.
struct Dump {
    writes: String,
    fails: bool,
    fails_part_way: bool,
    failure_words: String,
    takes_seconds: i64,
    /// A file another run makes in the folder while this one's `pg_dump` runs: its name, and what
    /// it holds.
    meanwhile: Option<(String, String)>,
}

/// The world the script is given: the scenario's `pg_dump`, mail sender, clock and screen.
struct Script {
    moment: Mutex<Option<ReadOnlyDate>>,
    dump: Mutex<Dump>,
    dumps: Mutex<Vec<DumpAsked>>,
    /// What the mail sender says where it is down.
    email_fails: Mutex<Option<String>>,
    emails: Mutex<Vec<EmailToSend>>,
    said: Mutex<Vec<String>>,
}

#[async_trait]
impl BackupWorld for Script {
    /// Has `pg_dump` do as the scenario said it would: write the file, or fail, and take the time
    /// it takes.
    ///
    /// # Panics
    ///
    /// Where a lock on the dumps asked for, on what `pg_dump` does or on the moment has been
    /// poisoned by a panic while it was held; where the file is written to a path with no folder
    /// above it; where no moment was given; or where the dump takes the moment further from 1970
    /// than a moment can be.
    async fn dump(&self, asked: &DumpAsked) -> Result<(), Failure> {
        self.dumps.lock().expect("the dumps").push(asked.clone());
        let dump = self.dump.lock().expect("what pg_dump does");
        if dump.fails {
            if dump.fails_part_way {
                std::fs::write(&asked.file, "half of a du")?;
            }
            // Where the website's address is wanted in a failure's own words, as pg_dump says
            // where it could not reach.
            return Err(dump
                .failure_words
                .replace("the website's address", WEBSITES_ADDRESS)
                .into());
        }
        std::fs::write(&asked.file, &dump.writes)?;
        if let Some((name, content)) = &dump.meanwhile {
            let folder = Path::new(&asked.file)
                .parent()
                .expect("the folder the dump is written to");
            std::fs::write(folder.join(name), content)?;
        }
        let mut moment = self.moment.lock().expect("the moment");
        let now = moment.expect("No moment was given.");
        *moment = Some(
            ReadOnlyDate::from_millis(now.to_millis() + dump.takes_seconds * 1000)
                .expect("a moment"),
        );
        Ok(())
    }

    /// Sends the email, or fails as the scenario said the mail sender would.
    ///
    /// # Panics
    ///
    /// Where a lock on whether email fails, or on the emails sent, has been poisoned by a panic
    /// while it was held.
    async fn send(&self, email: &EmailToSend) -> Result<(), Failure> {
        let fails = self.email_fails.lock().expect("whether email fails");
        if let Some(why) = fails.as_ref() {
            return Err(why.clone().into());
        }
        self.emails.lock().expect("the emails").push(email.clone());
        Ok(())
    }

    /// The moment the scenario gave.
    ///
    /// # Panics
    ///
    /// Where a lock on the moment has been poisoned by a panic while it was held, or where no
    /// moment was given.
    fn now(&self) -> ReadOnlyDate {
        self.moment
            .lock()
            .expect("the moment")
            .expect("No moment was given.")
    }

    /// Writes `line` where the scenario can read it back.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn say(&self, line: &str) {
        self.said
            .lock()
            .expect("what was said")
            .push(line.to_owned());
    }
}

#[derive(World)]
struct Backup {
    /// The folder made for the scenario, where it made one.
    folder: Option<PathBuf>,
    folder_is_named: bool,
    website_named: bool,
    website_address: String,
    program: Option<String>,
    administrator: String,
    script: Script,
    exit: Option<Exit>,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            folder: None,
            folder_is_named: true,
            website_named: true,
            website_address: WEBSITES_ADDRESS.to_owned(),
            program: None,
            administrator: String::new(),
            script: Script {
                moment: Mutex::new(None),
                dump: Mutex::new(Dump {
                    writes: "a dump".to_owned(),
                    fails: false,
                    fails_part_way: false,
                    failure_words: "pg_dump ended with 1".to_owned(),
                    takes_seconds: 0,
                    meanwhile: None,
                }),
                dumps: Mutex::new(Vec::new()),
                email_fails: Mutex::new(None),
                emails: Mutex::new(Vec::new()),
                said: Mutex::new(Vec::new()),
            },
            exit: None,
        }
    }
}

impl std::fmt::Debug for Backup {
    // Not the address, which holds a password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Backup")
    }
}

// The folder made for the scenario is its own and goes with it, whether it passed or not.
impl Drop for Backup {
    fn drop(&mut self) {
        if let Some(folder) = &self.folder {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

impl Backup {
    /// The folder made for the scenario.
    ///
    /// # Panics
    ///
    /// Where no folder was made for the backups.
    fn folder(&self) -> &Path {
        self.folder
            .as_ref()
            .expect("No folder was made for the backups.")
    }

    /// The names of the files in the folder made for the scenario.
    ///
    /// # Panics
    ///
    /// Where no folder was made for the backups, or it or one of its files cannot be read.
    fn files(&self) -> Vec<String> {
        std::fs::read_dir(self.folder())
            .expect("the folder")
            .map(|each| {
                each.expect("a file of the folder")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    /// What `pg_dump` does when it is asked, to be told otherwise.
    ///
    /// # Panics
    ///
    /// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
    fn dump(&self) -> std::sync::MutexGuard<'_, Dump> {
        self.script.dump.lock().expect("what pg_dump does")
    }

    /// The one dump that was asked for.
    ///
    /// # Panics
    ///
    /// Where a lock on the dumps asked for has been poisoned by a panic while it was held, or
    /// where `pg_dump` was not asked exactly once.
    fn dumped(&self) -> DumpAsked {
        let dumps = self.script.dumps.lock().expect("the dumps");
        assert_eq!(dumps.len(), 1, "pg_dump was not asked once.");
        dumps[0].clone()
    }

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

    /// Has the mail sender fail, saying `why`.
    ///
    /// # Panics
    ///
    /// Where a lock on whether email fails has been poisoned by a panic while it was held.
    fn email_fails_saying(&self, why: String) {
        *self.script.email_fails.lock().expect("whether email fails") = Some(why);
    }

    /// Everything the script said, a line each.
    ///
    /// # Panics
    ///
    /// Where a lock on what was said has been poisoned by a panic while it was held.
    fn said(&self) -> String {
        self.script.said.lock().expect("what was said").join("\n")
    }

    /// How the backup ended.
    ///
    /// # Panics
    ///
    /// Where the backup was never run.
    fn exit(&self) -> Exit {
        self.exit.expect("The backup was never run.")
    }

    /// Runs the backup with `args`, the settings the scenario gave and the scenario's world.
    ///
    /// # Panics
    ///
    /// As `folder` does, where the folder is named: no folder was made for the backups. And where
    /// what the scenario's world is asked panics: a lock of its own has been poisoned, or no moment
    /// was given.
    async fn run(&mut self, args: &[String]) {
        let settings = BackupSettings {
            administrator: self.administrator.clone(),
            website_database: self.website_named.then(|| self.website_address.clone()),
            folder: self
                .folder_is_named
                .then(|| self.folder().to_string_lossy().into_owned()),
            program: self.program.clone(),
        };
        self.exit = Some(run_backup(args, &settings, &self.script).await);
    }
}

// The folder, the database and the people

/// Makes a folder of the scenario's own in the system's temporary folder, for the backups.
///
/// # Panics
///
/// Where the folder cannot be made.
#[given(expr = "a folder for the backups")]
fn a_folder_for_the_backups(world: &mut Backup) {
    let folder = std::env::temp_dir().join(format!(
        "zzz_delete_me_rust_backups_{}_{}",
        std::process::id(),
        FOLDERS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&folder).expect("a folder for the backups");
    world.folder = Some(folder);
}

#[given(expr = "the website's database is named")]
fn the_websites_database_is_named(world: &mut Backup) {
    world.website_named = true;
}

#[given(expr = "the website's database is not named")]
fn the_websites_database_is_not_named(world: &mut Backup) {
    world.website_named = false;
}

#[given(expr = "the website's database is at {string}")]
fn the_websites_database_is_at(world: &mut Backup, address: String) {
    world.website_address = address;
}

#[given(expr = "the administrator is {string}")]
fn the_administrator_is(world: &mut Backup, address: String) {
    world.administrator = address;
}

/// Sets the scenario's clock to the moment `written`.
///
/// # Panics
///
/// Where `written` is not a moment, or where a lock on the moment has been poisoned by a panic
/// while it was held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the moment {string}")]
fn the_moment(world: &mut Backup, written: String) {
    let moment = ReadOnlyDate::from_iso_string(&written.replace('Z', ".000Z")).expect("a moment");
    *world.script.moment.lock().expect("the moment") = Some(moment);
}

#[given(expr = "no folder is named")]
fn no_folder_is_named(world: &mut Backup) {
    world.folder_is_named = false;
}

/// Takes the folder made for the backups away.
///
/// # Panics
///
/// Where no folder was made for the backups, or it cannot be removed.
#[given(expr = "the folder is not there")]
fn the_folder_is_not_there(world: &mut Backup) {
    std::fs::remove_dir_all(world.folder()).expect("the folder removed");
}

// What is between the quotation marks is taken as it is written, backslashes included.
#[given(regex = r#"^the settings name the program "(.*)"$"#)]
fn the_settings_name_the_program(world: &mut Backup, program: String) {
    world.program = Some(program);
}

/// Has the mail sender fail, saying it is down.
///
/// # Panics
///
/// Where a lock on whether email fails has been poisoned by a panic while it was held.
#[given(expr = "email cannot be sent")]
fn email_cannot_be_sent(world: &mut Backup) {
    world.email_fails_saying("The mail sender is down.".to_owned());
}

/// Has the mail sender fail, saying the website's address.
///
/// # Panics
///
/// Where a lock on whether email fails has been poisoned by a panic while it was held.
#[given(expr = "email cannot be sent, for a reason that names the website's address")]
fn email_cannot_be_sent_naming_the_address(world: &mut Backup) {
    world.email_fails_saying(format!(
        "The mail sender could not reach {WEBSITES_ADDRESS}."
    ));
}

// What pg_dump does

/// Has `pg_dump` write `content`.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "pg_dump makes {string}")]
fn pg_dump_makes(world: &mut Backup, content: String) {
    world.dump().writes = content;
}

/// Has `pg_dump` fail.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "pg_dump fails")]
fn pg_dump_fails(world: &mut Backup) {
    world.dump().fails = true;
}

/// Has `pg_dump` fail after writing part of a dump.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "pg_dump fails part way")]
fn pg_dump_fails_part_way(world: &mut Backup) {
    let mut dump = world.dump();
    dump.fails = true;
    dump.fails_part_way = true;
}

/// Has `pg_dump` fail, saying `words`.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "pg_dump fails saying {string}")]
fn pg_dump_fails_saying(world: &mut Backup, words: String) {
    let mut dump = world.dump();
    dump.fails = true;
    dump.failure_words = words;
}

/// Has the dump take `seconds` of the scenario's clock.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "the dump takes {int} seconds")]
fn the_dump_takes(world: &mut Backup, seconds: i64) {
    world.dump().takes_seconds = seconds;
}

/// Writes the file `name`, holding `content`, into the folder made for the backups.
///
/// # Panics
///
/// Where no folder was made for the backups, or the file cannot be written.
#[given(expr = "the folder has the file {string} holding {string}")]
fn the_folder_has_the_file_holding(world: &mut Backup, name: String, content: String) {
    std::fs::write(world.folder().join(name), content).expect("the file written");
}

/// Has another run write the file `name`, holding `content`, into the folder while `pg_dump` runs.
///
/// # Panics
///
/// Where a lock on what `pg_dump` does has been poisoned by a panic while it was held.
#[given(expr = "another run makes the file {string} holding {string} while pg_dump runs")]
fn another_run_makes_the_file(world: &mut Backup, name: String, content: String) {
    world.dump().meanwhile = Some((name, content));
}

// Running it

/// Runs the backup with no arguments.
///
/// # Panics
///
/// As `Backup::run` does: where the folder is named and none was made, where no moment was given,
/// or where a lock of the scenario's script has been poisoned by a panic while it was held.
#[given(expr = "the backup is run")]
#[when(expr = "the backup is run")]
async fn the_backup_is_run(world: &mut Backup) {
    world.run(&[]).await;
}

/// Runs the backup with `argument`.
///
/// # Panics
///
/// As `Backup::run` does: where the folder is named and none was made, where no moment was given,
/// or where a lock of the scenario's script has been poisoned by a panic while it was held.
#[when(expr = "the backup is run with {string}")]
async fn the_backup_is_run_with(world: &mut Backup, argument: String) {
    world.run(&[argument]).await;
}

// What was made

/// Checks the folder made for the backups holds `count` files.
///
/// # Panics
///
/// Where it holds another number of files, or, as `Backup::files` does, where no folder was made or
/// it cannot be read.
#[then(regex = r"^the folder has (\d+) files?$")]
fn the_folder_has_so_many_files(world: &mut Backup, count: usize) {
    let files = world.files();
    assert_eq!(files.len(), count, "It has {files:?}.");
}

/// Checks the folder made for the backups holds the file `name`.
///
/// # Panics
///
/// Where it does not, or where no folder was made for the backups.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the folder has the file {string}")]
fn the_folder_has_the_file(world: &mut Backup, name: String) {
    assert!(
        world.folder().join(&name).is_file(),
        "The folder does not have {name}."
    );
}

/// Checks the folder taken away is still not there.
///
/// # Panics
///
/// Where the folder is there again, or where no folder was made for the backups.
#[then(expr = "the folder is still not there")]
fn the_folder_is_still_not_there(world: &mut Backup) {
    assert!(!world.folder().exists());
}

/// Checks the file `name` in the folder holds `content`.
///
/// # Panics
///
/// Where it holds something else, where no folder was made for the backups, or where the file
/// cannot be read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} holds {string}")]
fn the_file_holds(world: &mut Backup, name: String, content: String) {
    let held = std::fs::read_to_string(world.folder().join(name)).expect("the file read");
    assert_eq!(held, content);
}

/// Checks the dump was of the website's database, at the tunnel's address.
///
/// # Panics
///
/// Where the dump was of another database, or, as `Backup::dumped` does, where `pg_dump` was not
/// asked exactly once.
#[allow(
    clippy::manual_assert_eq,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the dump was of the website's database")]
fn the_dump_was_of_the_websites_database(world: &mut Backup) {
    assert!(world.dumped().database == WEBSITES_ADDRESS);
}

/// Checks the dump was of the table `table`.
///
/// # Panics
///
/// Where the dump was not of that table, or, as `Backup::dumped` does, where `pg_dump` was not
/// asked exactly once.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the dump was of the table {string}")]
fn the_dump_was_of_the_table(world: &mut Backup, table: String) {
    assert!(world.dumped().tables.contains(&table));
}

/// Checks the dump was of `count` tables.
///
/// # Panics
///
/// Where it was of another number of tables, or, as `Backup::dumped` does, where `pg_dump` was not
/// asked exactly once.
#[then(expr = "the dump was of {int} tables")]
fn the_dump_was_of_so_many_tables(world: &mut Backup, count: usize) {
    assert_eq!(world.dumped().tables.len(), count);
}

/// Checks the dump was written to a name that is not the file's: one ending in `.dump.partial`.
///
/// # Panics
///
/// Where it was written to another name, or, as `Backup::dumped` does, where `pg_dump` was not
/// asked exactly once.
#[then(expr = "the dump was written to a name that is not the file's")]
fn the_dump_was_written_to_a_name_of_its_own(world: &mut Backup) {
    let file = world.dumped().file;
    assert!(file.ends_with(".dump.partial"), "It was written to {file}.");
}

/// Checks the dump was made by `program`, which is `pg_dump` where the settings name none.
///
/// # Panics
///
/// Where it was made by another program, or, as `Backup::dumped` does, where `pg_dump` was not
/// asked exactly once.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the dump was made by "(.*)"$"#)]
fn the_dump_was_made_by(world: &mut Backup, program: String) {
    // The script is told the program by its settings, which name none where pg_dump of the
    // computer's own is to be used.
    let named = world.dumped().program;
    assert_eq!(named.as_deref().unwrap_or("pg_dump"), program);
}

/// Checks the backup was run and `pg_dump` was not.
///
/// # Panics
///
/// Where the backup was never run, where `pg_dump` was asked for a dump, or where a lock on the
/// dumps asked for has been poisoned by a panic while it was held.
#[then(expr = "pg_dump was not run")]
fn pg_dump_was_not_run(world: &mut Backup) {
    // Made sure of first, that the backup was run at all.
    let _ = world.exit();
    assert!(world.script.dumps.lock().expect("the dumps").is_empty());
}

// How it went

/// Checks the backup ended in failure.
///
/// # Panics
///
/// Where it ended in success, or was never run.
#[then(expr = "the backup exits with failure")]
fn the_backup_exits_with_failure(world: &mut Backup) {
    assert_eq!(world.exit(), Exit::Failure);
}

/// Checks the backup ended in success.
///
/// # Panics
///
/// Where it ended in failure, or was never run.
#[then(expr = "the backup exits with success")]
fn the_backup_exits_with_success(world: &mut Backup) {
    assert_eq!(world.exit(), Exit::Success);
}

/// Checks the email sent last went to `to`.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it went to someone else.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email was sent to {string}")]
fn an_email_was_sent_to(world: &mut Backup, to: String) {
    assert_eq!(world.last_email().to, to);
}

/// Checks the subject of the email sent last is `subject`.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where its subject is another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email subject is {string}")]
fn the_email_subject_is(world: &mut Backup, subject: String) {
    assert_eq!(world.last_email().subject, subject);
}

/// Checks the body of the email sent last has `text` in it.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where its body does not have `text`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email body has {string}")]
fn the_email_body_has(world: &mut Backup, text: String) {
    let body = world.last_email().body;
    assert!(body.contains(&text), "It is: {body}");
}

/// Asserts that the email sent last says `words`, in its subject or its body.
///
/// # Panics
///
/// Where the email sent last does not say `words`, or, as `last_email` does, where no email was
/// sent.
fn the_email_says(world: &Backup, words: &str) {
    let text = world.email_text();
    assert!(text.contains(words), "It says: {text}");
}

/// Checks the email sent last says why it failed: `why`.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says why: {string}")]
fn the_email_says_why(world: &mut Backup, why: String) {
    the_email_says(world, &format!("Why: {why}"));
}

/// Checks the email sent last says the backup worked.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[then(expr = "the email says the backup worked")]
fn the_email_says_the_backup_worked(world: &mut Backup) {
    the_email_says(world, "The backup worked.");
}

/// Checks the email sent last says the backup failed.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[then(expr = "the email says the backup failed")]
fn the_email_says_the_backup_failed(world: &mut Backup) {
    the_email_says(world, "The backup failed.");
}

/// Checks the email sent last says the file is called `name`.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the email says the file is called {string}")]
fn the_email_says_the_file_is_called(world: &mut Backup, name: String) {
    the_email_says(world, &format!("The file is called {name}."));
}

/// Checks the email sent last says the file is `bytes` bytes.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[then(expr = "the email says the file is {int} bytes")]
fn the_email_says_the_file_is_so_big(world: &mut Backup, bytes: u64) {
    the_email_says(world, &format!("The file is {bytes} bytes."));
}

// How long is taken as it is written, "1.5", "2" or "less than 0.1", so that what is said is
// what the scenario says to the digit.
/// Checks the email sent last says the backup took `took` minutes.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the email says it took (.+) minutes$")]
fn the_email_says_it_took(world: &mut Backup, took: String) {
    the_email_says(world, &format!("It took {took} minutes."));
}

/// Checks the email sent last says the failure was making the dump.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[then(expr = "the email says the failure was making the dump")]
fn the_email_says_the_failure_was_making_the_dump(world: &mut Backup) {
    the_email_says(world, "The failure was making the dump");
}

/// Checks the email sent last says what the failure was: `what`.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the email says the failure was (that .+)$")]
fn the_email_says_the_failure_was(world: &mut Backup, what: String) {
    the_email_says(world, &format!("The failure was {what}."));
}

/// Checks the email sent last says a file of that name was already there.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it does not say so.
#[then(expr = "the email says a file of that name was already there")]
fn the_email_says_a_file_was_already_there(world: &mut Backup) {
    the_email_says(world, "a file of that name was already there");
}

/// Checks the email sent last says no part of the website's address.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it says the website's host or its whole address.
#[then(expr = "the email does not say the website's address")]
fn the_email_does_not_say_the_address(world: &mut Backup) {
    let text = world.email_text();
    for each in ["website.example", "127.0.0.1", WEBSITES_ADDRESS] {
        assert!(!text.contains(each), "It says: {text}");
    }
}

/// Checks the email sent last does not say the website's password.
///
/// # Panics
///
/// Where no email was sent, where a lock on the emails sent has been poisoned by a panic while it
/// was held, or where it says the password.
#[then(expr = "the email does not say the website's password")]
fn the_email_does_not_say_the_password(world: &mut Backup) {
    let text = world.email_text();
    assert!(!text.contains("secret-word"), "It says: {text}");
}

// What it says on the screen

/// Checks the backup said it failed.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the backup says it failed")]
fn the_backup_says_it_failed(world: &mut Backup) {
    assert!(world.said().contains("The backup failed."));
}

/// Checks the backup said the file is called `name`.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the backup says the file is called {string}")]
fn the_backup_says_the_file_is_called(world: &mut Backup, name: String) {
    assert!(
        world
            .said()
            .contains(&format!("The file is called {name}."))
    );
}

/// Checks the backup said the file is `bytes` bytes.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the backup says the file is {int} bytes")]
fn the_backup_says_the_file_is_so_big(world: &mut Backup, bytes: u64) {
    assert!(
        world
            .said()
            .contains(&format!("The file is {bytes} bytes."))
    );
}

/// Checks the backup said the administrator could not be told.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the backup says the administrator could not be told")]
fn the_backup_says_the_administrator_could_not_be_told(world: &mut Backup) {
    assert!(world.said().contains("The administrator could not be told"));
}

/// Checks the backup said nothing of the website's password.
///
/// # Panics
///
/// Where it said the password, or where a lock on what was said has been poisoned by a panic while
/// it was held.
#[then(expr = "the backup does not say the website's password")]
fn the_backup_does_not_say_the_password(world: &mut Backup) {
    let said = world.said();
    assert!(!said.contains("secret-word"), "It says: {said}");
}

/// Checks the backup said how it is run.
///
/// # Panics
///
/// Where it did not, or where a lock on what was said has been poisoned by a panic while it was
/// held.
#[then(expr = "the backup says how it is run")]
fn the_backup_says_how_it_is_run(world: &mut Backup) {
    assert!(world.said().contains("Usage:"));
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Backup::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/infrastructure/backup_cli.feature"
    )));
}
