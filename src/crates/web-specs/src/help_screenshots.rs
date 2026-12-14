//! `croquetscores-help-screenshots`: photographs the screens the help shows, in each language
//! asked for, into that language's own pictures folders under `docs/help`, as
//! `scripts/help-screenshots.mjs` does for the TypeScript site (`help_screenshots.feature`).
//!
//! It works the way a manager does. A database of its own is made and migrated, the Rust site is
//! started over it as a program of its own, and accounts are given to it through the site's test
//! control, so that nothing of the development database is touched and no development server need
//! be running. A browser then signs in and walks the guide in order ([`walk`]). The database is
//! dropped on every way out, a failure or an interruption included, so that a run that went
//! wrong leaves nothing behind beside the development database.
//!
//! It is run from the root of the repository, whose `docs/help` holds the language folders and
//! whose `.env` holds the settings, beneath what the environment says. Options: `--out
//! <directory>` writes beneath that directory instead of `docs/help`, and `--only <name,name>`
//! takes only the pictures so named, stopping once it has them.
pub mod asked;
pub mod pictures;
pub mod walk;
pub mod words;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use playwright_rs::Playwright;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgPool, PgPoolOptions};

use crate::site::{
    TEST_CONTROL_HEADER, Waited, client, environment, migrate, random_hex, server_url,
    settings_for_a_site, spawn_site, url_of,
};
use asked::{Asked, asked};
use walk::{ACCOUNTS, MANAGER, PASSWORD, Walking};
use words::{Words, admin_words, session_for};

/// What the database made for a run begins with: the site accepts its test control only over a
/// database named so, and whoever finds one left behind knows what it was for.
pub const DATABASE_PREFIX: &str = "zzz_delete_me_spec_help_";

/// What the program says as it makes its database, before the database's name, so that whoever
/// reads what it said, a scenario among them, knows which database was its own.
pub const MADE_THE_DATABASE: &str = "Made the database ";

