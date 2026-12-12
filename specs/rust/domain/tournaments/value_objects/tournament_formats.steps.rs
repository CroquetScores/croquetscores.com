//! The steps of `tournament_formats.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_formats.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use croquetscores_domain::tournaments::value_objects::tournament_format::TournamentFormat;
use croquetscores_domain::tournaments::value_objects::tournament_formats::formats_offered;
use croquetscores_domain::tournaments::value_objects::website::Site;
use cucumber::{World, given, then, when};

/// The site the scenario named, and the formats found to be offered on it.
#[derive(Debug, Default, World)]
struct Worlds {
    site: Option<Site>,
    /// How many of what is offered the scenario has named, from the first.
    named: usize,
    offered: Vec<TournamentFormat>,
}

/// The site called `name`.
///
/// # Panics
///
/// Where there is no site called `name`.
fn site_called(name: &str) -> Site {
    match name {
        "Croquet Scores" => Site::CroquetScores,
        "Gateball Scores" => Site::GateballScores,
        other => panic!("there is no site called {other}"),
    }
}

/// Names the site the formats are found for.
///
/// # Panics
///
/// Where there is no site called `name`.
#[given(expr = "the site {string}")]
fn the_site(world: &mut Worlds, name: String) {
    world.site = Some(site_called(&name));
}

/// Finds the formats the site named offers.
///
/// # Panics
///
/// Where the scenario named no site.
#[when("the formats it offers are found")]
fn the_formats_it_offers_are_found(world: &mut Worlds) {
    world.offered = formats_offered(world.site.expect("no site was named")).to_vec();
}

/// Checks that the format `name` is among those found.
///
/// # Panics
///
/// Where the format `name` is not among the formats found.
#[then(expr = "{string} is one of them")]
fn is_one_of_them(world: &mut Worlds, name: String) {
    assert!(
        world.offered.iter().any(|format| format.name() == name),
        "{name} is not offered"
    );
}

/// Checks that the format `name` is not among those found.
///
/// # Panics
///
/// Where the format `name` is among the formats found.
#[then(expr = "{string} is not one of them")]
fn is_not_one_of_them(world: &mut Worlds, name: String) {
    assert!(
        world.offered.iter().all(|format| format.name() != name),
        "{name} is offered"
    );
}

/// Checks that the format at `place`, counting from nought, is `name`, and counts it as named.
///
/// # Panics
///
/// Where the format at `place` is not `name`, or there is none there.
fn is_at(world: &mut Worlds, place: usize, name: &str) {
    world.named = place + 1;
    assert_eq!(
        world.offered.get(place).map(|format| format.name()),
        Some(name)
    );
}

/// Checks the first format offered.
///
/// # Panics
///
/// Where the first format offered is not `name`, or none is offered, as `is_at` does.
#[then(expr = "the first format is {string}")]
fn the_first_format_is(world: &mut Worlds, name: String) {
    is_at(world, 0, &name);
}

/// Checks the second format offered.
///
/// # Panics
///
/// Where the second format offered is not `name`, or there is no second, as `is_at` does.
#[then(expr = "the second format is {string}")]
fn the_second_format_is(world: &mut Worlds, name: String) {
    is_at(world, 1, &name);
}

/// Checks the third format offered.
///
/// # Panics
///
/// Where the third format offered is not `name`, or there is no third, as `is_at` does.
#[then(expr = "the third format is {string}")]
fn the_third_format_is(world: &mut Worlds, name: String) {
    is_at(world, 2, &name);
}

/// Checks the fourth format offered.
///
/// # Panics
///
/// Where the fourth format offered is not `name`, or there is no fourth, as `is_at` does.
#[then(expr = "the fourth format is {string}")]
fn the_fourth_format_is(world: &mut Worlds, name: String) {
    is_at(world, 3, &name);
}

/// Checks the fifth format offered.
///
/// # Panics
///
/// Where the fifth format offered is not `name`, or there is no fifth, as `is_at` does.
#[then(expr = "the fifth format is {string}")]
fn the_fifth_format_is(world: &mut Worlds, name: String) {
    is_at(world, 4, &name);
}

/// Checks that the scenario has named every format offered.
///
/// # Panics
///
/// Where more formats are offered than the scenario has named, counting from the first.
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
