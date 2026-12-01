// The steps of tournament_formats.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/tournament_formats.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_formats::formats_offered;
use croquetscores_domain::tournaments::value_objects::website::Site;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Worlds {
    site: Option<Site>,
    // How many of what is offered the scenario has named, from the first.
    named: usize,
    offered: Vec<TournamentFormat>,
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

#[when("the formats it offers are found")]
fn the_formats_it_offers_are_found(world: &mut Worlds) {
    world.offered = formats_offered(world.site.expect("no site was named")).to_vec();
}

#[then(expr = "{string} is one of them")]
fn is_one_of_them(world: &mut Worlds, name: String) {
    assert!(
        world.offered.iter().any(|format| format.name() == name),
        "{name} is not offered"
    );
}

#[then(expr = "{string} is not one of them")]
fn is_not_one_of_them(world: &mut Worlds, name: String) {
    assert!(
        world.offered.iter().all(|format| format.name() != name),
        "{name} is offered"
    );
}

fn is_at(world: &mut Worlds, place: usize, name: &str) {
    world.named = place + 1;
    assert_eq!(
        world.offered.get(place).map(|format| format.name()),
        Some(name)
    );
}

#[then(expr = "the first format is {string}")]
fn the_first_format_is(world: &mut Worlds, name: String) {
    is_at(world, 0, &name);
}

#[then(expr = "the second format is {string}")]
fn the_second_format_is(world: &mut Worlds, name: String) {
    is_at(world, 1, &name);
}

#[then(expr = "the third format is {string}")]
fn the_third_format_is(world: &mut Worlds, name: String) {
    is_at(world, 2, &name);
}

#[then(expr = "the fourth format is {string}")]
fn the_fourth_format_is(world: &mut Worlds, name: String) {
    is_at(world, 3, &name);
}

#[then(expr = "the fifth format is {string}")]
fn the_fifth_format_is(world: &mut Worlds, name: String) {
    is_at(world, 4, &name);
}

#[then("there are no more formats")]
fn there_are_no_more_formats(world: &mut Worlds) {
    assert_eq!(world.offered.len(), world.named);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tournament_formats.feature"
    )));
}