/// Takes the pictures `arguments` ask for, saying what it took and what failed, and answers
/// whether it did what was asked.
pub async fn run(arguments: Vec<String>) -> ExitCode {
    let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let asked = match asked(&arguments, &here.join("docs").join("help")) {
        Ok(asked) => asked,
        Err(refused) => {
            eprintln!("{refused}");
            return ExitCode::FAILURE;
        }
    };
    match taken(&here, &asked).await {
        Ok(not_taken) => {
            if !not_taken.is_empty() {
                println!("Not taken: {}", not_taken.join(", "));
            }
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

// Makes the database, takes the pictures over it, and drops it whatever happened, answering the
// pictures asked for that were not taken.
async fn taken(here: &Path, asked: &Asked) -> Result<Vec<String>, String> {
    let environment = environment(here);
    let server = server_url(&environment)?;
    let maintenance = PgPoolOptions::new()
        .max_connections(1)
        .connect(server.as_str())
        .await
        .map_err(|failure| format!("Postgres at DATABASE_URL would not be reached: {failure}"))?;
    let database = format!("{DATABASE_PREFIX}{}", random_hex(4));
    let created = sqlx::query(AssertSqlSafe(format!(r#"create database "{database}""#)))
        .execute(&maintenance)
        .await;
    if let Err(failure) = created {
        maintenance.close().await;
        return Err(format!(
            "The database {database} could not be made: {failure}"
        ));
    }
    println!("{MADE_THE_DATABASE}{database}, which is dropped when the pictures are taken.");
    let files = std::env::temp_dir().join(&database);
    // Run as a task of its own, so that a panic in it is caught here and the database is still
    // dropped; and raced against an interruption, which would otherwise end the program before
    // anything was dropped.
    let mut taking = tokio::spawn(take(
        here.to_path_buf(),
        asked.clone(),
        environment,
        url_of(&server, &database),
        files.clone(),
    ));
    let outcome = tokio::select! {
        joined = &mut taking => {
            joined.unwrap_or_else(|panicked| Err(format!("The program failed: {panicked}")))
        }
        () = interrupted() => {
            // Stopped and waited for, so that the site and the browser are gone before their
            // database is.
            taking.abort();
            let _ = taking.await;
            Err("Interrupted.".to_owned())
        }
    };
    drop_database(&maintenance, &database).await;
    maintenance.close().await;
    let _ = std::fs::remove_dir_all(&files);
    outcome
}

// Ctrl-C, or, where there are such things, being told to stop, as a timeout or `kill` tells a
// program: either would otherwise end it before its database was dropped.
async fn interrupted() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

// Dropped with force, since the site may still hold connections to it as it is stopped.
async fn drop_database(maintenance: &PgPool, database: &str) {
    if let Err(failure) = sqlx::query(AssertSqlSafe(format!(
        r#"drop database if exists "{database}" with (force)"#
    )))
    .execute(maintenance)
    .await
    {
        eprintln!("The database {database} could not be dropped, and is left behind: {failure}");
    }
}

/// The program `name` of the same build as this one, which is beside it.
fn program(name: &str) -> Result<PathBuf, String> {
    let this = std::env::current_exe()
        .map_err(|failure| format!("Where this program is is not known: {failure}"))?;
    let path = this
        .parent()
        .unwrap_or(Path::new("."))
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if path.exists() {
        Ok(path)
    } else {
        Err(format!(
            "{} is not there. Build the site with `cargo build --locked --bins` in rust/.",
            path.display()
        ))
    }
}

// Nothing the site says is wanted unless it fails to start, which spawn_site tells itself.
fn not_listened_to(_: String) {}

// The pictures taken over the database at `database_url`, with the site's files in `files`.
async fn take(
    here: PathBuf,
    asked: Asked,
    environment: HashMap<String, String>,
    database_url: String,
    files: PathBuf,
) -> Result<Vec<String>, String> {
    migrate(
        &program("croquetscores-migrate")?,
        &here,
        &environment,
        &database_url,
    )
    .await?;
    std::fs::create_dir_all(&files)
        .map_err(|failure| format!("{} could not be made: {failure}", files.display()))?;
    let token = random_hex(16);
    let settings: HashMap<String, String> =
        settings_for_a_site(database_url, token.clone(), &files)
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
    // Killed when it is dropped, at the end of this, whichever way it ends.
    let (_site, base_url) = spawn_site(
        &program("croquetscores-site")?,
        &here,
        &environment,
        &settings,
        not_listened_to,
        Waited::ByTheControl,
    )
    .await?;
    for (email_address, name) in ACCOUNTS {
        give_account(&base_url, &token, email_address, name).await?;
    }
    let session = session_for(&base_url, &token, MANAGER).await?;
    let english = admin_words(&base_url, &session, "en").await?;

    let playwright = Playwright::launch()
        .await
        .map_err(|failure| format!("Playwright's driver would not start: {failure}"))?;
    let walked = match playwright.chromium().launch().await {
        Ok(browser) => {
            let mut not_taken = Vec::new();
            let mut failure = None;
            for language in &asked.languages {
                let own = match admin_words(&base_url, &session, language.tag).await {
                    Ok(own) => own,
                    Err(why) => {
                        failure = Some(why);
                        break;
                    }
                };
                let walked = walk::walk(Walking {
                    browser: &browser,
                    base_url: &base_url,
                    folder: &language.folder,
                    tag: language.tag,
                    words: Words::new(own, english.clone()),
                    out: &asked.out,
                    only: asked.only.as_deref(),
                })
                .await;
                match walked {
                    Ok(missing) => not_taken.extend(
                        missing
                            .into_iter()
                            .map(|name| format!("{}: {name}", language.folder)),
                    ),
                    // What the rest of a walk stands on failing stops the run, as it stops the
                    // TypeScript script's: the next language would stand on the same.
                    Err(why) => {
                        failure = Some(format!("{}: {why}", language.folder));
                        break;
                    }
                }
            }
            let _ = browser.close().await;
            failure.map_or(Ok(not_taken), Err)
        }
        Err(failure) => Err(format!("The browser would not start: {failure}")),
    };
    let _ = playwright.shutdown().await;
    walked
}

// An account with a confirmed email address and the walk's password, as the site makes one.
async fn give_account(
    base_url: &str,
    token: &str,
    email_address: &str,
    name: &str,
) -> Result<(), String> {
    let answer = client()
        .post(format!("{base_url}/__test/accounts"))
        .header(TEST_CONTROL_HEADER, token)
        .header("content-type", "application/json")
        .body(
            serde_json::json!({
                "emailAddress": email_address,
                "name": name,
                "password": PASSWORD,
                "confirmed": true,
            })
            .to_string(),
        )
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|failure| format!("The site would not make an account: {failure}"))?;
    let status = answer.status();
    if status == 201 {
        Ok(())
    } else {
        Err(format!(
            "The site would not make the account {email_address}: {status} {}",
            answer.text().await.unwrap_or_default()
        ))
    }
}
