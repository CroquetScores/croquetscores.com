//! The steps of `api_key_id.feature`, carried out against
//! `rust/crates/domain/src/accounts/account/api_key_id.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::accounts::account::ApiKeyId;
use croquetscores_domain::id::IdError;
use cucumber::{World, given, then, when};

/// The id the scenario minted or read, why reading it was refused, and what it was written as.
#[derive(Debug, Default, World)]
struct Ids {
    id: Option<ApiKeyId>,
    refusal: Option<IdError>,
    written: Option<String>,
}

impl Ids {
    /// The id the scenario minted or read.
    ///
    /// # Panics
    ///
    /// Where no id was minted or read.
    fn id(&self) -> &ApiKeyId {
        self.id.as_ref().expect("there is no id")
    }
}

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Names the kind of id the scenario is about.
#[given("the api key kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

#[when("a new id is minted")]
fn a_new_id_is_minted(world: &mut Ids) {
    world.id = Some(ApiKeyId::mint());
}

#[when(expr = "an id is read from {string}")]
fn an_id_is_read_from(world: &mut Ids, written: String) {
    match ApiKeyId::from_str(&written) {
        Ok(id) => world.id = Some(id),
        Err(refusal) => world.refusal = Some(refusal),
    }
}

/// Writes the id down.
///
/// # Panics
///
/// Where no id was minted or read.
#[when("it is written down")]
fn it_is_written_down(world: &mut Ids) {
    world.written = Some(world.id().to_string());
}

/// Checks that the id begins with `start`.
///
/// # Panics
///
/// Where no id was minted or read, or it does not begin with `start`.
#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Ids, start: String) {
    assert!(world.id().value().starts_with(&start), "{}", world.id());
}

/// Checks that what the id was written down as is `written`.
///
/// # Panics
///
/// Where the id was not written down, or was written down otherwise.
#[then(expr = "what was written is {string}")]
fn what_was_written_is(world: &mut Ids, written: String) {
    assert_eq!(world.written.as_deref(), Some(written.as_str()));
}

/// Checks that reading the id was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where reading the id was not refused, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Ids, code: String) {
    let refusal = world.refusal.expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Ids::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/accounts/account/api_key_id.feature"
    )));
}
