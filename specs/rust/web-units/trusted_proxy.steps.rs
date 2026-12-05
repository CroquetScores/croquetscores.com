// The steps of trusted_proxy.feature, carried out against the loader the site's settings are read
// by, which is where the setting is refused. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use std::collections::HashMap;

use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Starting {
    // What the site is told forwards requests to it, as the setting was written.
    trusted_proxy: Option<String>,
    // What starting came to, once the site has been started.
    started: Option<Result<Config, ConfigError>>,
}

impl Starting {
    // The setting a scenario is about, among everything the loader insists on before it will
    // answer at all. None of the rest is reached: nothing here opens a database, serves a page or
    // sends an email.
    fn settings(&self) -> HashMap<String, String> {
        let trusted_proxy = self
            .trusted_proxy
            .as_deref()
            .expect("The site was not told what forwards requests to it.");
        [
            ("DATABASE_URL", "postgres://nobody@localhost:5432/nothing"),
            ("SESSION_COOKIE_SECRET", "not a secret"),
            ("TOKEN_SIGNING_KEY", "not a key"),
            ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
            ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
            ("ADMINISTRATOR_EMAIL_ADDRESS", "nobody@example.com"),
            ("ADMINISTRATOR_EMAIL_FROM_NAME", "Nobody"),
            ("TRUSTED_PROXY", trusted_proxy),
        ]
        .into_iter()
        .map(|(key, written)| (key.to_owned(), written.to_owned()))
        .collect()
    }

    fn started(&self) -> &Result<Config, ConfigError> {
        self.started
            .as_ref()
            .expect("The site has not been started.")
    }
}

#[given(expr = "the site is told nothing forwards requests to it")]
fn the_site_is_told_nothing_forwards_requests_to_it(world: &mut Starting) {
    world.trusted_proxy = Some(String::new());
}

#[given(expr = "the site is told requests are forwarded by {string}")]
fn the_site_is_told_requests_are_forwarded_by(world: &mut Starting, proxies: String) {
    world.trusted_proxy = Some(proxies);
}

// Reading the settings is the first thing a start does and the only part of it this setting
// reaches: a site whose settings are unusable never gets as far as building anything.
#[when(expr = "the site starts")]
fn the_site_starts(world: &mut Starting) {
    world.started = Some(load_config(&world.settings()));
}

#[then(expr = "it starts")]
fn it_starts(world: &mut Starting) {
    if let Err(refusal) = world.started() {
        panic!("The site did not start: {refusal}");
    }
}

#[then(expr = "it refuses to start")]
fn it_refuses_to_start(world: &mut Starting) {
    assert!(world.started().is_err(), "The site started.");
}

#[then(expr = "what it says names the setting")]
fn what_it_says_names_the_setting(world: &mut Starting) {
    let Err(refusal) = world.started() else {
        panic!("The site started.");
    };
    assert!(
        refusal.to_string().contains("TRUSTED_PROXY"),
        "What it says does not name the setting: {refusal}"
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(Starting::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/web-units/trusted_proxy.feature"
    )));
}
