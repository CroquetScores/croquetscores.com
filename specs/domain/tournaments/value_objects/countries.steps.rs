//! The steps of `countries.feature`, carried out against
//! `src/crates/domain/src/tournaments/value_objects/countries.rs`. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::value_objects::countries::{Countries, CountriesError};
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::flags::Flags;
use croquetscores_domain::tournaments::value_objects::region::Region;
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

#[path = "../../support/in_order.rs"]
mod in_order;
use in_order::at;

/// The names, the regions and the codes once given that the scenario gave, the countries made of
/// them, what it found, and how many it has checked in order.
#[derive(Debug, Default, World)]
struct CountryLists {
    names: Vec<(String, String)>,
    /// Each region as a list of its own, so that regions given for one country in more than
    /// one list are what two regions named for one country always are.
    regions: Vec<(String, Vec<(String, String)>)>,
    /// Each code once given as a list of its own, as each region is.
    once_given: Vec<(String, Vec<(String, String)>)>,
    countries: Option<Result<Countries, CountriesError>>,
    country: Option<Country>,
    region: Option<Region>,
    countries_checked: usize,
    regions_checked: usize,
}

impl CountryLists {
    /// The countries the scenario made.
    ///
    /// # Panics
    ///
    /// Where no countries were made, or they were refused.
    fn countries(&self) -> &Countries {
        match self.countries.as_ref().expect("no countries were made") {
            Ok(countries) => countries,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }

    /// The country the scenario found.
    ///
    /// # Panics
    ///
    /// Where no country was found.
    fn country(&self) -> &Country {
        self.country.as_ref().expect("no country was found")
    }
}

/// Checks that the country at `position`, counting from 0, is coded `code`, and counts the
/// countries up to it as checked.
///
/// # Panics
///
/// Where there is no country at `position`, as `at` says, or it is coded otherwise, or, as
/// `countries` says, no countries were made or they were refused.
fn country_at(world: &mut CountryLists, position: usize, code: &str) {
    assert_eq!(
        at(&world.countries().all(), position, "country").code(),
        code
    );
    world.countries_checked = position + 1;
}

/// Checks that the found country's region at `position`, counting from 0, is coded `code`, and
/// counts the regions up to it as checked.
///
/// # Panics
///
/// Where there is no region at `position`, as `at` says, or it is coded otherwise, or, as `country`
/// says, no country was found.
fn region_at(world: &mut CountryLists, position: usize, code: &str) {
    assert_eq!(
        at(world.country().regions(), position, "region").code(),
        code
    );
    world.regions_checked = position + 1;
}

#[given(expr = "the name {string} for {string}")]
fn the_name_for(world: &mut CountryLists, name: String, code: String) {
    world.names.push((code, name));
}

#[given(expr = "the region {string} called {string} in {string}")]
fn the_region_called_in(world: &mut CountryLists, code: String, name: String, country: String) {
    world.regions.push((country, vec![(code, name)]));
}

// A list of its own for each code, as each region is given one, so that what is asked of two
// given for one country is asked by what makes the countries and not by the step.
#[given(expr = "the code {string} once given in {string} for the region {string}")]
fn the_code_once_given_in_for_the_region(
    world: &mut CountryLists,
    code: String,
    country: String,
    region: String,
) {
    world.once_given.push((country, vec![(code, region)]));
}

/// Takes the countries there are.
///
/// # Panics
///
/// Where the domain panics on making them, which `Countries::there_are` says is a fault in its
/// tables of names and regions or in its list of images.
#[given("the countries there are")]
fn the_countries_there_are(world: &mut CountryLists) {
    world.countries = Some(Ok(Countries::there_are().clone()));
}

/// Makes the countries of the names, the regions and the codes once given that the scenario gave,
/// with the flags there are.
///
/// # Panics
///
/// Where the domain panics on making the flags there are, which `Flags::there_are` says is a fault
/// in its list of images, or the domain panics on making the countries, which `Countries::new` says
/// never happens in practice.
#[when("the countries are made")]
fn the_countries_are_made(world: &mut CountryLists) {
    let names: Vec<(&str, &str)> = world
        .names
        .iter()
        .map(|(code, name)| (code.as_str(), name.as_str()))
        .collect();
    let lists: Vec<Vec<(&str, &str)>> = world
        .regions
        .iter()
        .map(|(_, list)| list.iter().map(|(c, n)| (c.as_str(), n.as_str())).collect())
        .collect();
    let regions: Vec<(&str, &[(&str, &str)])> = world
        .regions
        .iter()
        .zip(&lists)
        .map(|((country, _), list)| (country.as_str(), list.as_slice()))
        .collect();
    let once_lists: Vec<Vec<(&str, &str)>> = world
        .once_given
        .iter()
        .map(|(_, list)| list.iter().map(|(c, r)| (c.as_str(), r.as_str())).collect())
        .collect();
    let once_given: Vec<(&str, &[(&str, &str)])> = world
        .once_given
        .iter()
        .zip(&once_lists)
        .map(|((country, _), list)| (country.as_str(), list.as_slice()))
        .collect();
    world.countries = Some(Countries::new(
        Flags::there_are(),
        &names,
        &regions,
        &once_given,
    ));
}

/// Finds the country coded `code`.
///
/// # Panics
///
/// Where there is no country `code`, or, as `countries` says, no countries were made or they were
/// refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the country {string} is found")]
#[then(expr = "the country {string} is found")]
fn the_country_is_found(world: &mut CountryLists, code: String) {
    let found = world.countries().find(&code).cloned();
    world.country = Some(found.unwrap_or_else(|| panic!("there is no country {code}")));
}

/// Finds the found country's region coded `code`.
///
/// # Panics
///
/// Where the country has no region `code`, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the region {string} is found")]
#[then(expr = "the region {string} is found")]
fn the_region_is_found(world: &mut CountryLists, code: String) {
    let found = world.country().find_region(&code).cloned();
    world.region = Some(found.unwrap_or_else(|| panic!("there is no region {code}")));
}

/// Checks that there is a country coded `code`.
///
/// # Panics
///
/// Where there is none, or, as `countries` says, no countries were made or they were refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is a country {string}")]
fn there_is_a_country(world: &mut CountryLists, code: String) {
    assert!(
        world.countries().find(&code).is_some(),
        "there is no country {code}"
    );
}

/// Checks that there is no country coded `code`.
///
/// # Panics
///
/// Where there is one, or, as `countries` says, no countries were made or they were refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is no country {string}")]
fn there_is_no_country(world: &mut CountryLists, code: String) {
    assert!(
        world.countries().find(&code).is_none(),
        "there is a country {code}"
    );
}

/// Checks that the first country is coded `code`.
///
/// # Panics
///
/// As `country_at` does: where there is no first country, or it is coded otherwise, or, as
/// `countries` says, no countries were made or they were refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first country is {string}")]
fn the_first_country_is(world: &mut CountryLists, code: String) {
    country_at(world, 0, &code);
}

/// Checks that the second country is coded `code`.
///
/// # Panics
///
/// As `country_at` does: where there is no second country, or it is coded otherwise, or, as
/// `countries` says, no countries were made or they were refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second country is {string}")]
fn the_second_country_is(world: &mut CountryLists, code: String) {
    country_at(world, 1, &code);
}

/// Checks that the third country is coded `code`.
///
/// # Panics
///
/// As `country_at` does: where there is no third country, or it is coded otherwise, or, as
/// `countries` says, no countries were made or they were refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the third country is {string}")]
fn the_third_country_is(world: &mut CountryLists, code: String) {
    country_at(world, 2, &code);
}

/// Checks that there are no countries after those checked.
///
/// # Panics
///
/// Where there are more, or, as `countries` says, no countries were made or they were refused.
#[then("there are no more countries")]
fn there_are_no_more_countries(world: &mut CountryLists) {
    assert_eq!(world.countries().all().len(), world.countries_checked);
}

/// Checks that every flag there is is a country's.
///
/// # Panics
///
/// Where a flag is no country's, or the domain panics on making the flags there are, which
/// `Flags::there_are` says is a fault in its list of images, or, as `countries` says, no countries
/// were made or they were refused.
#[then("every flag there is is one of them")]
fn every_flag_there_is_is_one_of_them(world: &mut CountryLists) {
    let countries = world.countries();
    let without: Vec<&str> = Flags::there_are()
        .all()
        .into_iter()
        .map(Flag::name)
        .filter(|name| countries.find(name).is_none())
        .collect();
    assert!(
        without.is_empty(),
        "these flags are no country's: {without:?}"
    );
}

/// Checks that the found country's name is `name`.
///
/// # Panics
///
/// Where it is another, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country's name is {string}")]
fn the_countrys_name_is(world: &mut CountryLists, name: String) {
    assert_eq!(world.country().name(), name);
}

/// Checks that the found country's flag is `name`.
///
/// # Panics
///
/// Where it is another, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country's flag is {string}")]
fn the_countrys_flag_is(world: &mut CountryLists, name: String) {
    assert_eq!(world.country().flag().name(), name);
}

/// Checks that the found country has a region coded `code`.
///
/// # Panics
///
/// Where it has none, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country has a region {string}")]
fn the_country_has_a_region(world: &mut CountryLists, code: String) {
    assert!(
        world.country().find_region(&code).is_some(),
        "no region {code}"
    );
}

/// Checks that the found country has exactly one region named `name`.
///
/// # Panics
///
/// Where it has none or more than one, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country has one region named {string}")]
fn the_country_has_one_region_named(world: &mut CountryLists, name: String) {
    let count = world
        .country()
        .regions()
        .iter()
        .filter(|region| region.name() == name)
        .count();
    assert_eq!(count, 1);
}

/// Checks that the region found is named `name`.
///
/// # Panics
///
/// Where no region was found, or it is named otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the region's name is {string}")]
fn the_regions_name_is(world: &mut CountryLists, name: String) {
    assert_eq!(
        world.region.as_ref().expect("no region was found").name(),
        name
    );
}

/// Checks that the region found is coded `code`.
///
/// # Panics
///
/// Where no region was found, or it is coded otherwise.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the region's code is {string}")]
fn the_regions_code_is(world: &mut CountryLists, code: String) {
    assert_eq!(
        world.region.as_ref().expect("no region was found").code(),
        code
    );
}

/// Checks that the found country has no region named `name` among those it is divided into.
///
/// # Panics
///
/// Where it has one, or, as `country` says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country has no region named {string}")]
fn the_country_has_no_region_named(world: &mut CountryLists, name: String) {
    assert!(
        world
            .country()
            .regions()
            .iter()
            .all(|region| region.name() != name),
        "it has a region named {name}"
    );
}

/// Checks that the found country's first region is coded `code`.
///
/// # Panics
///
/// As `region_at` does: where there is no first region, or it is coded otherwise, or, as `country`
/// says, no country was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first region is {string}")]
fn the_first_region_is(world: &mut CountryLists, code: String) {
    region_at(world, 0, &code);
}

/// Checks that the found country has no regions after those checked.
///
/// # Panics
///
/// Where it has more, or, as `country` says, no country was found.
#[then("there are no more regions")]
fn there_are_no_more_regions(world: &mut CountryLists) {
    assert_eq!(world.country().regions().len(), world.regions_checked);
}

/// Checks that every country has at least one region.
///
/// # Panics
///
/// Where a country has none, or, as `countries` says, no countries were made or they were refused.
#[then("every one of them has at least one region")]
fn every_one_of_them_has_at_least_one_region(world: &mut CountryLists) {
    let without: Vec<&str> = world
        .countries()
        .all()
        .into_iter()
        .filter(|country| country.regions().is_empty())
        .map(Country::code)
        .collect();
    assert!(
        without.is_empty(),
        "these countries have no region: {without:?}"
    );
}

/// The lines of a doc string, each with the indent it was written under taken off, and the empty
/// ones left out.
///
/// # Panics
///
/// Where `step` has no doc string.
fn lines_of(step: &Step) -> Vec<String> {
    step.docstring
        .as_ref()
        .expect("a doc string")
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

/// Checks that the countries come in the order of the doc string's lines, one code to a line.
///
/// # Panics
///
/// Where they come in another, or the step has no doc string, or, as `countries` says, no countries
/// were made or they were refused.
#[then("the countries come in this order")]
fn the_countries_come_in_this_order(world: &mut CountryLists, step: &Step) {
    let found: Vec<String> = world
        .countries()
        .all()
        .iter()
        .map(|country| country.code().to_owned())
        .collect();
    assert_eq!(found, lines_of(step));
}

/// Checks that the regions of each country named in the doc string come in the order its line
/// gives, as the country's code, a colon and its regions' codes.
///
/// # Panics
///
/// Where they come in another, or a line names no country there is, or the step has no doc string,
/// or, as `countries` says, no countries were made or they were refused.
#[then("the regions of each country come in this order")]
fn the_regions_of_each_country_come_in_this_order(world: &mut CountryLists, step: &Step) {
    let countries = world.countries();
    let found: Vec<String> = lines_of(step)
        .iter()
        .map(|line| {
            let code = line.split_once(':').map_or(line.as_str(), |(code, _)| code);
            let country = countries.find(code).expect("a country there is");
            let regions: Vec<&str> = country.regions().iter().map(Region::code).collect();
            format!("{code}: {}", regions.join(", "))
        })
        .collect();
    assert_eq!(found, lines_of(step));
}

/// Checks that making the countries was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no countries were made, or they were made, or they were refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut CountryLists, code: String) {
    match world.countries.as_ref().expect("no countries were made") {
        Ok(_) => panic!("they were made"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        CountryLists::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/domain/tournaments/value_objects/countries.feature"
            )),
    );
}
