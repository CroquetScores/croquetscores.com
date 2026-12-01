// The steps of country.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/country.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::value_objects::country::{Country, CountryError};
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::region::Region;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Worlds {
    flag: Option<Flag>,
    other_flag: Option<Flag>,
    regions: Vec<(String, String)>,
    country: Option<Result<Country, CountryError>>,
    other_country: Option<Country>,
    region: Option<Region>,
    same: Option<bool>,
    checked: usize,
}

impl Worlds {
    fn country(&self) -> &Country {
        match self.country.as_ref().expect("no country was made") {
            Ok(country) => country,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }

    fn made(&self, flag: &Flag, name: &str) -> Result<Country, CountryError> {
        let regions: Vec<(&str, &str)> = self
            .regions
            .iter()
            .map(|(code, name)| (code.as_str(), name.as_str()))
            .collect();
        Country::from(flag, name, &regions)
    }
}

fn a_flag(name: &str) -> Flag {
    Flag::from(name, "famfamfam/flags/image.png").expect("a flag")
}

fn region_at(world: &mut Worlds, position: usize, code: &str) {
    let region = world
        .country()
        .regions()
        .get(position)
        .unwrap_or_else(|| panic!("there is no region {}", position + 1));
    assert_eq!(region.code(), code);
    world.checked = position + 1;
}

#[given(expr = "the flag {string}")]
fn the_flag(world: &mut Worlds, name: String) {
    world.flag = Some(a_flag(&name));
}

#[given(expr = "another flag {string}")]
fn another_flag(world: &mut Worlds, name: String) {
    world.other_flag = Some(a_flag(&name));
}

#[given(expr = "the region {string} called {string}")]
fn the_region_called(world: &mut Worlds, code: String, name: String) {
    world.regions.push((code, name));
}

#[given(expr = "the country named {string}")]
fn given_the_country_named(world: &mut Worlds, name: String) {
    let flag = world.flag.clone().expect("no flag was made");
    world.country = Some(world.made(&flag, &name));
}

#[given(expr = "the other country named {string}")]
fn the_other_country_named(world: &mut Worlds, name: String) {
    let flag = world.other_flag.clone().expect("no other flag was made");
    world.other_country = Some(Country::from(&flag, &name, &[]).expect("a country"));
}

#[when(expr = "the country named {string} is made")]
fn the_country_named_is_made(world: &mut Worlds, name: String) {
    let flag = world.flag.clone().expect("no flag was made");
    world.country = Some(world.made(&flag, &name));
}

#[when("the countries are compared")]
fn the_countries_are_compared(world: &mut Worlds) {
    let other = world.other_country.as_ref().expect("no other country");
    world.same = Some(world.country() == other);
}

#[when(expr = "the region {string} is found")]
fn the_region_is_found(world: &mut Worlds, code: String) {
    let found = world.country().find_region(&code).cloned();
    world.region = Some(found.unwrap_or_else(|| panic!("there is no region {code}")));
}

#[then("they are the same country")]
fn they_are_the_same_country(world: &mut Worlds) {
    assert_eq!(world.same, Some(true));
}

#[then("they are different countries")]
fn they_are_different_countries(world: &mut Worlds) {
    assert_eq!(world.same, Some(false));
}

#[then(expr = "the country's code is {string}")]
fn the_countrys_code_is(world: &mut Worlds, code: String) {
    assert_eq!(world.country().code(), code);
}

#[then(expr = "the country's name is {string}")]
fn the_countrys_name_is(world: &mut Worlds, name: String) {
    assert_eq!(world.country().name(), name);
}

#[then(expr = "the country's flag is {string}")]
fn the_countrys_flag_is(world: &mut Worlds, name: String) {
    assert_eq!(world.country().flag().name(), name);
}

#[then(expr = "the country has a region {string}")]
fn the_country_has_a_region(world: &mut Worlds, code: String) {
    assert!(
        world.country().find_region(&code).is_some(),
        "no region {code}"
    );
}

#[then(expr = "the country has no region {string}")]
fn the_country_has_no_region(world: &mut Worlds, code: String) {
    assert!(
        world.country().find_region(&code).is_none(),
        "a region {code}"
    );
}

#[then(expr = "the region's name is {string}")]
fn the_regions_name_is(world: &mut Worlds, name: String) {
    assert_eq!(
        world.region.as_ref().expect("no region was found").name(),
        name
    );
}

#[then(expr = "the first region is {string}")]
fn the_first_region_is(world: &mut Worlds, code: String) {
    region_at(world, 0, &code);
}

#[then(expr = "the second region is {string}")]
fn the_second_region_is(world: &mut Worlds, code: String) {
    region_at(world, 1, &code);
}

#[then(expr = "the third region is {string}")]
fn the_third_region_is(world: &mut Worlds, code: String) {
    region_at(world, 2, &code);
}

#[then("there are no more regions")]
fn there_are_no_more_regions(world: &mut Worlds) {
    assert_eq!(world.country().regions().len(), world.checked);
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.country.as_ref().expect("no country was made") {
        Ok(country) => panic!("it was made, as {country}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/country.feature"
    )));
}
