//! The steps of `help_screenshots.feature`: the program `croquetscores-help-screenshots` run as a
//! person runs it, from a folder of its own that stands in for the root of the repository, so that
//! the pictures it writes into "the help" are written into a copy of `src/help` and never into the
//! repository's. The copy holds every language folder, with the pictures of the guide for
//! tournament managers each already has, so that one left as it was can be told from one written.
//!
//! The words a label is looked for by are read from the run's site, as the program reads them from
//! its own.
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::SystemTime;

use croquetscores_web_specs::help_screenshots::asked::asked;
use croquetscores_web_specs::help_screenshots::words::{Words, admin_words};
use croquetscores_web_specs::help_screenshots::{DATABASE_PREFIX, MADE_THE_DATABASE};
use croquetscores_web_specs::site::{environment, server_url};
use cucumber::{given, then, when};
use sqlx::Connection as _;

use crate::support::running::control::{AccountToMake, make_account, session_for};
use crate::support::running::site::{random_hex, root};
use crate::support::world::WebWorld;

/// What a scenario of the program has made and been told.
#[derive(Debug, Default)]
struct Taking {
    /// The folder the program is run from, standing in for the root of the repository.
    folder: Option<PathBuf>,
    /// The directory the pictures are written beneath, where the scenario gives one.
    beneath: Option<PathBuf>,
    /// A folder of browsers holding none, where the browser cannot be started.
    no_browsers: Option<PathBuf>,
    /// The moment the program was started.
    began: Option<SystemTime>,
    /// The databases made for help pictures before it was started.
    databases_before: Vec<String>,
    /// What it did.
    ran: Option<Output>,
    /// The words of a language said to have none for a key, by language and key.
    without: Vec<(String, String)>,
    /// The label looked for.
    label: Option<String>,
}

fn taking(world: &mut WebWorld) -> &mut Taking {
    world.kept_mut::<Taking>()
}

/// Takes away the folders the scenario made.
pub fn after(world: &mut WebWorld) {
    let made = taking(world);
    for folder in [
        made.folder.take(),
        made.beneath.take(),
        made.no_browsers.take(),
    ]
    .into_iter()
    .flatten()
    {
        // A folder already gone is as good as one taken away.
        let _ = std::fs::remove_dir_all(folder);
    }
}

fn a_folder(purpose: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("help-screenshots-{purpose}-{}", random_hex(6)));
    std::fs::create_dir_all(&folder)
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", folder.display()));
    folder
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to)
        .unwrap_or_else(|failure| panic!("{} could not be made: {failure}", to.display()));
    for entry in std::fs::read_dir(from).expect("a folder of the help") {
        let entry = entry.expect("a file of the help");
        let path = entry.path();
        if path.is_dir() {
            copy_folder(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name()))
                .unwrap_or_else(|failure| panic!("{} was not copied: {failure}", path.display()));
        }
    }
}

// A folder standing in for the root of the repository: every language folder of src/help, each
// with the pictures of the guide for tournament managers it has.
fn a_repository() -> PathBuf {
    let folder = a_folder("root");
    let help = root().join("src").join("help");
    for entry in std::fs::read_dir(&help).expect("src/help") {
        let entry = entry.expect("a folder of src/help");
        if !entry.path().is_dir() {
            continue;
        }
        let language = folder.join("src").join("help").join(entry.file_name());
        std::fs::create_dir_all(&language).expect("a language folder");
        let guide = entry.path().join("tournament-managers");
        for kind in ["standard-tournament", "teams-tournament"] {
            let images = guide.join(kind).join("images");
            if images.is_dir() {
                copy_folder(
                    &images,
                    &language
                        .join("tournament-managers")
                        .join(kind)
                        .join("images"),
                );
            }
        }
    }
    folder
}

async fn connected() -> sqlx::PgConnection {
    let server = server_url(&environment(&root())).unwrap_or_else(|failure| panic!("{failure}"));
    sqlx::PgConnection::connect(server.as_str())
        .await
        .expect("a connection to the Postgres DATABASE_URL names")
}

// The databases made for help pictures that are there now.
async fn help_databases() -> Vec<String> {
    let mut connection = connected().await;
    let names = sqlx::query_scalar::<_, String>(
        "select datname from pg_database where starts_with(datname, $1) order by datname",
    )
    .bind(DATABASE_PREFIX)
    .fetch_all(&mut connection)
    .await
    .expect("the databases listed");
    let _ = connection.close().await;
    names
}

