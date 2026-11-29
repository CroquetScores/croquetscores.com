// The steps of events.feature, carried out against rust/crates/domain/src/events.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and
// there are no tests besides (AI.md section 1).
use std::collections::HashSet;

use croquetscores_domain::events::{Kind, ReadError};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Events {
    name: Option<String>,
    looked_up: Option<Result<Kind, ReadError>>,
    counted: Option<usize>,
    // Every kind with what was found when its own name was looked up, so that
    // a kind the lookup does not know, or finds as another, is named.
    each_looked_up: Vec<(Kind, Result<Kind, ReadError>)>,
}

impl Events {
    fn found(&self) -> Kind {
        match self.looked_up.as_ref().expect("no name was looked up") {
            Ok(kind) => *kind,
            Err(refusal) => panic!("the name was refused with {}", refusal.code()),
        }
    }
}

#[given(expr = "the name {string}")]
fn the_name(world: &mut Events, name: String) {
    world.name = Some(name);
}

#[when("the name is looked up")]
fn the_name_is_looked_up(world: &mut Events) {
    let name = world.name.as_deref().expect("no name was given");
    world.looked_up = Some(Kind::from_name(name));
}

#[when("the kinds known are counted")]
fn the_kinds_known_are_counted(world: &mut Events) {
    world.counted = Some(Kind::ALL.len());
}

#[when("each kind is looked up by the name it is kept under")]
fn each_kind_is_looked_up(world: &mut Events) {
    world.each_looked_up = Kind::ALL
        .iter()
        .map(|kind| (*kind, Kind::from_name(kind.name())))
        .collect();
}

// Counted as names and not as kinds, so that two kinds kept under one name are
// seen as fewer, which counting the list of kinds cannot show.
#[when("the names of the kinds are counted")]
fn the_names_of_the_kinds_are_counted(world: &mut Events) {
    let names: HashSet<&str> = Kind::ALL.iter().map(|kind| kind.name()).collect();
    world.counted = Some(names.len());
}

#[then(expr = "the kind found is kept under {string}")]
fn the_kind_found_is_kept_under(world: &mut Events, name: String) {
    assert_eq!(world.found().name(), name);
}

#[then(expr = "there are {int} of them")]
fn there_are(world: &mut Events, count: usize) {
    assert_eq!(world.counted.expect("nothing was counted"), count);
}

#[then(expr = "there are {int} different names")]
fn there_are_different_names(world: &mut Events, count: usize) {
    assert_eq!(world.counted.expect("nothing was counted"), count);
}

#[then("each is found as itself")]
fn each_is_found_as_itself(world: &mut Events) {
    assert!(!world.each_looked_up.is_empty(), "no kind was looked up");
    for (kind, found) in &world.each_looked_up {
        match found {
            Ok(found) => assert_eq!(found, kind, "{kind:?} was found as {found:?}"),
            Err(refusal) => panic!("{kind:?} was refused with {}", refusal.code()),
        }
    }
}

#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Events, code: String) {
    match world.looked_up.as_ref().expect("no name was looked up") {
        Ok(kind) => panic!("the name was known, as {kind:?}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Events::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/events"
    )));
}
