// The steps of countries.feature, carried out against
// rust/crates/domain/src/tournaments/value_objects/countries.rs. Not a harness of cargo's: cucumber reads the feature
// and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::value_objects::countries::{Countries, CountriesError};
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::flags::Flags;
use croquetscores_domain::tournaments::value_objects::region::Region;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Worlds {
    names: Vec<(String, String)>,
    // Each region as a list of its own, so that regions given for one country in more than
    // one list are what two regions named for one country always are.
    regions: Vec<(String, Vec<(String, String)>)>,
    countries: Option<Result<Countries, CountriesError>>,
    country: Option<Country>,
    region: Option<Region>,
    countries_checked: usize,
    regions_checked: usize,
}

impl Worlds {
    fn countries(&self) -> &Countries {
        match self.countries.as_ref().expect("no countries were made") {
            Ok(countries) => countries,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }

    fn country(&self) -> &Country {
        self.country.as_ref().expect("no country was found")
    }
}

fn country_at(world: &mut Worlds, position: usize, code: &str) {
    let countries = world.countries().all();
    let country = countries
        .get(position)
        .unwrap_or_else(|| panic!("there is no country {}", position + 1));
    assert_eq!(country.code(), code);
    world.countries_checked = position + 1;
}

fn region_at(world: &mut Worlds, position: usize, code: &str) {
    let region = world
        .country()
        .regions()
        .get(position)
        .unwrap_or_else(|| panic!("there is no region {}", position + 1));
    assert_eq!(region.code(), code);
    world.regions_checked = position + 1;
}

#[given(expr = "the name {string} for {string}")]
fn the_name_for(world: &mut Worlds, name: String, code: String) {
    world.names.push((code, name));
}

#[given(expr = "the region {string} called {string} in {string}")]
fn the_region_called_in(world: &mut Worlds, code: String, name: String, country: String) {
    world.regions.push((country, vec![(code, name)]));
}

#[given("the countries there are")]
fn the_countries_there_are(world: &mut Worlds) {
    world.countries = Some(Ok(Countries::there_are().clone()));
}

#[when("the countries are made")]
fn the_countries_are_made(world: &mut Worlds) {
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
    world.countries = Some(Countries::from(Flags::there_are(), &names, &regions));
}

#[when(expr = "the country {string} is found")]
#[then(expr = "the country {string} is found")]
fn the_country_is_found(world: &mut Worlds, code: String) {
    let found = world.countries().find(&code).cloned();
    world.country = Some(found.unwrap_or_else(|| panic!("there is no country {code}")));
}

#[when(expr = "the region {string} is found")]
#[then(expr = "the region {string} is found")]
fn the_region_is_found(world: &mut Worlds, code: String) {
    let found = world.country().find_region(&code).cloned();
    world.region = Some(found.unwrap_or_else(|| panic!("there is no region {code}")));
}

#[then(expr = "there is a country {string}")]
fn there_is_a_country(world: &mut Worlds, code: String) {
    assert!(
        world.countries().find(&code).is_some(),
        "there is no country {code}"
    );
}

#[then(expr = "there is no country {string}")]
fn there_is_no_country(world: &mut Worlds, code: String) {
    assert!(
        world.countries().find(&code).is_none(),
        "there is a country {code}"
    );
}

#[then(expr = "the first country is {string}")]
fn the_first_country_is(world: &mut Worlds, code: String) {
    country_at(world, 0, &code);
}

#[then(expr = "the second country is {string}")]
fn the_second_country_is(world: &mut Worlds, code: String) {
    country_at(world, 1, &code);
}

#[then(expr = "the third country is {string}")]
fn the_third_country_is(world: &mut Worlds, code: String) {
    country_at(world, 2, &code);
}

#[then("there are no more countries")]
fn there_are_no_more_countries(world: &mut Worlds) {
    assert_eq!(world.countries().all().len(), world.countries_checked);
}

#[then("every flag there is is one of them")]
fn every_flag_there_is_is_one_of_them(world: &mut Worlds) {
    let countries = world.countries();
    let without: Vec<&str> = Flags::there_are()
        .all()
        .into_iter()
        .map(|flag| flag.name())
        .filter(|name| countries.find(name).is_none())
        .collect();
    assert!(
        without.is_empty(),
        "these flags are no country's: {without:?}"
    );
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

#[then(expr = "the country has one region named {string}")]
fn the_country_has_one_region_named(world: &mut Worlds, name: String) {
    let count = world
        .country()
        .regions()
        .iter()
        .filter(|region| region.name() == name)
        .count();
    assert_eq!(count, 1);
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

#[then("there are no more regions")]
fn there_are_no_more_regions(world: &mut Worlds) {
    assert_eq!(world.country().regions().len(), world.regions_checked);
}

#[then("every one of them has at least one region")]
fn every_one_of_them_has_at_least_one_region(world: &mut Worlds) {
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

// The lines of a doc string, each with the indent it was written under taken off.
fn lines_of(step: &cucumber::gherkin::Step) -> Vec<String> {
    step.docstring
        .as_ref()
        .expect("a doc string")
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

#[then("the countries come in this order")]
fn the_countries_come_in_this_order(world: &mut Worlds, step: &cucumber::gherkin::Step) {
    let found: Vec<String> = world
        .countries()
        .all()
        .iter()
        .map(|country| country.code().to_owned())
        .collect();
    assert_eq!(found, lines_of(step));
}

#[then("the regions of each country come in this order")]
fn the_regions_of_each_country_come_in_this_order(
    world: &mut Worlds,
    step: &cucumber::gherkin::Step,
) {
    let countries = world.countries();
    let found: Vec<String> = lines_of(step)
        .iter()
        .map(|line| {
            let code = line.split(':').next().expect("a country");
            let country = countries.find(code).expect("a country there is");
            let regions: Vec<&str> = country
                .regions()
                .iter()
                .map(|region| region.code())
                .collect();
            format!("{code}: {}", regions.join(", "))
        })
        .collect();
    assert_eq!(found, lines_of(step));
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.countries.as_ref().expect("no countries were made") {
        Ok(_) => panic!("they were made"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value-objects/countries.feature"
    )));
}
