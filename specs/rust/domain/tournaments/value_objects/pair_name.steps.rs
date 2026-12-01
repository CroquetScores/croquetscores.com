// The steps of pair_name.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/pair_name.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::value_objects::pair_name::{pair_members, pair_name};
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

#[derive(Debug, Default, World)]
struct Worlds {
    first: Option<String>,
    second: Option<String>,
    called: Option<String>,
    named: Option<String>,
    members: Option<Option<(String, String)>>,
}

impl Worlds {
    fn members(&self) -> &(String, String) {
        self.members
            .as_ref()
            .expect("the pair was not read back")
            .as_ref()
            .expect("the name is not a pair's")
    }
}

#[given(expr = "the first name {string}")]
fn the_first_name(world: &mut Worlds, written: String) {
    world.first = Some(unescape(&written));
}

#[given(expr = "the second name {string}")]
fn the_second_name(world: &mut Worlds, written: String) {
    world.second = Some(unescape(&written));
}

#[when("the pair is named")]
fn the_pair_is_named(world: &mut Worlds) {
    let first = world.first.as_deref().expect("no first name");
    let second = world.second.as_deref().expect("no second name");
    world.named = Some(pair_name(first, second));
}

#[then(expr = "the pair is called {string}")]
fn the_pair_is_called(world: &mut Worlds, written: String) {
    assert_eq!(world.named.as_deref(), Some(unescape(&written).as_str()));
}

#[given(expr = "the pair called {string}")]
fn the_pair_called(world: &mut Worlds, written: String) {
    world.called = Some(unescape(&written));
}

#[when("the pair is read back")]
fn the_pair_is_read_back(world: &mut Worlds) {
    world.members = Some(pair_members(
        world.called.as_deref().expect("no pair was named"),
    ));
}

#[then(expr = "the first player of the pair is {string}")]
fn the_first_player_of_the_pair_is(world: &mut Worlds, written: String) {
    assert_eq!(world.members().0, unescape(&written));
}

#[then(expr = "the second player of the pair is {string}")]
fn the_second_player_of_the_pair_is(world: &mut Worlds, written: String) {
    assert_eq!(world.members().1, unescape(&written));
}

#[then("the name is not a pair's")]
fn the_name_is_not_a_pairs(world: &mut Worlds) {
    assert_eq!(
        world.members.as_ref().expect("the pair was not read back"),
        &None
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/pair_name.feature"
    )));
}
