//! The steps of `score.feature`, carried out against
//! `rust/crates/domain/src/tournaments/competition/value_objects/score.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::tournaments::competition::value_objects::score::{Score, ScoreCode};
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, given, then, when};

#[path = "../../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Score, ValidationError<ScoreCode>>;

/// The website a score is read on, the score read or what it was refused for, and whether it was
/// more than the score it was compared with.
#[derive(Debug, Default, World)]
struct Worlds {
    website: Option<Website>,
    made: Option<Made>,
    more: Option<bool>,
}

impl Worlds {
    /// The website the scenario named.
    ///
    /// # Panics
    ///
    /// Where no website has been named.
    fn website(&self) -> Website {
        self.website.expect("no website was named")
    }

    /// The score the scenario read.
    ///
    /// # Panics
    ///
    /// Where no score has been read, or it was refused.
    fn score(&self) -> &Score {
        match self.made.as_ref().expect("no score was read") {
            Ok(score) => score,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// Names the website `host`, which scores are read on.
///
/// # Panics
///
/// Where `host` cannot be read as a website.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the website {string}")]
fn the_website(world: &mut Worlds, host: String) {
    world.website = Some(Website::from_str(&host).expect("a website"));
}

/// Reads the score `typed` before what the scenario is about.
///
/// # Panics
///
/// Where no website has been named, or what the feature wrote for it has a backslash in it that a
/// scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the score {string}")]
fn the_score(world: &mut Worlds, typed: String) {
    world.made = Some(Score::read(&unescape(&typed), world.website()));
}

/// Reads the score `typed`.
///
/// # Panics
///
/// Where no website has been named, or what the feature wrote for it has a backslash in it that a
/// scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the score {string} is read")]
fn the_score_is_read(world: &mut Worlds, typed: String) {
    world.made = Some(Score::read(&unescape(&typed), world.website()));
}

/// Compares the score with the score `typed`.
///
/// # Panics
///
/// Where the score `typed` is refused, or no website has been named, or no score has been read, or
/// it was refused, or what the feature wrote for it has a backslash in it that a scenario cannot
/// write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with the score {string}")]
fn it_is_compared_with_the_score(world: &mut Worlds, typed: String) {
    let other = Score::read(&unescape(&typed), world.website()).expect("a score");
    world.more = Some(world.score().is_more_than(&other));
}

/// Checks the score is worth `points`.
///
/// # Panics
///
/// Where the score is worth some other number of points, or no score has been read, or it was
/// refused.
#[then(expr = "the score's points are {int}")]
fn the_scores_points_are(world: &mut Worlds, points: u64) {
    assert_eq!(world.score().points(), points);
}

/// Checks the score is written `written`.
///
/// # Panics
///
/// Where the score is written some other way, or no score has been read, or it was refused, or what
/// the feature wrote has a backslash in it that a scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the score is written {string}")]
fn the_score_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.score().to_string(), unescape(&written));
}

/// Checks the score is marked as the winner's.
///
/// # Panics
///
/// Where it is not, or no score has been read, or it was refused.
#[then("the score is marked as the winner's")]
fn the_score_is_marked(world: &mut Worlds) {
    assert!(world.score().marked());
}

/// Checks the score is not marked as the winner's.
///
/// # Panics
///
/// Where it is, or no score has been read, or it was refused.
#[then("the score is not marked as the winner's")]
fn the_score_is_not_marked(world: &mut Worlds) {
    assert!(!world.score().marked());
}

/// Checks the score was more than the one it was compared with.
///
/// # Panics
///
/// Where it was not, or the scores have not been compared.
#[then("it is more")]
fn it_is_more(world: &mut Worlds) {
    assert_eq!(world.more, Some(true));
}

/// Checks the score was not more than the one it was compared with.
///
/// # Panics
///
/// Where it was, or the scores have not been compared.
#[then("it is not more")]
fn it_is_not_more(world: &mut Worlds) {
    assert_eq!(world.more, Some(false));
}

/// Checks reading the score was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where the score was read, or was refused for breaking another rule, or no score has been read.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no score was read") {
        Ok(score) => panic!("it was read, as {score}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/competition/value_objects/score.feature"
    )));
}
