//! The steps of `search_engines.feature`, carried out against the loader the site's settings
//! are read by, which is where the setting is refused. What the site then answers is asked of the
//! running site by `specs/web`, so nothing of the web crate is named here. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use std::collections::HashMap;

use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use cucumber::{World, given, then, when};

/// A start of the site, told one setting as a scenario wrote it.
#[derive(Debug, Default, World)]
struct Indexing {
    /// What the site is told of search engines, as the setting was written.
    setting: Option<String>,
    /// What starting came to, once the site has been started.
    started: Option<Result<Config, ConfigError>>,
}

impl Indexing {
    /// The setting a scenario is about, among everything the loader insists on before it will
    /// answer at all. None of the rest is reached: nothing here opens a database, serves a page or
    /// sends an email.
    ///
    /// # Panics
    ///
    /// Where the scenario has not said what the site is told of search engines.
    fn settings(&self) -> HashMap<String, String> {
        let setting = self
            .setting
            .as_deref()
            .expect("The site was not told anything of search engines.");
        [
            ("DATABASE_URL", "postgres://nobody@localhost:5432/nothing"),
            ("SESSION_COOKIE_SECRET", "not a secret"),
            ("TOKEN_SIGNING_KEY", "not a key"),
            ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
            ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
            ("ADMINISTRATOR_EMAIL_ADDRESS", "nobody@example.com"),
            ("ADMINISTRATOR_EMAIL_FROM_NAME", "Nobody"),
            ("SEARCH_ENGINES_WELCOME", setting),
        ]
        .into_iter()
        .map(|(key, written)| (key.to_owned(), written.to_owned()))
        .collect()
    }

    /// What starting the site came to.
    ///
    /// # Panics
    ///
    /// Where the scenario has not started the site.
    fn started(&self) -> Result<&Config, &ConfigError> {
        self.started
            .as_ref()
            .expect("The site has not been started.")
            .as_ref()
    }
}

#[given(expr = "the site is told search engines are {string}")]
fn the_site_is_told_search_engines_are(world: &mut Indexing, setting: String) {
    world.setting = Some(setting);
}

// Reading the settings is the first thing a start does and the only part of it this setting
// reaches: a site whose settings are unusable never gets as far as building anything.
/// Reads the settings the site is told, as starting it does first.
///
/// # Panics
///
/// As `settings` does: where the scenario has not said what the site is told of search engines.
#[when(expr = "the site is started")]
fn the_site_is_started(world: &mut Indexing) {
    world.started = Some(load_config(&world.settings()));
}

/// Checks that the site's settings were taken.
///
/// # Panics
///
/// Where the site refused its settings, or the scenario has not started it.
#[then(expr = "it is up")]
fn it_is_up(world: &mut Indexing) {
    if let Err(refusal) = world.started() {
        panic!("The site did not start: {refusal}");
    }
}

/// Checks that the site refused its settings.
///
/// # Panics
///
/// Where the site took its settings, or the scenario has not started it.
#[then(expr = "the setting is refused")]
fn the_setting_is_refused(world: &mut Indexing) {
    assert!(world.started().is_err(), "The site started.");
}

/// Checks that what the site refused its settings with names `SEARCH_ENGINES_WELCOME`.
///
/// # Panics
///
/// Where the site took its settings, the refusal does not name `SEARCH_ENGINES_WELCOME`, or the
/// scenario has not started the site.
#[then(expr = "the refusal names the setting")]
fn the_refusal_names_the_setting(world: &mut Indexing) {
    let Err(refusal) = world.started() else {
        panic!("The site started.");
    };
    assert!(
        refusal.to_string().contains("SEARCH_ENGINES_WELCOME"),
        "The refusal does not name the setting: {refusal}"
    );
}

/// What the runner carries out of these steps: `search_engines.feature`, by a world that needs no
/// runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Indexing>("specs/web-units/discovery/search_engines.feature")
}
