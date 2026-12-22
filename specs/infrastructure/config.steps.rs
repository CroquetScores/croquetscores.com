//! The steps of `config.feature`, carried out against the loader the site's settings are read by.
//! Nothing here opens a database, serves a page or sends an email: the settings are handed to the
//! loader as a scenario wrote them, and what it made of them is read back. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
//! section 1).
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use croquetscores_infrastructure::email::smtp_email_sender::SmtpSettings;
use cucumber::{World, given, then, when};

/// The scenario's world: the settings the site is told, and what loading made of them.
#[derive(Debug, World)]
struct Starting {
    /// What the site is told, each setting by the name the environment gives it.
    settings: HashMap<String, String>,
    /// What loading made of them, once they have been loaded.
    loaded: Option<Result<Config, ConfigError>>,
    /// The folder the scenario made, removed after it.
    folder: Option<PathBuf>,
}

/// Everything the loader insists on before it will answer at all, but for the administrator's
/// email address, which every scenario says for itself. None of it is reached.
impl Default for Starting {
    fn default() -> Self {
        let settings = [
            ("DATABASE_URL", "postgres://nobody@localhost:5432/nothing"),
            ("SESSION_COOKIE_SECRET", "not a secret"),
            ("TOKEN_SIGNING_KEY", "not a key"),
            ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
            ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
            ("ADMINISTRATOR_EMAIL_FROM_NAME", "Nobody"),
        ]
        .into_iter()
        .map(|(key, written)| (key.to_owned(), written.to_owned()))
        .collect();
        Self {
            settings,
            loaded: None,
            folder: None,
        }
    }
}

impl Starting {
    /// Tells the site the setting `key` is `written`.
    fn set(&mut self, key: &str, written: impl Into<String>) {
        self.settings.insert(key.to_owned(), written.into());
    }

    /// What the loader answered.
    ///
    /// # Panics
    ///
    /// Where the settings have not been loaded yet.
    fn loaded(&self) -> Result<&Config, &ConfigError> {
        self.loaded
            .as_ref()
            .expect("The settings have not been loaded.")
            .as_ref()
    }

    /// The settings the loader made.
    ///
    /// # Panics
    ///
    /// Where the settings have not been loaded yet, or the loader refused them.
    fn config(&self) -> &Config {
        match self.loaded() {
            Ok(config) => config,
            Err(refusal) => panic!("The settings were not accepted: {refusal}"),
        }
    }

    /// The folder the scenario made, made now if it has not been.
    ///
    /// # Panics
    ///
    /// Where the folder cannot be made in the system's temporary folder.
    fn folder(&mut self) -> PathBuf {
        self.folder
            .get_or_insert_with(|| {
                let folder = std::env::temp_dir().join(format!("config-{}", uuid::Uuid::new_v4()));
                std::fs::create_dir_all(&folder).expect("a folder");
                folder
            })
            .clone()
    }

    /// A folder that is not there is one inside a folder the scenario made, so that it is missing
    /// on any machine.
    ///
    /// # Panics
    ///
    /// Where the scenario's folder cannot be made, as `folder` does, or its path is not UTF-8, as
    /// `written` does.
    fn nowhere(&mut self) -> String {
        written(self.folder().join("not-there"))
    }

    /// What a setting was told, to hold what the loader answered to.
    ///
    /// # Panics
    ///
    /// Where the setting `key` was not told.
    fn told(&self, key: &str) -> PathBuf {
        PathBuf::from(self.settings.get(key).expect("The setting was not told."))
    }
}

/// `path` as text.
///
/// # Panics
///
/// Where `path` is not UTF-8.
fn written(path: PathBuf) -> String {
    path.into_os_string()
        .into_string()
        .expect("a path in UTF-8")
}

// The administrator -----------------------------------------------------------

#[given(expr = "the administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut Starting, address: String) {
    world.set("ADMINISTRATOR_EMAIL_ADDRESS", address);
}

#[given(expr = "there is no administrator's email address")]
fn there_is_no_administrators_email_address(world: &mut Starting) {
    world.settings.remove("ADMINISTRATOR_EMAIL_ADDRESS");
}

