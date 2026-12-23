//! The steps of `config.feature`, in `config.steps.rs`: Google, the version, and the folders.

use cucumber::{given, then};

use super::{Starting, written};

#[given(expr = "Google is said to answer at {string}")]
fn google_is_said_to_answer_at(world: &mut Starting, address: String) {
    world.set("TEST_GOOGLE_ADDRESS", address);
}

/// Checks Google's keys are read from `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are read from another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "Google's keys are read from {string}")]
fn googles_keys_are_read_from(world: &mut Starting, address: String) {
    assert_eq!(world.config().google_endpoints.keys, address);
}

#[given(expr = "the site is said to be at version {string}")]
fn the_site_is_said_to_be_at_version(world: &mut Starting, version: String) {
    world.set("TEST_SITE_VERSION", version);
}

/// Checks the site reports the version `version`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it reports another, or none, or was told none.
#[then(expr = "the site reports version {int}")]
fn the_site_reports_version(world: &mut Starting, version: u64) {
    assert_eq!(world.config().test_site_version, Some(Some(version)));
}

/// Checks the site was told it has no version.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it was told one, or nothing.
#[then(expr = "the site reports that it has no version")]
fn the_site_reports_no_version(world: &mut Starting) {
    assert_eq!(world.config().test_site_version, Some(None));
}

/// Makes the scenario's folder.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder, as `Starting::folder` says.
#[given(expr = "a folder the specs made")]
fn a_folder_the_specs_made(world: &mut Starting) {
    world.folder();
}

/// Tells the site the help is searched in the scenario's folder.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder, as `Starting::folder` says, or
/// its path is not UTF-8.
#[given(expr = "the help is said to be searched in that folder")]
fn the_help_is_said_to_be_searched_in_that_folder(world: &mut Starting) {
    let folder = written(world.folder());
    world.set("TEST_HELP_SEARCH_DIRECTORY", folder);
}

/// Tells the site the help is searched in a folder that is not there.
///
/// # Panics
///
/// Where the scenario's folder cannot be made, or its path is not UTF-8, as `Starting::nowhere`
/// says.
#[given(expr = "the help is said to be searched in a folder that is not there")]
fn the_help_is_said_to_be_searched_nowhere(world: &mut Starting) {
    let nowhere = world.nowhere();
    world.set("TEST_HELP_SEARCH_DIRECTORY", nowhere);
}

/// Checks the help is searched in the folder the site was told.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is searched elsewhere, or the folder was not told.
#[then(expr = "the help is searched in that folder")]
fn the_help_is_searched_in_that_folder(world: &mut Starting) {
    assert_eq!(
        world.config().test_help_search_directory,
        Some(world.told("TEST_HELP_SEARCH_DIRECTORY"))
    );
}

/// Checks the help is searched where the build wrote it.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is searched in another folder.
#[then(expr = "the help is searched where the build wrote it")]
fn the_help_is_searched_where_the_build_wrote_it(world: &mut Starting) {
    assert_eq!(world.config().test_help_search_directory, None);
}

/// Tells the site the help is read from the scenario's folder.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder, as `Starting::folder` says, or
/// its path is not UTF-8.
#[given(expr = "the help is said to be read from that folder")]
fn the_help_is_said_to_be_read_from_that_folder(world: &mut Starting) {
    let folder = written(world.folder());
    world.set("TEST_HELP_DIRECTORY", folder);
}

/// Tells the site the help is read from a folder that is not there.
///
/// # Panics
///
/// Where the scenario's folder cannot be made, or its path is not UTF-8, as `Starting::nowhere`
/// says.
#[given(expr = "the help is said to be read from a folder that is not there")]
fn the_help_is_said_to_be_read_from_nowhere(world: &mut Starting) {
    let nowhere = world.nowhere();
    world.set("TEST_HELP_DIRECTORY", nowhere);
}

/// Checks the help is read from the folder the site was told.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read from elsewhere, or the folder was not told.
#[then(expr = "the help is read from that folder")]
fn the_help_is_read_from_that_folder(world: &mut Starting) {
    assert_eq!(
        world.config().test_help_directory,
        Some(world.told("TEST_HELP_DIRECTORY"))
    );
}

/// Checks the help is read where the build wrote it.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read from another folder.
#[then(expr = "the help is read where the build wrote it")]
fn the_help_is_read_where_the_build_wrote_it(world: &mut Starting) {
    assert_eq!(world.config().test_help_directory, None);
}

/// Tells the site emails are written in the scenario's folder.
///
/// # Panics
///
/// Where the folder cannot be made in the system's temporary folder, as `Starting::folder` says, or
/// its path is not UTF-8.
#[given(expr = "emails are said to be written in that folder")]
fn emails_are_said_to_be_written_in_that_folder(world: &mut Starting) {
    let folder = written(world.folder());
    world.set("TEST_EMAIL_FOLDER", folder);
}

/// Tells the site emails are written in a folder that is not there.
///
/// # Panics
///
/// Where the scenario's folder cannot be made, or its path is not UTF-8, as `Starting::nowhere`
/// says.
#[given(expr = "emails are said to be written in a folder that is not there")]
fn emails_are_said_to_be_written_nowhere(world: &mut Starting) {
    let nowhere = world.nowhere();
    world.set("TEST_EMAIL_FOLDER", nowhere);
}

// A file where a folder was meant: this very file, which is there and is none.
#[given(expr = "emails are said to be written in a file")]
fn emails_are_said_to_be_written_in_a_file(world: &mut Starting) {
    world.set(
        "TEST_EMAIL_FOLDER",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/infrastructure/config.steps.rs"
        ),
    );
}

/// Checks emails are written in the folder the site was told.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are written elsewhere, or the folder was not told.
#[then(expr = "emails are written in that folder")]
fn emails_are_written_in_that_folder(world: &mut Starting) {
    assert_eq!(
        world.config().test_email_folder,
        Some(world.told("TEST_EMAIL_FOLDER"))
    );
}

/// Checks emails are written where the site writes them.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are written in another folder.
#[then(expr = "emails are written where the site writes them")]
fn emails_are_written_where_the_site_writes_them(world: &mut Starting) {
    assert_eq!(world.config().test_email_folder, None);
}
