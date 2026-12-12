//! The steps of `region.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/region.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::region::{Region, RegionCode};
use croquetscores_domain::validation::{Code, ValidationError};
use cucumber::{World, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

type Made = Result<Region, ValidationError<RegionCode>>;

/// The region the scenario made, or why it was refused.
#[derive(Debug, Default, World)]
struct Worlds {
    made: Option<Made>,
}

impl Worlds {
    /// The region the scenario made.
    ///
    /// # Panics
    ///
    /// Where no region was made, or it was refused.
    fn region(&self) -> &Region {
        match self.made.as_ref().expect("no region was made") {
            Ok(region) => region,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code().as_str()),
        }
    }
}

/// Makes the region coded `code`, named Victoria.
///
/// # Panics
///
/// Where `code` has a backslash the scenario cannot write, as `unescape` says.
#[when(expr = "the region {string} is made")]
fn the_region_is_made(world: &mut Worlds, code: String) {
    world.made = Some(Region::new(&unescape(&code), "Victoria"));
}

/// Each accent typed after its letter, which is how some keyboards type it.
///
/// # Panics
///
/// Where `code` has no accent to type after its letter, or has a backslash the scenario cannot
/// write, as `unescape` says.
#[when(expr = "the region {string} is made with its accent typed after the letter")]
fn the_region_is_made_with_its_accent_typed_after_the_letter(world: &mut Worlds, code: String) {
    let code = unescape(&code);
    let typed: String = code.nfd().collect();
    assert_ne!(typed, code, "{code} has no accent to type after");
    world.made = Some(Region::new(&typed, "Victoria"));
}

/// Makes a region named `name`, coded vic.
///
/// # Panics
///
/// Where `name` has a backslash the scenario cannot write, as `unescape` says.
#[when(expr = "a region named {string} is made")]
fn a_region_named_is_made(world: &mut Worlds, name: String) {
    world.made = Some(Region::new("vic", &unescape(&name)));
}

/// Checks that the region's code is `code`.
///
/// # Panics
///
/// Where no region was made, or it was refused, or its code is another, or `code` has a backslash
/// the scenario cannot write, as `unescape` says.
#[then(expr = "the region's code is {string}")]
fn the_regions_code_is(world: &mut Worlds, code: String) {
    assert_eq!(world.region().code(), unescape(&code));
}

/// Checks that the region's name is `name`.
///
/// # Panics
///
/// Where no region was made, or it was refused, or its name is another, or `name` has a backslash
/// the scenario cannot write, as `unescape` says.
#[then(expr = "the region's name is {string}")]
fn the_regions_name_is(world: &mut Worlds, name: String) {
    assert_eq!(world.region().name(), unescape(&name));
}

/// Checks that the region, if one was made, was not refused.
///
/// # Panics
///
/// Where the region was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    if let Some(Err(refusal)) = &world.made {
        panic!("it was refused for breaking {}", refusal.code().as_str());
    }
}

/// Checks that making the region was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no region was made, or it was made, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no region was made") {
        Ok(region) => panic!("it was made, as {region}"),
        Err(refusal) => assert_eq!(refusal.code().as_str(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/region.feature"
    )));
}