// The emergency contacts ------------------------------------------------------

#[given(expr = "nobody is named as an emergency contact")]
fn nobody_is_named_as_an_emergency_contact(world: &mut Starting) {
    world.settings.remove("EMERGENCY_CONTACT_EMAIL_ADDRESSES");
}

#[given(expr = "the emergency contacts' email addresses are {string}")]
fn the_emergency_contacts_are(world: &mut Starting, addresses: String) {
    world.set("EMERGENCY_CONTACT_EMAIL_ADDRESSES", addresses);
}

/// Checks the settings name no emergency contacts.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they name some.
#[then(expr = "there are no emergency contacts")]
fn there_are_no_emergency_contacts(world: &mut Starting) {
    assert_eq!(
        world.config().emergency_contact_email_addresses,
        Vec::<String>::new()
    );
}

/// Checks the settings name one emergency contact.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they name another number of them.
#[then(expr = "there is only one emergency contact")]
fn there_is_only_one_emergency_contact(world: &mut Starting) {
    assert_eq!(world.config().emergency_contact_email_addresses.len(), 1);
}

/// Checks the first emergency contact is `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is another, or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first emergency contact is {string}")]
fn the_first_emergency_contact_is(world: &mut Starting, address: String) {
    assert_eq!(
        world.config().emergency_contact_email_addresses.first(),
        Some(&address)
    );
}

/// Checks the second emergency contact is `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is another, or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second emergency contact is {string}")]
fn the_second_emergency_contact_is(world: &mut Starting, address: String) {
    assert_eq!(
        world.config().emergency_contact_email_addresses.get(1),
        Some(&address)
    );
}

// Loading ---------------------------------------------------------------------

#[when(expr = "the settings are loaded")]
fn the_settings_are_loaded(world: &mut Starting) {
    world.loaded = Some(load_config(&world.settings));
}

/// Checks the loader accepted the settings.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them.
#[then(expr = "they are accepted")]
fn they_are_accepted(world: &mut Starting) {
    world.config();
}

/// Checks the loader refused the settings.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader accepted them.
#[then(expr = "they are refused")]
fn they_are_refused(world: &mut Starting) {
    assert!(world.loaded().is_err(), "The site started.");
}

// The setting is looked for in what the refusal says of each thing wrong, which is where a
// refusal names a setting, and not in the advice it ends with.
/// Checks the refusal names `setting`.
///
/// # Panics
///
/// Where the settings have not been loaded yet; where the loader accepted them; or where nothing
/// the refusal says is wrong names `setting`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal names the setting {string}")]
fn the_refusal_names_the_setting(world: &mut Starting, setting: String) {
    let Err(refusal) = world.loaded() else {
        panic!("The site started.");
    };
    assert!(
        refusal
            .problems()
            .iter()
            .any(|problem| problem.contains(&setting)),
        "{refusal}"
    );
}

// The world rankings ----------------------------------------------------------

#[given(expr = "the world rankings' lists are at {string} and {string}")]
fn the_world_rankings_lists_are_at(
    world: &mut Starting,
    association_croquet: String,
    golf_croquet: String,
) {
    world.set("WORLD_RANKING_AC_ADDRESS", association_croquet);
    world.set("WORLD_RANKING_GC_ADDRESS", golf_croquet);
}

#[given(expr = "only the Association Croquet list is said to be at {string}")]
fn only_the_association_croquet_list_is_at(world: &mut Starting, address: String) {
    world.set("WORLD_RANKING_AC_ADDRESS", address);
}

#[given(expr = "the world rankings are waited for {string}")]
fn the_world_rankings_are_said_to_be_waited_for(world: &mut Starting, milliseconds: String) {
    world.set("WORLD_RANKING_WAIT_MILLISECONDS", milliseconds);
}

/// Checks the Association Croquet world ranking list is read from `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read from another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the Association Croquet list is read from {string}")]
fn the_association_croquet_list_is_read_from(world: &mut Starting, address: String) {
    assert_eq!(
        world.config().world_ranking_addresses.association_croquet,
        address
    );
}

