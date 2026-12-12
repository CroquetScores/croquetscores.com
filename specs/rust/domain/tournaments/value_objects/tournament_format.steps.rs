//! The steps of `tournament_format.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_format.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::tournament_format::{
    TournamentFormat, TournamentFormatCode,
};
use croquetscores_domain::validation::ValidationError;
use cucumber::{World, given, then, when};

#[path = "../../support/value_objects_made.rs"]
#[allow(
    dead_code,
    reason = "each value object's steps use only the checks its feature asks for"
)]
mod value_objects_made;
use value_objects_made::{assert_refused_for_unshown, expect_made};

type Made = Result<TournamentFormat, ValidationError<TournamentFormatCode>>;

/// The format the scenario made, and the one it is compared with, or why each was refused.
#[derive(Debug, Default, World)]
struct TournamentFormats {
    made: Option<Made>,
    other: Option<Made>,
}

impl TournamentFormats {
    /// What became of the format the scenario made.
    ///
    /// # Panics
    ///
    /// Where no format was made.
    fn made(&self) -> &Made {
        self.made.as_ref().expect("no format was made")
    }

    /// The format the scenario made.
    ///
    /// # Panics
    ///
    /// Where no format was made, or it was refused.
    fn format(&self) -> TournamentFormat {
        *expect_made(self.made())
    }

    /// The format the one made is compared with.
    ///
    /// # Panics
    ///
    /// Where nothing was compared, or the format it was compared with was refused.
    fn other(&self) -> TournamentFormat {
        *expect_made(self.other.as_ref().expect("nothing was compared"))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the format {string}")]
#[when(expr = "the format {string} is made")]
fn the_format_is_made(world: &mut TournamentFormats, name: String) {
    world.made = Some(TournamentFormat::from_str(&name));
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with the format {string}")]
fn it_is_compared_with(world: &mut TournamentFormats, name: String) {
    world.other = Some(TournamentFormat::from_str(&name));
}

/// Checks the name of the format made.
///
/// # Panics
///
/// Where the format's name is not `name`, or no format was made, or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the format's name is {string}")]
fn the_formats_name_is(world: &mut TournamentFormats, name: String) {
    assert_eq!(world.format().name(), name);
}

/// Checks the code of the format made.
///
/// # Panics
///
/// Where the format's code is not `code`, or no format was made, or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the format's code is {string}")]
fn the_formats_code_is(world: &mut TournamentFormats, code: String) {
    assert_eq!(world.format().code(), code);
}

/// Checks that the two formats are the same.
///
/// # Panics
///
/// Where they are different formats, or either was not made or was refused.
#[then("they are the same format")]
fn they_are_the_same(world: &mut TournamentFormats) {
    assert_eq!(world.format(), world.other());
}

/// Checks that the two formats are different.
///
/// # Panics
///
/// Where they are the same format, or either was not made or was refused.
#[then("they are different formats")]
fn they_are_different(world: &mut TournamentFormats) {
    assert_ne!(world.format(), world.other());
}

/// Checks that the format made is played by teams.
///
/// # Panics
///
/// Where the format is not played by teams, or no format was made, or it was refused.
#[then("it is played by teams")]
fn it_is_played_by_teams(world: &mut TournamentFormats) {
    assert!(world.format().is_team_format());
}

/// Checks that the format made is not played by teams.
///
/// # Panics
///
/// Where the format is played by teams, or no format was made, or it was refused.
#[then("it is not played by teams")]
fn it_is_not_played_by_teams(world: &mut TournamentFormats) {
    assert!(!world.format().is_team_format());
}

/// Checks that the format made has groups.
///
/// # Panics
///
/// Where the format has no groups, or no format was made, or it was refused.
#[then("it has groups")]
fn it_has_groups(world: &mut TournamentFormats) {
    assert!(world.format().has_groups());
}

/// Checks that the format made has no groups.
///
/// # Panics
///
/// Where the format has groups, or no format was made, or it was refused.
#[then("it has no groups")]
fn it_has_no_groups(world: &mut TournamentFormats) {
    assert!(!world.format().has_groups());
}

/// Checks that the format made is ranked by net matches.
///
/// # Panics
///
/// Where the format is not ranked by net matches, or no format was made, or it was refused.
#[then("it is ranked by net matches")]
fn it_is_ranked_by_net_matches(world: &mut TournamentFormats) {
    assert!(world.format().ranks_by_net_matches());
}

/// Checks that the format made is not ranked by net matches.
///
/// # Panics
///
/// Where the format is ranked by net matches, or no format was made, or it was refused.
#[then("it is not ranked by net matches")]
fn it_is_not_ranked_by_net_matches(world: &mut TournamentFormats) {
    assert!(!world.format().ranks_by_net_matches());
}

/// Checks that the format was made.
///
/// # Panics
///
/// Where no format was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut TournamentFormats) {
    expect_made(world.made());
}

/// Checks that the format was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no format was made, it was not refused, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut TournamentFormats, code: String) {
    assert_refused_for_unshown(world.made.as_ref().expect("nothing was made"), &code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        TournamentFormats::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/tournament_format.feature"
            )),
    );
}
