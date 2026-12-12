//! The steps of `role.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/role.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::accounts::value_objects::role::Role;
use cucumber::{World, then, when};

#[path = "../../support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;
use lookup::Lookup;

/// The roles the scenario listed, and what it read back as a role: nothing read yet, nothing that
/// is a role, or the role.
#[derive(Debug, Default, World)]
struct Roles {
    listed: Vec<Role>,
    read: Lookup<Role>,
}

#[when("every role is listed")]
fn every_role_is_listed(world: &mut Roles) {
    world.listed = Role::ALL.to_vec();
}

/// Checks that `count` roles were listed.
///
/// # Panics
///
/// Where not `count` roles were listed.
#[then(expr = "there are {int} roles")]
fn there_are_roles(world: &mut Roles, count: usize) {
    assert_eq!(world.listed.len(), count);
}

/// Checks that a role written as `kept` was listed.
///
/// # Panics
///
/// Where no role written as `kept` was listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} is one of the roles")]
fn is_one_of_the_roles(world: &mut Roles, kept: String) {
    assert!(
        world.listed.iter().any(|role| role.written() == kept),
        "{kept} is not among {:?}",
        world.listed
    );
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "{string} is read back as a role")]
fn is_read_back_as_a_role(world: &mut Roles, written: String) {
    world.read = Role::from_str(&written).ok().into();
}

/// Checks that what was read back is a role.
///
/// # Panics
///
/// Where nothing was read back as a role, or it is not a role.
#[then("it is a role")]
fn it_is_a_role(world: &mut Roles) {
    assert!(world.read.expect_looked_for("nothing was read").is_some());
}

/// Checks that what was read back is not a role.
///
/// # Panics
///
/// Where nothing was read back as a role, or it is one.
#[then("it is not a role")]
fn it_is_not_a_role(world: &mut Roles) {
    assert!(world.read.expect_looked_for("nothing was read").is_none());
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Roles::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/value_objects/role.feature"
    )));
}
