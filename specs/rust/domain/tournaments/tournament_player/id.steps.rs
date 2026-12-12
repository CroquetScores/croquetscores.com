//! The steps of `tournament_player/id.feature`, carried out against
//! `rust/crates/domain/src/tournaments/tournament_player/id.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::id::IdError;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{World, given, then, when};

/// The id the scenario made or read, what reading one was refused for, and what it was written as.
#[derive(Debug, Default, World)]
struct Ids {
    id: Option<TournamentPlayerId>,
    refusal: Option<IdError>,
    written: Option<String>,
}

impl Ids {
    /// The id the scenario made or read.
    ///
    /// # Panics
    ///
    /// Where no id has been minted or read.
    fn id(&self) -> &TournamentPlayerId {
        self.id.as_ref().expect("there is no id")
    }
}

// There is one kind here, so there is nothing for this to choose. It says in the
// scenario what the ids in it are of.
/// Says which kind of id the scenario is about.
#[given("the tournament player kind of id")]
fn the_kind_of_id(_world: &mut Ids) {}

#[when("a new id is minted")]
fn a_new_id_is_minted(world: &mut Ids) {
    world.id = Some(TournamentPlayerId::mint());
}

#[when(expr = "an id is read from {string}")]
fn an_id_is_read_from(world: &mut Ids, written: String) {
    match TournamentPlayerId::from_str(&written) {
        Ok(id) => world.id = Some(id),
        Err(refusal) => world.refusal = Some(refusal),
    }
}

/// Writes the id down.
///
/// # Panics
///
/// Where no id has been minted or read.
#[when("it is written down")]
fn it_is_written_down(world: &mut Ids) {
    world.written = Some(world.id().to_string());
}

/// Checks the id begins with `start`.
///
/// # Panics
///
/// Where the id does not begin with `start`, or no id has been minted or read.
#[then(expr = "it begins with {string}")]
fn it_begins_with(world: &mut Ids, start: String) {
    assert!(world.id().value().starts_with(&start), "{}", world.id());
}

/// Checks the id was written as `written`.
///
/// # Panics
///
/// Where the id was written some other way, or was not written down at all.
#[then(expr = "what was written is {string}")]
fn what_was_written_is(world: &mut Ids, written: String) {
    assert_eq!(world.written.as_deref(), Some(written.as_str()));
}

/// Checks reading the id was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where reading the id was not refused, or was refused for breaking another rule.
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
        "/../../../specs/rust/domain/tournaments/tournament_player/id.feature"
    )));
}
