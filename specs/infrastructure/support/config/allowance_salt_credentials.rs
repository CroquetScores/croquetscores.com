//! The steps of `config.feature`, in `config.steps.rs`: the day's allowance, the imported
//! passwords' salt, and Google's credentials.

use cucumber::{given, then};

use super::Starting;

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