/// Checks the Golf Croquet world ranking list is read from `address`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read from another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the Golf Croquet list is read from {string}")]
fn the_golf_croquet_list_is_read_from(world: &mut Starting, address: String) {
    assert_eq!(world.config().world_ranking_addresses.golf_croquet, address);
}

/// Checks the world rankings are waited for `milliseconds`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are waited for another time.
#[then(expr = "the world rankings are waited for {int} milliseconds")]
fn the_world_rankings_are_waited_for(world: &mut Starting, milliseconds: u64) {
    assert_eq!(
        world.config().world_ranking_wait,
        Duration::from_millis(milliseconds)
    );
}

// The database's connections --------------------------------------------------

#[given(expr = "the database connections are limited to {string} in the environment")]
fn the_database_connections_are_said_to_be_limited_to(world: &mut Starting, limit: String) {
    world.set("DATABASE_CONNECTION_LIMIT", limit);
}

/// Checks the database's connections are limited to `limit`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are limited to another.
#[then(expr = "the database connections are limited to {int}")]
fn the_database_connections_are_limited_to(world: &mut Starting, limit: u32) {
    assert_eq!(world.config().database_connection_limit, limit);
}

// The log ---------------------------------------------------------------------

#[given(expr = "the site is told to log at the level {string}")]
fn the_site_is_told_to_log_at_the_level(world: &mut Starting, level: String) {
    world.set("LOG_LEVEL", level);
}

// A level is named in the feature as the setting writes it, in small letters, and by the log in
// a capital, so the two are held together without their case.
/// Checks the site logs at the level `level`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it logs at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site logs at the level {string}")]
fn the_site_logs_at_the_level(world: &mut Starting, level: String) {
    assert_eq!(world.config().log_level.name().to_lowercase(), level);
}

// The port --------------------------------------------------------------------

#[given(expr = "the site is told to listen on port {string}")]
fn the_site_is_told_to_listen_on_port(world: &mut Starting, port: String) {
    world.set("PORT", port);
}

/// Checks the site listens on port `port`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it listens on another.
#[then(expr = "the site listens on port {int}")]
fn the_site_listens_on_port(world: &mut Starting, port: u16) {
    assert_eq!(world.config().port, port);
}

// The switch for database access ----------------------------------------------

#[given(expr = "the switch for database access is said to be kept in {string}")]
fn the_switch_is_said_to_be_kept_in(world: &mut Starting, file: String) {
    world.set("DATABASE_ACCESS_FILE", file);
}

/// Checks the switch for database access is kept in `file`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is kept in another.
#[then(expr = "the switch for database access is kept in {string}")]
fn the_switch_is_kept_in(world: &mut Starting, file: String) {
    assert_eq!(world.config().database_access_file, PathBuf::from(file));
}

// The test control ------------------------------------------------------------

#[given(expr = "the test control is on for a database the specs made")]
fn the_test_control_is_on_for_a_scratch_database(world: &mut Starting) {
    world.set("TEST_CONTROL_TOKEN", "open sesame");
    world.set(
        "DATABASE_URL",
        "postgres://nobody@localhost:5432/zzz_delete_me_spec_nothing",
    );
}

#[given(expr = "the test control is on for a database the specs did not make")]
fn the_test_control_is_on_for_another_database(world: &mut Starting) {
    world.set("TEST_CONTROL_TOKEN", "open sesame");
    world.set("DATABASE_URL", "postgres://nobody@localhost:5432/nothing");
}

// The driver connects to the database `dbname` names, whatever the address's path says.
#[given(
    expr = "the test control is on for an address that names a database of the specs and connects to another"
)]
fn the_test_control_is_on_for_an_address_of_two_names(world: &mut Starting) {
    world.set("TEST_CONTROL_TOKEN", "open sesame");
    world.set(
        "DATABASE_URL",
        "postgres://nobody@localhost:5432/zzz_delete_me_spec_nothing?dbname=nothing",
    );
}

#[given(
    expr = "the test control is on for a database whose name only has the specs' mark within it"
)]
fn the_test_control_is_on_for_a_name_with_the_mark_within(world: &mut Starting) {
    world.set("TEST_CONTROL_TOKEN", "open sesame");
    world.set(
        "DATABASE_URL",
        "postgres://nobody@localhost:5432/not_zzz_delete_me_spec_nothing",
    );
}

