//! The steps of `config.feature`, in `config.steps.rs`: the administrator, the emergency contacts,
//! and loading.

use croquetscores_infrastructure::config::load_config;
use cucumber::{given, then, when};

use super::Starting;

#[given(expr = "the administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut Starting, address: String) {
    world.set("ADMINISTRATOR_EMAIL_ADDRESS", address);
}

#[given(expr = "there is no administrator's email address")]
fn there_is_no_administrators_email_address(world: &mut Starting) {
    world.settings.remove("ADMINISTRATOR_EMAIL_ADDRESS");
}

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
