//! The steps of `advantage_golf_croquet.feature`, carried out against the loader the site's
//! settings are read by, which is where the setting is refused, and the one answer made of it. Not
//! a harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
use std::collections::HashMap;

use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use croquetscores_web::serving::advantage_golf_croquet::advantage_golf_croquet_is_offered;
use cucumber::{World, given, then, when};

/// What the site is told of Advantage Golf Croquet, and what a website was answered.
#[derive(Debug, Default, World)]
struct Offering {
    /// What the site is told of Advantage Golf Croquet, as the setting was written.
    setting: Option<String>,
    /// What a website answered, once one has been asked.
    offered: Option<bool>,
}

impl Offering {
    /// The setting a scenario is about, among everything the loader insists on before it will
    /// answer at all. None of the rest is reached: nothing here opens a database, serves a page or
    /// sends an email.
    ///
    /// # Panics
    ///
    /// Where the scenario has told the site nothing of Advantage Golf Croquet.
    fn loaded(&self) -> Result<Config, ConfigError> {
        let setting = self
            .setting
            .as_deref()
            .expect("The site was not told anything of Advantage Golf Croquet.");
        let settings: HashMap<String, String> = [
            ("DATABASE_URL", "postgres://nobody@localhost:5432/nothing"),
            ("SESSION_COOKIE_SECRET", "not a secret"),
            ("TOKEN_SIGNING_KEY", "not a key"),
            ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
            ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
            ("ADMINISTRATOR_EMAIL_ADDRESS", "nobody@example.com"),
            ("ADMINISTRATOR_EMAIL_FROM_NAME", "Nobody"),
            ("ADVANTAGE_GOLF_CROQUET", setting),
        ]
        .into_iter()
        .map(|(key, written)| (key.to_owned(), written.to_owned()))
        .collect();
        load_config(&settings)
    }
}

// Blank, which is what the settings hold for a key nobody has filled in.
#[given(expr = "the site is told nothing about Advantage Golf Croquet")]
fn the_site_is_told_nothing_about_advantage_golf_croquet(world: &mut Offering) {
    world.setting = Some(String::new());
}

#[given(expr = "the site is told Advantage Golf Croquet is offered")]
fn the_site_is_told_advantage_golf_croquet_is_offered(world: &mut Offering) {
    world.setting = Some("true".to_owned());
}

#[given(expr = "the site is told Advantage Golf Croquet is not offered")]
fn the_site_is_told_advantage_golf_croquet_is_not_offered(world: &mut Offering) {
    world.setting = Some("false".to_owned());
}

#[given(expr = "the site is told Advantage Golf Croquet is {string}")]
fn the_site_is_told_advantage_golf_croquet_is(world: &mut Offering, setting: String) {
    world.setting = Some(setting);
}

/// Asks whether Advantage Golf Croquet is offered on the website at `host`, under the settings
/// the scenario gave.
///
/// # Panics
///
/// Where the scenario has told the site nothing of Advantage Golf Croquet, the settings are
/// refused, or `host` is not a website.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "Advantage Golf Croquet is asked of {string}")]
fn advantage_golf_croquet_is_asked_of(world: &mut Offering, host: String) {
    let config = world
        .loaded()
        .unwrap_or_else(|refusal| panic!("The settings were not accepted: {refusal}"));
    // Development is reached by its host and port, as a browser writes them.
    let website = Website::addressed_to(&host)
        .unwrap_or_else(|refusal| panic!("{host} is no website: {refusal}"));
    world.offered = Some(advantage_golf_croquet_is_offered(
        website,
        config.advantage_golf_croquet,
    ));
}

/// Checks whether Advantage Golf Croquet was offered.
///
/// # Panics
///
/// Where it was offered and the scenario expects not, or the other way about, or no website has
/// been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^it is (offered|not offered)$")]
fn it_is(world: &mut Offering, which: String) {
    let offered = world.offered.expect("No website has been asked.");
    assert_eq!(offered, which == "offered");
}

/// Checks that the settings are refused, and the refusal names `key`.
///
/// # Panics
///
/// Where the settings are accepted, or the refusal does not name `key`, or the scenario has told
/// the site nothing of Advantage Golf Croquet.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the site cannot start for {string}")]
fn the_site_cannot_start_for(world: &mut Offering, key: String) {
    let Err(refusal) = world.loaded() else {
        panic!("The settings were accepted.");
    };
    assert!(
        refusal.to_string().contains(&key),
        "The refusal does not name {key}: {refusal}"
    );
}

/// What the runner carries out of these steps: `advantage_golf_croquet.feature`, by a world that
/// needs no runtime.
pub fn carried_out() -> crate::runner::Carried {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    crate::runner::Carried::of::<Offering>("specs/web-units/serving/advantage_golf_croquet.feature")
}