async fn run(world: &mut WebWorld, arguments: Vec<String>) {
    let folder = a_repository();
    let databases_before = help_databases().await;
    let made = taking(world);
    let mut command =
        tokio::process::Command::new(env!("CARGO_BIN_EXE_croquetscores-help-screenshots"));
    command
        .args(&arguments)
        .current_dir(&folder)
        .envs(environment(&root()))
        .kill_on_drop(true);
    if let Some(no_browsers) = &made.no_browsers {
        command.env("PLAYWRIGHT_BROWSERS_PATH", no_browsers);
    }
    made.folder = Some(folder);
    made.databases_before = databases_before;
    made.began = Some(SystemTime::now());
    let ran = command
        .output()
        .await
        .unwrap_or_else(|failure| panic!("The program could not be run: {failure}"));
    made.ran = Some(ran);
}

fn ran(world: &mut WebWorld) -> &Output {
    taking(world)
        .ran
        .as_ref()
        .expect("the program, run by an earlier step")
}

// What the program said, for a failure to be read beside.
fn what_it_said(output: &Output) -> String {
    format!(
        "It said:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn only(names: &str) -> Vec<String> {
    vec!["--only".to_owned(), names.to_owned()]
}

#[given("a directory to write the pictures beneath")]
async fn a_directory_beneath(world: &mut WebWorld) {
    taking(world).beneath = Some(a_folder("out"));
}

#[given("the browser cannot be started")]
async fn the_browser_cannot_be_started(world: &mut WebWorld) {
    // Told to look for its browsers where there are none, which the program learns only once its
    // database and its site are made.
    taking(world).no_browsers = Some(a_folder("no-browsers"));
}

#[when("the pictures are taken with nothing named")]
async fn taken_with_nothing_named(world: &mut WebWorld) {
    run(world, Vec::new()).await;
}

#[when(expr = "the pictures are taken in {string}")]
async fn taken_in(world: &mut WebWorld, folder: String) {
    run(world, vec![folder]).await;
}

#[when(expr = "the pictures are taken in {string} with the option {string}")]
async fn taken_with_the_option(world: &mut WebWorld, folder: String, option: String) {
    run(world, vec![folder, option]).await;
}

#[when(expr = "the pictures are taken in {string} with the option {string} and nothing after it")]
async fn taken_with_the_option_last(world: &mut WebWorld, folder: String, option: String) {
    run(world, vec![folder, option]).await;
}

#[when(expr = "the pictures are taken in {string}, only {string}")]
async fn taken_only(world: &mut WebWorld, folder: String, names: String) {
    let mut arguments = vec![folder];
    arguments.extend(only(&names));
    run(world, arguments).await;
}

#[when(expr = "the pictures are taken in {string}, only {string}, beneath that directory")]
async fn taken_only_beneath(world: &mut WebWorld, folder: String, names: String) {
    let beneath = taking(world)
        .beneath
        .clone()
        .expect("a directory, given by an earlier step");
    let mut arguments = vec![folder];
    arguments.extend(only(&names));
    arguments.extend(["--out".to_owned(), beneath.display().to_string()]);
    run(world, arguments).await;
}

#[then("the program fails")]
async fn the_program_fails(world: &mut WebWorld) {
    let output = ran(world);
    assert!(
        !output.status.success(),
        "The program did not fail. {}",
        what_it_said(output)
    );
}

// By a pattern, so that a quotation mark inside what it says can be written as \" and read as
// one.
#[then(regex = r#"^the program fails saying "((?:[^"\\]|\\.)*)"$"#)]
async fn the_program_fails_saying(world: &mut WebWorld, refusal: String) {
    let refusal = refusal.replace("\\\"", "\"");
    let output = ran(world);
    assert!(
        !output.status.success(),
        "The program did not fail. {}",
        what_it_said(output)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        refusal,
        "{}",
        what_it_said(output)
    );
}

#[then("no database was made for it")]
async fn no_database_was_made(world: &mut WebWorld) {
    let said = String::from_utf8_lossy(&ran(world).stdout).into_owned();
    assert!(
        !said.contains(MADE_THE_DATABASE),
        "The program made a database. It said:\n{said}"
    );
    // Only a database that was not there before counts, so that another run dropping its own at
    // the same moment says nothing of this one.
    let before = taking(world).databases_before.clone();
    let made: Vec<String> = help_databases()
        .await
        .into_iter()
        .filter(|name| !before.contains(name))
        .collect();
    assert!(made.is_empty(), "Databases were made: {made:?}");
}

#[then("no database it made is left")]
async fn no_database_it_made_is_left(world: &mut WebWorld) {
    let output = ran(world);
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    // Named by what the program said as it made it, so that the scenario holds the program to
    // the database it made and not to whatever another run is doing at the same moment.
    let database = said
        .split_once(MADE_THE_DATABASE)
        .and_then(|(_, after)| after.split([',', ' ', '\n']).next())
        .map_or_else(
            || panic!("The program made no database. {}", what_it_said(output)),
            str::to_owned,
        );
    assert!(
        !help_databases().await.contains(&database),
        "The database {database} is left behind."
    );
}

// A picture beneath `folder`, written by the program's run: there, a picture, and changed since
// the run began.
fn written(world: &mut WebWorld, folder: &Path, picture: &str) -> Result<(), String> {
    let path = folder.join(picture);
    let made = taking(world);
    let began = made.began.expect("the program, run by an earlier step");
    let Ok(bytes) = std::fs::read(&path) else {
        return Err(format!("{} is not there.", path.display()));
    };
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(format!("{} is not a picture.", path.display()));
    }
    let changed = std::fs::metadata(&path)
        .and_then(|metadata| metadata.modified())
        .expect("when the picture was changed");
    if changed < began {
        return Err(format!("{} is as it was.", path.display()));
    }
    Ok(())
}

