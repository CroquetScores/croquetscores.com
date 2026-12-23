//! The steps of `config.feature`, in `config.steps.rs`: the world rankings, the database's
//! connections, the log, the port, the switch for database access, and the test control.

use cucumber::{given, then};
use std::path::PathBuf;
use std::time::Duration;

use super::Starting;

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
