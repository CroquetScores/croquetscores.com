//! `npm run db:migrate` for the Rust site: applies the migrations the database has not had, as
//! `src/infrastructure/database/migrate-cli.ts` does, and says the same of what it did. Apart from
//! `migrate.rs`, as the TypeScript runner is kept apart from its command, so that what runs them is
//! named by the steps and the scenarios, and only this starts one.
//!
//! It reads every setting the site does, and refuses to start where the site would, as the
//! TypeScript command does: it is run with the site's own settings, and settings that would not
//! start the site are better found out here, before anything is changed. Read from the environment
//! alone, and not from a `.env` beside it as the TypeScript command also reads: whoever runs this
//! tells it its settings, as the specs of the website alone and a deployment do.

#![warn(clippy::pedantic)]

use std::collections::HashMap;
use std::process::ExitCode;

use croquetscores_infrastructure::config::load_config;
use croquetscores_infrastructure::migrate::{migrate, migrations_directory};
use croquetscores_infrastructure::pool::{PoolSettings, create_pool};

fn main() -> ExitCode {
    // A setting that is not text is left out, and so is missing to the loader, which says so.
    let settings: HashMap<String, String> = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect();
    let config = match load_config(&settings) {
        Ok(config) => config,
        Err(refusal) => {
            eprintln!("{refusal}");
            return ExitCode::FAILURE;
        }
    };
    // One thread: the migrations are applied one after another, on one connection.
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(failure) => {
            eprintln!("The migrations could not be run: {failure}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(async {
        let pool = match create_pool(&config.database_url, PoolSettings::default()) {
            Ok(pool) => pool,
            Err(failure) => {
                eprintln!("The database's address could not be read: {failure}");
                return ExitCode::FAILURE;
            }
        };
        let applied = migrate(&pool, &migrations_directory()).await;
        pool.close().await;
        match applied {
            Ok(applied) if applied.is_empty() => {
                println!("Database is up to date.");
                ExitCode::SUCCESS
            }
            Ok(applied) => {
                println!("Applied: {}", applied.join(", "));
                ExitCode::SUCCESS
            }
            // What failed, and the database's or the computer's own words for why, which the
            // failure keeps as its source.
            Err(failure) => {
                match std::error::Error::source(&failure) {
                    Some(cause) => eprintln!("{failure} {cause}"),
                    None => eprintln!("{failure}"),
                }
                ExitCode::FAILURE
            }
        }
    })
}
