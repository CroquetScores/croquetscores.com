// The steps of website.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/website.rs. Not a harness of cargo's: cucumber reads
// the feature and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::website::{Site, Website, WebsiteError};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Websites {
    // What the last website made, or request placed, came to.
    result: Option<Result<Website, WebsiteError>>,
    website: Option<Website>,
    other: Option<Website>,
}

impl Websites {
    fn result(&self) -> Result<Website, WebsiteError> {
        self.result
            .expect("no website was made and no request placed")
    }

    fn website(&self) -> Website {
        self.website.expect("no website was given")
    }
}

fn made(host: &str) -> Website {
    Website::from_str(host)
        .unwrap_or_else(|refusal| panic!("{host} was refused for breaking {}", refusal.code()))
}

#[when(expr = "the website {string} is made")]
fn the_website_is_made(world: &mut Websites, host: String) {
    world.result = Some(Website::from_str(&host));
}

#[when(expr = "a request addressed to {string} is placed")]
fn a_request_addressed_to_is_placed(world: &mut Websites, host: String) {
    world.result = Some(Website::addressed_to(&host));
}

#[given(expr = "the website {string}")]
fn the_website(world: &mut Websites, host: String) {
    world.website = Some(made(&host));
}

#[when(expr = "it is compared with the website {string}")]
fn it_is_compared_with_the_website(world: &mut Websites, host: String) {
    world.other = Some(made(&host));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut Websites) {
    if let Err(refusal) = world.result() {
        panic!("it was refused for breaking {}", refusal.code());
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Websites, code: String) {
    match world.result() {
        Ok(website) => panic!("it was not refused, and is {website}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

#[then(expr = "it is for the website {string}")]
fn it_is_for_the_website(world: &mut Websites, host: String) {
    let website = world
        .result()
        .unwrap_or_else(|refusal| panic!("it was refused for breaking {}", refusal.code()));
    assert_eq!(website.host(), host);
}

#[then(expr = "it counts as the website {string}")]
fn it_counts_as_the_website(world: &mut Websites, host: String) {
    let website = world
        .result()
        .unwrap_or_else(|refusal| panic!("it was refused for breaking {}", refusal.code()));
    assert_eq!(website.counts_as().host(), host);
}

#[then(expr = "its address is {string}")]
fn its_address_is(world: &mut Websites, address: String) {
    assert_eq!(world.website().address(), address);
}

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

#[then("it is a try website")]
fn it_is_a_try_website(world: &mut Websites) {
    assert!(world.website().is_try());
}

#[then("it is not a try website")]
fn it_is_not_a_try_website(world: &mut Websites) {
    assert!(!world.website().is_try());
}

#[then("they are the same website")]
fn they_are_the_same_website(world: &mut Websites) {
    assert_eq!(
        world.website(),
        world.other.expect("no other website was given")
    );
}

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
