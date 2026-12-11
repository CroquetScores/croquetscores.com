// The steps of tournament_format.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/tournament_format.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::tournament_format::{
    TournamentFormat, TournamentFormatCode,
};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<TournamentFormat, ValidationError<TournamentFormatCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    other: Option<Made>,
}

impl Worlds {
    fn made(&self) -> TournamentFormat {
        match self.made.as_ref().expect("no format was made") {
            Ok(made) => *made,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    fn other(&self) -> TournamentFormat {
        match self.other.as_ref().expect("nothing was compared") {
            Ok(other) => *other,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[given(expr = "the format {string}")]
#[when(expr = "the format {string} is made")]
fn the_format_is_made(world: &mut Worlds, name: String) {
    world.made = Some(TournamentFormat::from_str(&name));
}

#[when(expr = "it is compared with the format {string}")]
fn it_is_compared_with(world: &mut Worlds, name: String) {
    world.other = Some(TournamentFormat::from_str(&name));
}

#[then(expr = "the format's name is {string}")]
fn the_formats_name_is(world: &mut Worlds, name: String) {
    assert_eq!(world.made().name(), name);
}

#[then(expr = "the format's code is {string}")]
fn the_formats_code_is(world: &mut Worlds, code: String) {
    assert_eq!(world.made().code(), code);
}

#[then("they are the same format")]
fn they_are_the_same(world: &mut Worlds) {
    assert_eq!(world.made(), world.other());
}

#[then("they are different formats")]
fn they_are_different(world: &mut Worlds) {
    assert_ne!(world.made(), world.other());
}

#[then("it is played by teams")]
fn it_is_played_by_teams(world: &mut Worlds) {
    assert!(world.made().is_team_format());
}

#[then("it is not played by teams")]
fn it_is_not_played_by_teams(world: &mut Worlds) {
    assert!(!world.made().is_team_format());
}

#[then("it has groups")]
fn it_has_groups(world: &mut Worlds) {
    assert!(world.made().has_groups());
}

#[then("it has no groups")]
fn it_has_no_groups(world: &mut Worlds) {
    assert!(!world.made().has_groups());
}

#[then("it is ranked by net matches")]
fn it_is_ranked_by_net_matches(world: &mut Worlds) {
    assert!(world.made().ranks_by_net_matches());
}

#[then("it is not ranked by net matches")]
fn it_is_not_ranked_by_net_matches(world: &mut Worlds) {
    assert!(!world.made().ranks_by_net_matches());
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.made();
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match &world.made {
        Some(Ok(_)) => panic!("it was made"),
        Some(Err(refusal)) => assert_eq!(refusal.code().as_str(), code),
        None => panic!("nothing was made"),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tournament_format.feature"
    )));
}