fn help_of(world: &mut WebWorld, folder: &str) -> PathBuf {
    taking(world)
        .folder
        .as_ref()
        .expect("the program, run by an earlier step")
        .join("src")
        .join("help")
        .join(folder)
}

#[then(expr = "the {string} help has the picture {string}")]
async fn the_help_has_the_picture(world: &mut WebWorld, folder: String, picture: String) {
    let help = help_of(world, &folder);
    if let Err(not) = written(world, &help, &picture) {
        panic!("{not} {}", what_it_said(ran(world)));
    }
}

#[then(expr = "that directory has the picture {string}")]
async fn that_directory_has_the_picture(world: &mut WebWorld, picture: String) {
    let beneath = taking(world)
        .beneath
        .clone()
        .expect("a directory, given by an earlier step");
    if let Err(not) = written(world, &beneath, &picture) {
        panic!("{not} {}", what_it_said(ran(world)));
    }
}

#[then(expr = "the {string} help has no new picture {string}")]
async fn the_help_has_no_new_picture(world: &mut WebWorld, folder: String, picture: String) {
    // A run that failed took nothing, so that nothing new says nothing of what it was asked.
    let output = ran(world);
    assert!(
        output.status.success(),
        "The program failed. {}",
        what_it_said(output)
    );
    let help = help_of(world, &folder);
    let path = help.join(&picture);
    assert!(
        written(world, &help, &picture).is_err(),
        "{} was written.",
        path.display()
    );
}

#[given(expr = "the {string} words have none for {string}")]
async fn the_words_have_none_for(world: &mut WebWorld, folder: String, key: String) {
    taking(world).without.push((folder, key));
}

#[when(expr = "the label for {string} is looked for in {string}")]
async fn the_label_is_looked_for(world: &mut WebWorld, key: String, folder: String) {
    let language = asked(
        std::slice::from_ref(&folder),
        &root().join("src").join("help"),
    )
    .unwrap_or_else(|refused| panic!("{refused}"))
    .languages
    .remove(0);
    let reader = "words@example.com";
    make_account(&AccountToMake {
        email_address: reader.to_owned(),
        ..AccountToMake::default()
    })
    .await;
    let session = session_for(reader).await;
    let mut own = admin_words(&world.base_url, &session, language.tag)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    let english = admin_words(&world.base_url, &session, "en")
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    for (without, key) in &taking(world).without {
        if *without == folder {
            own.remove(key);
        }
    }
    taking(world).label = Some(Words::new(own, english).say(&key));
}

#[then(expr = "the label looked for is {string}")]
async fn the_label_looked_for_is(world: &mut WebWorld, label: String) {
    assert_eq!(
        taking(world).label.as_deref(),
        Some(label.as_str()),
        "The label looked for is not {label}."
    );
}
