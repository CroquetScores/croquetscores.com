// The steps of api_key_scope.feature, carried out against
// rust/crates/domain/src/accounts/value_objects/api_key_scope.rs. Not a harness of cargo's:
// cucumber reads the feature and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::accounts::value_objects::api_key_scope::{ApiKeyScope, ApiKeyScopeCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<ApiKeyScope, ValidationError<ApiKeyScopeCode>>;

#[derive(Debug, Default, World)]
struct Scopes {
    made: Option<Made>,
}

impl Scopes {
    fn scope(&self) -> ApiKeyScope {
        match self.made.as_ref().expect("no api key scope was made") {
            Ok(scope) => *scope,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[when(expr = "the api key scope {string} is made")]
fn the_api_key_scope_is_made(world: &mut Scopes, written: String) {
    world.made = Some(ApiKeyScope::from_str(&unescape(&written)));
}

#[then("the key may read")]
fn the_key_may_read(world: &mut Scopes) {
    assert!(world.scope().may_read());
}

#[then("the key may not write")]
fn the_key_may_not_write(world: &mut Scopes) {
    assert!(!world.scope().may_write());
}

#[then("the key may write")]
fn the_key_may_write(world: &mut Scopes) {
    assert!(world.scope().may_write());
}

#[then(expr = "the api key scope's code is {string}")]
fn the_api_key_scopes_code_is(world: &mut Scopes, code: String) {
    assert_eq!(world.scope().code(), code);
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Scopes) {
    let _ = world.scope();
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Scopes, code: String) {
    match world.made.as_ref().expect("no api key scope was made") {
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
