// The steps of sport.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/sport.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::sport::{Sport, SportCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

type Made = Result<Sport, ValidationError<SportCode>>;

#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
    other: Option<Made>,
}

impl Worlds {
    fn made(&self) -> Sport {
        match self.made.as_ref().expect("no sport was made") {
            Ok(made) => *made,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }

    fn other(&self) -> Sport {
        match self.other.as_ref().expect("nothing was compared") {
            Ok(other) => *other,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

#[given(expr = "the sport {string}")]
#[when(expr = "the sport {string} is made")]
fn the_sport_is_made(world: &mut Worlds, code: String) {
    world.made = Some(Sport::from_str(&code));
}

#[when(expr = "it is compared with the sport {string}")]
fn it_is_compared_with(world: &mut Worlds, code: String) {
    world.other = Some(Sport::from_str(&code));
}

#[then(expr = "the sport's name is {string}")]
fn the_sports_name_is(world: &mut Worlds, name: String) {
    assert_eq!(world.made().name(), name);
}

#[then("they are the same sport")]
fn they_are_the_same(world: &mut Worlds) {
    assert_eq!(world.made(), world.other());
}

#[then("they are different sports")]
fn they_are_different(world: &mut Worlds) {
    assert_ne!(world.made(), world.other());
}

#[then(regex = r"^the sport (has|does not have) world rankings$")]
fn the_sport_has_world_rankings(world: &mut Worlds, has: String) {
    assert_eq!(world.made().has_world_rankings(), has == "has");
}

#[then(regex = r"^the sport (counts|does not count) towards the world rankings$")]
fn the_sport_counts_towards_the_world_rankings(world: &mut Worlds, counts: String) {
    assert_eq!(
        world.made().counts_towards_world_rankings(),
        counts == "counts"
    );
}

#[then(expr = "the sport is usually played to {int} hoops")]
fn the_sport_is_usually_played_to_hoops(world: &mut Worlds, hoops: u32) {
    assert_eq!(world.made().usual_maximum_hoops(), hoops);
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
        "/../../../specs/rust/domain/tournaments/value_objects/sport.feature"
    )));
}
