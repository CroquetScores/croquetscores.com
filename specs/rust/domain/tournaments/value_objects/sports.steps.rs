//! The steps of `sports.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/sports.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::sports::sports_offered;
use croquetscores_domain::tournaments::value_objects::website::Site;
use cucumber::{World, given, then, when};

#[path = "../../support/offered_on_sites.rs"]
mod offered_on_sites;
use offered_on_sites::{assert_offered_at, site_called};

/// The site the scenario named, and the sports found to be offered on it.
#[derive(Debug, Default, World)]
struct SportsOffered {
    site: Option<Site>,
    /// How many of what is offered the scenario has named, from the first.
    named: usize,
    offered: Vec<Sport>,
}

/// Names the site the sports are found for.
///
/// # Panics
///
/// Where there is no site called `name`, as `site_called` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the site {string}")]
fn the_site(world: &mut SportsOffered, name: String) {
    world.site = Some(site_called(&name));
}

/// Finds the sports the site named offers.
///
/// # Panics
///
/// Where the scenario named no site.
#[when("the sports it offers are found")]
fn the_sports_it_offers_are_found(world: &mut SportsOffered) {
    world.offered = sports_offered(world.site.expect("no site was named")).to_vec();
}

/// Checks that the sport `code` is among those found.
///
/// # Panics
///
/// Where the sport `code` is not among the sports found.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sport {string} is offered")]
fn the_sport_is_offered(world: &mut SportsOffered, code: String) {
    assert!(
        world.offered.iter().any(|sport| sport.code() == code),
        "{code} is not offered"
    );
}

/// Checks that the sport `code` is not among those found.
///
/// # Panics
///
/// Where the sport `code` is among the sports found.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the sport {string} is not offered")]
fn the_sport_is_not_offered(world: &mut SportsOffered, code: String) {
    assert!(
        world.offered.iter().all(|sport| sport.code() != code),
        "{code} is offered"
    );
}

/// Checks that the sport at `place`, counting from nought, is `code`, and counts it as named.
///
/// # Panics
///
/// As `assert_offered_at` does: where the sport at `place` is not `code`, or there is none there.
fn is_at(world: &mut SportsOffered, place: usize, code: &str) {
    world.named = place + 1;
    assert_offered_at(&world.offered, place, code, Sport::code);
}

/// Checks the first sport offered.
///
/// # Panics
///
/// Where the first sport offered is not `code`, or none is offered, as `is_at` does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first sport is {string}")]
fn the_first_sport_is(world: &mut SportsOffered, code: String) {
    is_at(world, 0, &code);
}

/// Checks the second sport offered.
///
/// # Panics
///
/// Where the second sport offered is not `code`, or there is no second, as `is_at` does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second sport is {string}")]
fn the_second_sport_is(world: &mut SportsOffered, code: String) {
    is_at(world, 1, &code);
}

/// Checks the third sport offered.
///
/// # Panics
///
/// Where the third sport offered is not `code`, or there is no third, as `is_at` does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the third sport is {string}")]
fn the_third_sport_is(world: &mut SportsOffered, code: String) {
    is_at(world, 2, &code);
}

/// Checks the fourth sport offered.
///
/// # Panics
///
/// Where the fourth sport offered is not `code`, or there is no fourth, as `is_at` does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fourth sport is {string}")]
fn the_fourth_sport_is(world: &mut SportsOffered, code: String) {
    is_at(world, 3, &code);
}

/// Checks that the scenario has named every sport offered.
///
/// # Panics
///
/// Where more sports are offered than the scenario has named, counting from the first.
#[then("there are no more sports")]
fn there_are_no_more_sports(world: &mut SportsOffered) {
    assert_eq!(world.offered.len(), world.named);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        SportsOffered::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/sports.feature"
            )),
    );
}
