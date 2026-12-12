//! The steps of `api_key_scope.feature`, carried out against
//! `rust/crates/domain/src/accounts/value_objects/api_key_scope.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::accounts::value_objects::api_key_scope::{ApiKeyScope, ApiKeyScopeCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<ApiKeyScope, ValidationError<ApiKeyScopeCode>>;

/// The scope the scenario made, or why making it was refused.
#[derive(Debug, Default, World)]
struct Scopes {
    made: Option<Made>,
}

impl Scopes {
    /// The scope the scenario made, or why making it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario made no scope.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no api key scope was made")
    }

    /// The scope the scenario made.
    ///
    /// # Panics
    ///
    /// Where the scenario made no scope, or making it was refused.
    fn scope(&self) -> ApiKeyScope {
        match self.made() {
            Ok(scope) => *scope,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// Makes a key's scope of `written`.
///
/// # Panics
///
/// Where `written` has a backslash that is not one a scenario can write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the api key scope {string} is made")]
fn the_api_key_scope_is_made(world: &mut Scopes, written: String) {
    world.made = Some(ApiKeyScope::from_str(&unescape(&written)));
}

/// Checks that a key of the scope made may read.
///
/// # Panics
///
/// Where no scope was made, or making it was refused, or a key of it may not read.
#[then("the key may read")]
fn the_key_may_read(world: &mut Scopes) {
    assert!(world.scope().may_read());
}

/// Checks that a key of the scope made may not write.
///
/// # Panics
///
/// Where no scope was made, or making it was refused, or a key of it may write.
#[then("the key may not write")]
fn the_key_may_not_write(world: &mut Scopes) {
    assert!(!world.scope().may_write());
}

/// Checks that a key of the scope made may write.
///
/// # Panics
///
/// Where no scope was made, or making it was refused, or a key of it may not write.
#[then("the key may write")]
fn the_key_may_write(world: &mut Scopes) {
    assert!(world.scope().may_write());
}

/// Checks that the code of the scope made is `code`.
///
/// # Panics
///
/// Where no scope was made, or making it was refused, or its code is another.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the api key scope's code is {string}")]
fn the_api_key_scopes_code_is(world: &mut Scopes, code: String) {
    assert_eq!(world.scope().code(), code);
}

/// Checks that making the scope was not refused.
///
/// # Panics
///
/// Where no scope was made, or making it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Scopes) {
    let _ = world.scope();
}

/// Checks that making the scope was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no scope was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Scopes, code: String) {
    match world.made() {
        Ok(scope) => panic!("it was made, as {scope:?}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Scopes::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/value_objects/api_key_scope.feature"
    )));
}
