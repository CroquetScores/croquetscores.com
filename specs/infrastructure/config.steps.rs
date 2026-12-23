//! The steps of `config.feature`, carried out against the loader the site's settings are read by.
//! Nothing here opens a database, serves a page or sends an email: the settings are handed to the
//! loader as a scenario wrote them, and what it made of them is read back. Not a harness of
//! cargo's: cucumber reads the feature and calls them, and there are no tests besides (AI.md
//! section 1).

// The parts, a module for each.
#[path = "support/config/allowance_salt_credentials.rs"]
mod allowance_salt_credentials;
#[path = "support/config/google_version_folders.rs"]
mod google_version_folders;
#[path = "support/config/mail_and_backup.rs"]
mod mail_and_backup;
#[path = "support/config/people_and_loading.rs"]
mod people_and_loading;
#[path = "support/config/rankings_to_test_control.rs"]
mod rankings_to_test_control;

pub use mail_and_backup::carried_out;

use std::collections::HashMap;
use std::path::PathBuf;

use croquetscores_infrastructure::config::{Config, ConfigError};
use cucumber::World;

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

// The emergency contacts ------------------------------------------------------

// Loading ---------------------------------------------------------------------

// The world rankings ----------------------------------------------------------

// The database's connections --------------------------------------------------

// The log ---------------------------------------------------------------------

// The port --------------------------------------------------------------------

// The switch for database access ----------------------------------------------

// The test control ------------------------------------------------------------

// Google ----------------------------------------------------------------------

// The version -----------------------------------------------------------------

// Folders ---------------------------------------------------------------------

// The day's allowance ---------------------------------------------------------

// The imported passwords' salt ----------------------------------------------------------

// Google's credentials -------------------------------------------------------

// The mail server --------------------------------------------------------------

// What the backup is told ---------------------------------------------------------
