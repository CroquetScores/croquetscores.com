// The steps of sports.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/sports.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Site;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Worlds {
    site: Option<Site>,
    // How many of what is offered the scenario has named, from the first.
    named: usize,
    offered: Vec<Sport>,
}

fn site_called(name: &str) -> Site {
    match name {
        "Croquet Scores" => Site::CroquetScores,
        "Gateball Scores" => Site::GateballScores,
        other => panic!("there is no site called {other}"),
    }
}

#[given(expr = "the site {string}")]
fn the_site(world: &mut Worlds, name: String) {
    world.site = Some(site_called(&name));
}

#[when("the sports it offers are found")]
fn the_sports_it_offers_are_found(world: &mut Worlds) {
    world.offered = sports_offered(world.site.expect("no site was named")).to_vec();
}

#[then(expr = "the sport {string} is offered")]
fn the_sport_is_offered(world: &mut Worlds, code: String) {
    assert!(
        world.offered.iter().any(|sport| sport.code() == code),
        "{code} is not offered"
    );
}

#[then(expr = "the sport {string} is not offered")]
fn the_sport_is_not_offered(world: &mut Worlds, code: String) {
    assert!(
        world.offered.iter().all(|sport| sport.code() != code),
        "{code} is offered"
    );
}

fn is_at(world: &mut Worlds, place: usize, code: &str) {
    world.named = place + 1;
    assert_eq!(
        world.offered.get(place).map(|sport| sport.code()),
        Some(code)
    );
}

#[then(expr = "the first sport is {string}")]
fn the_first_sport_is(world: &mut Worlds, code: String) {
    is_at(world, 0, &code);
}

#[then(expr = "the second sport is {string}")]
fn the_second_sport_is(world: &mut Worlds, code: String) {
    is_at(world, 1, &code);
}

#[then(expr = "the third sport is {string}")]
fn the_third_sport_is(world: &mut Worlds, code: String) {
    is_at(world, 2, &code);
}

#[then(expr = "the fourth sport is {string}")]
fn the_fourth_sport_is(world: &mut Worlds, code: String) {
    is_at(world, 3, &code);
}

#[then("there are no more sports")]
fn there_are_no_more_sports(world: &mut Worlds) {
    assert_eq!(world.offered.len(), world.named);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/sports.feature"
    )));
}
