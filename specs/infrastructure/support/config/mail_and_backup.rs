//! The steps of `config.feature`, in `config.steps.rs`: the mail server, and what the backup is
//! told.

use croquetscores_infrastructure::email::smtp_email_sender::SmtpSettings;
use cucumber::{World, given, then};

use super::Starting;

#[given(expr = "the mail server is {string}")]
fn the_mail_server_is(world: &mut Starting, host: String) {
    world.set("SMTP_HOST", host);
}

#[given(expr = "the mail server's port is {string}")]
fn the_mail_servers_port_is(world: &mut Starting, port: String) {
    world.set("SMTP_PORT", port);
}

#[given(expr = "the site signs in to the mail server as {string}")]
fn the_site_signs_in_as(world: &mut Starting, user_name: String) {
    world.set("SMTP_USER_NAME", user_name);
}

#[given(expr = "the site signs in to the mail server with the password {string}")]
fn the_site_signs_in_with(world: &mut Starting, password: String) {
    world.set("SMTP_PASSWORD", password);
}

/// The mail server the settings name.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they name no mail server.
fn mail_server(world: &Starting) -> &SmtpSettings {
    world
        .config()
        .smtp
        .as_ref()
        .expect("The site has no mail server.")
}

/// Checks the mail server is read as `host`.
///
/// # Panics
///
/// As `mail_server` does, or where it is read as another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the mail server is read as {string}")]
fn the_mail_server_read_is(world: &mut Starting, host: String) {
    assert_eq!(mail_server(world).host, host);
}

/// Checks the mail server's port is read as `port`.
///
/// # Panics
///
/// As `mail_server` does, or where it is read as another.
#[then(expr = "the mail server's port is read as {int}")]
fn the_mail_servers_port_read_is(world: &mut Starting, port: u16) {
    assert_eq!(mail_server(world).port, port);
}

/// Checks the site signs in to the mail server as `user_name`.
///
/// # Panics
///
/// As `mail_server` does, or where it signs in as another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site signs in to the mail server as {string}")]
fn the_site_signs_in_as_read(world: &mut Starting, user_name: String) {
    assert_eq!(mail_server(world).user_name, user_name);
}

// Compared rather than shown, since a password is not written in a failure, for the reason the
// imported passwords' salt is not.
/// Checks the site signs in to the mail server with `password`.
///
/// # Panics
///
/// As `mail_server` does, or where it signs in with another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site signs in to the mail server with the password {string}")]
fn the_site_signs_in_with_read(world: &mut Starting, password: String) {
    assert!(
        mail_server(world).password == password,
        "The site signs in to the mail server with another password than the one told."
    );
}

/// Checks the site has no mail server.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it has one.
#[then(expr = "the site has no mail server")]
fn the_site_has_no_mail_server(world: &mut Starting) {
    assert!(world.config().smtp.is_none(), "The site has a mail server.");
}

#[given(expr = "the website's database for the backup is {string}")]
fn the_website_database_is(world: &mut Starting, address: String) {
    world.set("WEBSITE_DATABASE_URL", address);
}

/// Checks the website's database for the backup is read as `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as another, or not at all.
#[then(expr = "the website's database for the backup is read as {string}")]
fn the_website_database_read_is(world: &mut Starting, address: String) {
    assert_eq!(world.config().website_database_url, Some(address));
}

/// Checks there is no website's database for the backup.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where there is one.
#[then(expr = "there is no website's database for the backup")]
fn there_is_no_website_database(world: &mut Starting) {
    assert_eq!(world.config().website_database_url, None);
}

#[given(expr = "the folder the backups are kept in is {string}")]
fn the_backup_folder_is(world: &mut Starting, folder: String) {
    world.set("DATABASE_BACKUP_FOLDER", folder);
}

/// Checks the folder the backups are kept in is read as `folder`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as another, or not at all.
#[then(expr = "the folder the backups are kept in is read as {string}")]
fn the_backup_folder_read_is(world: &mut Starting, folder: String) {
    assert_eq!(world.config().database_backup_folder, Some(folder));
}

/// Checks there is no folder for the backups.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where there is one.
#[then(expr = "there is no folder for the backups")]
fn there_is_no_backup_folder(world: &mut Starting) {
    assert_eq!(world.config().database_backup_folder, None);
}

#[given(expr = "pg_dump is at {string}")]
fn pg_dump_is_at(world: &mut Starting, path: String) {
    world.set("PG_DUMP_PATH", path);
}

/// Checks `pg_dump` is read as at `path`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as elsewhere, or as the computer's own.
#[then(expr = "pg_dump is read as at {string}")]
fn pg_dump_read_is_at(world: &mut Starting, path: String) {
    assert_eq!(world.config().pg_dump_path, Some(path));
}

/// Checks `pg_dump` is the computer's own.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as elsewhere.
#[then(expr = "pg_dump is the computer's own")]
fn pg_dump_is_the_computers_own(world: &mut Starting) {
    assert_eq!(world.config().pg_dump_path, None);
}

/// What the runner carries out of these steps: `config.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with("specs/infrastructure/config.feature", |features, filter| {
        crate::on_tokio(async move {
            // Run to the end and say what happened, and fail when a step has no definition, since a
            // scenario that quietly did nothing would read as one that passed. A scenario's folder
            // is taken away once it is over, whether it passed or not.
            let writer = Starting::cucumber()
                .with_default_cli()
                .fail_on_skipped()
                .after(|_, _, _, _, world| {
                    Box::pin(async move {
                        if let Some(folder) = world.and_then(|world| world.folder.take()) {
                            let _ = std::fs::remove_dir_all(folder);
                        }
                    })
                })
                .filter_run(features, filter)
                .await;
            !cucumber::writer::Stats::execution_has_failed(&writer)
        })
    })
}