// Google ----------------------------------------------------------------------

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

// The version -----------------------------------------------------------------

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

// Folders ---------------------------------------------------------------------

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

// The day's allowance ---------------------------------------------------------

#[given(expr = "a caller with no key is said to be allowed {string} requests a day")]
fn a_caller_with_no_key_is_said_to_be_allowed(world: &mut Starting, written: String) {
    world.set("TEST_API_REQUESTS_A_DAY_WITH_NO_KEY", written);
}

/// Checks a caller with no key is allowed `allowed` requests a day.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are allowed another number, or the usual.
#[then(expr = "a caller with no key is allowed {int} requests a day")]
fn a_caller_with_no_key_is_allowed(world: &mut Starting, allowed: u64) {
    assert_eq!(
        world.config().test_requests_a_day_with_no_key,
        Some(allowed)
    );
}

/// Checks a caller with no key is allowed the usual requests a day.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where they are allowed another number.
#[then(expr = "a caller with no key is allowed the usual requests a day")]
fn a_caller_with_no_key_is_allowed_the_usual(world: &mut Starting) {
    assert_eq!(world.config().test_requests_a_day_with_no_key, None);
}

// The imported passwords' salt ----------------------------------------------------------

#[given(expr = "the salt of the imported passwords is {string}")]
fn the_imported_passwords_salt_is(world: &mut Starting, salt: String) {
    world.set("OLD_SITE_PASSWORD_SALT", salt);
}

/// Checks the salt of the imported passwords is read as `salt`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as another, or not at all.
#[then(expr = "the salt of the imported passwords is {string}")]
fn the_imported_passwords_salt_read_is(world: &mut Starting, salt: String) {
    assert_eq!(world.config().imported_password_salt, Some(salt));
}

// Said without what the salt was, since a salt is a secret and a failure is read by whoever reads
// the run; this one is the scenario's own, but the habit is the one to keep.
/// Checks the site has no salt for the imported passwords.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where the site has a salt for the imported passwords.
#[then(expr = "the site has no salt for the imported passwords")]
fn the_site_has_no_old_salt(world: &mut Starting) {
    assert!(
        world.config().imported_password_salt.is_none(),
        "The site has a salt for the imported passwords."
    );
}

// Google's credentials -------------------------------------------------------

#[given(expr = "the site's name to Google is {string}")]
fn the_sites_name_to_google_is(world: &mut Starting, name: String) {
    world.set("GOOGLE_CLIENT_ID", name);
}

#[given(expr = "the site's secret with Google is {string}")]
fn the_sites_secret_with_google_is(world: &mut Starting, secret: String) {
    world.set("GOOGLE_CLIENT_SECRET", secret);
}

/// Checks the site's name to Google is read as `name`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it is read as another, or not at all.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's name to Google is read as {string}")]
fn the_sites_name_to_google_read_is(world: &mut Starting, name: String) {
    let google = world.config().google.as_ref();
    assert_eq!(
        google.map(|credentials| credentials.client_id.as_str()),
        Some(name.as_str())
    );
}

// Compared rather than shown, since a secret is not written in a failure, for the reason the
// imported passwords' salt is not.
/// Checks the site's secret with Google is read as `secret`.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where the site's secret with Google is another, or it has none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site's secret with Google is read as {string}")]
fn the_sites_secret_with_google_read_is(world: &mut Starting, secret: String) {
    let google = world.config().google.as_ref();
    assert!(
        google.is_some_and(|credentials| credentials.client_secret == secret),
        "The site's secret with Google is not the one told."
    );
}

/// Checks the site has no credentials for Google.
///
/// # Panics
///
/// Where the settings have not been loaded yet, or the loader refused them, as `Starting::config`
/// says; or where it has some.
#[then(expr = "the site has no credentials for Google")]
fn the_site_has_no_credentials_for_google(world: &mut Starting) {
    assert!(
        world.config().google.is_none(),
        "The site has credentials for Google."
    );
}

// The mail server --------------------------------------------------------------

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

// What the backup is told ---------------------------------------------------------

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
