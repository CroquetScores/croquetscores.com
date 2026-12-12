//! The steps of `website.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/website.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::website::{Site, Website, WebsiteError};
use cucumber::{World, given, then, when};

/// The websites the scenario made, gave and compared, and what a request placed came to.
#[derive(Debug, Default, World)]
struct Websites {
    /// What the last website made, or request placed, came to.
    result: Option<Result<Website, WebsiteError>>,
    website: Option<Website>,
    other: Option<Website>,
}

impl Websites {
    /// What the last website made, or request placed, came to.
    ///
    /// # Panics
    ///
    /// Where no website was made and no request placed.
    fn result(&self) -> Result<Website, WebsiteError> {
        self.result
            .expect("no website was made and no request placed")
    }

    /// The website the last website made, or request placed, came to.
    ///
    /// # Panics
    ///
    /// Where it was refused, or no website was made and no request placed.
    fn came_to(&self) -> Website {
        self.result()
            .unwrap_or_else(|refusal| panic!("it was refused for breaking {}", refusal.code()))
    }

    /// The website the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no website was given.
    fn website(&self) -> Website {
        self.website.expect("no website was given")
    }
}

/// The website `host`.
///
/// # Panics
///
/// Where `host` is refused as a website.
fn made(host: &str) -> Website {
    Website::from_str(host)
        .unwrap_or_else(|refusal| panic!("{host} was refused for breaking {}", refusal.code()))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the website {string} is made")]
fn the_website_is_made(world: &mut Websites, host: String) {
    world.result = Some(Website::from_str(&host));
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a request addressed to {string} is placed")]
fn a_request_addressed_to_is_placed(world: &mut Websites, host: String) {
    world.result = Some(Website::addressed_to(&host));
}

/// Gives the website `host`.
///
/// # Panics
///
/// Where `host` is refused as a website.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the website {string}")]
fn the_website(world: &mut Websites, host: String) {
    world.website = Some(made(&host));
}

/// Gives the website `host` to compare the one given with.
///
/// # Panics
///
/// Where `host` is refused as a website.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "it is compared with the website {string}")]
fn it_is_compared_with_the_website(world: &mut Websites, host: String) {
    world.other = Some(made(&host));
}

/// Checks that the website made, or request placed, was not refused.
///
/// # Panics
///
/// Where it was refused, or no website was made and no request placed.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Websites) {
    if let Err(refusal) = world.result() {
        panic!("it was refused for breaking {}", refusal.code());
    }
}

/// Checks that the website made, or request placed, was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused for breaking another rule, or no website was made and
/// no request placed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Websites, code: String) {
    match world.result() {
        Ok(website) => panic!("it was not refused, and is {website}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

/// Checks the website the website made, or request placed, came to.
///
/// # Panics
///
/// Where it came to a website other than `host`, or was refused, or no website was made and no
/// request placed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is for the website {string}")]
fn it_is_for_the_website(world: &mut Websites, host: String) {
    let website = world.came_to();
    assert_eq!(website.host(), host);
}

/// Checks the website the website made, or request placed, counts as.
///
/// # Panics
///
/// Where it counts as a website other than `host`, or was refused, or no website was made and no
/// request placed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it counts as the website {string}")]
fn it_counts_as_the_website(world: &mut Websites, host: String) {
    let website = world.came_to();
    assert_eq!(website.counts_as().host(), host);
}

/// Checks the address of the website given.
///
/// # Panics
///
/// Where its address is not `address`, or no website was given.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "its address is {string}")]
fn its_address_is(world: &mut Websites, address: String) {
    assert_eq!(world.website().address(), address);
}

/// Checks the site the website given serves.
///
/// # Panics
///
/// Where it serves a site other than the one called `name`, or no website was given.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it serves the site {string}")]
fn it_serves_the_site(world: &mut Websites, name: String) {
    // What the site is called is the web layer's, so it is said here in words
    // of the scenario and not by the domain.
    let called = match world.website().site() {
        Site::CroquetScores => "Croquet Scores",
        Site::GateballScores => "Gateball Scores",
    };
    assert_eq!(called, name);
}

/// Checks that the website given is a try website.
///
/// # Panics
///
/// Where it is not a try website, or no website was given.
#[then("it is a try website")]
fn it_is_a_try_website(world: &mut Websites) {
    assert!(world.website().is_try());
}

/// Checks that the website given is not a try website.
///
/// # Panics
///
/// Where it is a try website, or no website was given.
#[then("it is not a try website")]
fn it_is_not_a_try_website(world: &mut Websites) {
    assert!(!world.website().is_try());
}

/// Checks that the website given is the one it was compared with.
///
/// # Panics
///
/// Where they are different websites, or either was not given.
#[then("they are the same website")]
fn they_are_the_same_website(world: &mut Websites) {
    assert_eq!(
        world.website(),
        world.other.expect("no other website was given")
    );
}

/// Checks that the website given is not the one it was compared with.
///
/// # Panics
///
/// Where they are the same website, or either was not given.
#[then("they are different websites")]
fn they_are_different_websites(world: &mut Websites) {
    assert_ne!(
        world.website(),
        world.other.expect("no other website was given")
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Websites::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/website.feature"
    )));
}
