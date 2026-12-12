//! The steps of `country.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/country.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::value_objects::country::{Country, CountryError};
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::region::Region;
use cucumber::{World, given, then, when};

#[path = "../../support/in_order.rs"]
mod in_order;
use in_order::at;

/// The flags and regions the scenario gave, the countries made of them, and what it found and
/// compared.
#[derive(Debug, Default, World)]
struct CountriesMade {
    flag: Option<Flag>,
    other_flag: Option<Flag>,
    regions: Vec<(String, String)>,
    country: Option<Result<Country, CountryError>>,
    other_country: Option<Country>,
    region: Option<Region>,
    same: Option<bool>,
    checked: usize,
}

impl CountriesMade {
    /// The country the scenario made.
    ///
    /// # Panics
    ///
    /// Where no country was made, or it was refused.
    fn country(&self) -> &Country {
        match self.country.as_ref().expect("no country was made") {
            Ok(country) => country,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }

    /// Makes the country named `name` with the flag and the regions the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no flag was made for it, or the domain panics on making it, which `Country::new` says
    /// never happens in practice.
    fn made(&self, name: &str) -> Result<Country, CountryError> {
        let flag = self.flag.as_ref().expect("no flag was made");
        let regions: Vec<(&str, &str)> = self
            .regions
            .iter()
            .map(|(code, name)| (code.as_str(), name.as_str()))
            .collect();
        Country::new(flag, name, &regions)
    }
}

/// A flag named `name`, with an image of its own.
///
/// # Panics
///
/// Where a flag cannot be named `name`.
fn a_flag(name: &str) -> Flag {
    Flag::new(name, "famfamfam/flags/image.png").expect("a flag")
}

/// Checks that the country's region at `position`, counting from 0, is coded `code`, and counts the
/// regions up to it as checked.
///
/// # Panics
///
/// Where there is no region at `position`, as `at` says, or it is coded otherwise, or, as `country`
/// says, no country was made or it was refused.
fn region_at(world: &mut CountriesMade, position: usize, code: &str) {
    assert_eq!(
        at(world.country().regions(), position, "region").code(),
        code
    );
    world.checked = position + 1;
}

/// Makes the flag `name` for the country.
///
/// # Panics
///
/// As `a_flag` does: where a flag cannot be named `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the flag {string}")]
fn the_flag(world: &mut CountriesMade, name: String) {
    world.flag = Some(a_flag(&name));
}

/// Makes the flag `name` for the other country.
///
/// # Panics
///
/// As `a_flag` does: where a flag cannot be named `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another flag {string}")]
fn another_flag(world: &mut CountriesMade, name: String) {
    world.other_flag = Some(a_flag(&name));
}

#[given(expr = "the region {string} called {string}")]
fn the_region_called(world: &mut CountriesMade, code: String, name: String) {
    world.regions.push((code, name));
}

/// Makes the other country named `name`, with no regions.
///
/// # Panics
///
/// Where no other flag was made, or the other country is refused, or the domain panics on making
/// it, which `Country::new` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the other country named {string}")]
fn the_other_country_named(world: &mut CountriesMade, name: String) {
    let flag = world.other_flag.as_ref().expect("no other flag was made");
    world.other_country = Some(Country::new(flag, &name, &[]).expect("a country"));
}

/// Makes the country named `name`.
///
/// # Panics
///
/// As `made` does: where no flag was made for it, or the domain panics on making it, which
/// `Country::new` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the country named {string}")]
#[when(expr = "the country named {string} is made")]
fn the_country_named_is_made(world: &mut CountriesMade, name: String) {
    world.country = Some(world.made(&name));
}

/// Compares the country with the other.
///
/// # Panics
///
/// Where there is no other country, or, as `country` says, no country was made or it was refused.
#[when("the countries are compared")]
fn the_countries_are_compared(world: &mut CountriesMade) {
    let other = world.other_country.as_ref().expect("no other country");
    world.same = Some(world.country() == other);
}

/// Finds the country's region coded `code`.
///
/// # Panics
///
/// Where the country has no region `code`, or, as `country` says, no country was made or it was
/// refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the region {string} is found")]
fn the_region_is_found(world: &mut CountriesMade, code: String) {
    let found = world.country().find_region(&code).cloned();
    world.region = Some(found.unwrap_or_else(|| panic!("there is no region {code}")));
}

/// Checks that the countries compared are the same country.
///
/// # Panics
///
/// Where they were not compared, or are different countries.
#[then("they are the same country")]
fn they_are_the_same_country(world: &mut CountriesMade) {
    assert_eq!(world.same, Some(true));
}

/// Checks that the countries compared are different countries.
///
/// # Panics
///
/// Where they were not compared, or are the same country.
#[then("they are different countries")]
fn they_are_different_countries(world: &mut CountriesMade) {
    assert_eq!(world.same, Some(false));
}

/// Checks that the country's code is `code`.
///
/// # Panics
///
/// Where it is another, or, as `country` says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country's code is {string}")]
fn the_countrys_code_is(world: &mut CountriesMade, code: String) {
    assert_eq!(world.country().code(), code);
}

/// Checks that the country's name is `name`.
///
/// # Panics
///
/// Where it is another, or, as `country` says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country's name is {string}")]
fn the_countrys_name_is(world: &mut CountriesMade, name: String) {
    assert_eq!(world.country().name(), name);
}

/// Checks that the country's flag is `name`.
///
/// # Panics
///
/// Where it is another, or, as `country` says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country's flag is {string}")]
fn the_countrys_flag_is(world: &mut CountriesMade, name: String) {
    assert_eq!(world.country().flag().name(), name);
}

/// Checks that the country has a region coded `code`.
///
/// # Panics
///
/// Where it has none, or, as `country` says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country has a region {string}")]
fn the_country_has_a_region(world: &mut CountriesMade, code: String) {
    assert!(
        world.country().find_region(&code).is_some(),
        "no region {code}"
    );
}

/// Checks that the country has no region coded `code`.
///
/// # Panics
///
/// Where it has one, or, as `country` says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country has no region {string}")]
fn the_country_has_no_region(world: &mut CountriesMade, code: String) {
    assert!(
        world.country().find_region(&code).is_none(),
        "a region {code}"
    );
}

/// Checks that the region found is named `name`.
///
/// # Panics
///
/// Where no region was found, or it is named otherwise.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the region's name is {string}")]
fn the_regions_name_is(world: &mut CountriesMade, name: String) {
    assert_eq!(
        world.region.as_ref().expect("no region was found").name(),
        name
    );
}

/// Checks that the country's first region is coded `code`.
///
/// # Panics
///
/// As `region_at` does: where there is no first region, or it is coded otherwise, or, as `country`
/// says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first region is {string}")]
fn the_first_region_is(world: &mut CountriesMade, code: String) {
    region_at(world, 0, &code);
}

/// Checks that the country's second region is coded `code`.
///
/// # Panics
///
/// As `region_at` does: where there is no second region, or it is coded otherwise, or, as `country`
/// says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second region is {string}")]
fn the_second_region_is(world: &mut CountriesMade, code: String) {
    region_at(world, 1, &code);
}

/// Checks that the country's third region is coded `code`.
///
/// # Panics
///
/// As `region_at` does: where there is no third region, or it is coded otherwise, or, as `country`
/// says, no country was made or it was refused.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the third region is {string}")]
fn the_third_region_is(world: &mut CountriesMade, code: String) {
    region_at(world, 2, &code);
}

/// Checks that the country has no regions after those checked.
///
/// # Panics
///
/// Where it has more, or, as `country` says, no country was made or it was refused.
#[then("there are no more regions")]
fn there_are_no_more_regions(world: &mut CountriesMade) {
    assert_eq!(world.country().regions().len(), world.checked);
}

/// Checks that making the country was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no country was made, or it was made, or it was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut CountriesMade, code: String) {
    match world.country.as_ref().expect("no country was made") {
        Ok(country) => panic!("it was made, as {country}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        CountriesMade::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/value_objects/country.feature"
            )),
    );
}
