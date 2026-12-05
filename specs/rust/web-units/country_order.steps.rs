// The steps of country_order.feature, carried out against rust/crates/web/src/country_order.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
// besides (AI.md section 1).
use croquetscores_domain::text::by_name_in;
use croquetscores_web::country_order::{CountryToChoose, in_country_groups};
use cucumber::{World, given, then, when};

#[derive(Debug, Clone)]
struct Country {
    code: String,
    name: String,
}

impl CountryToChoose for Country {
    fn code(&self) -> &str {
        &self.code
    }

    fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Default, World)]
struct Countries {
    to_order: Vec<Country>,
    groups: Option<Vec<Vec<Country>>>,
}

impl Countries {
    fn groups(&self) -> &[Vec<Country>] {
        self.groups
            .as_deref()
            .expect("The countries were not put in groups.")
    }

    fn group(&self, place: &str) -> Option<&Vec<Country>> {
        self.groups().get(ordinal(place))
    }
}

// Where "first" is in a list, counted from nought as a list is.
fn ordinal(place: &str) -> usize {
    ["first", "second", "third", "fourth", "fifth", "sixth"]
        .iter()
        .position(|word| *word == place)
        .unwrap_or_else(|| panic!("\"{place}\" is not a place these steps know."))
}

#[given(expr = "the country {string} named {string}")]
fn the_country_named(world: &mut Countries, code: String, name: String) {
    world.to_order.push(Country { code, name });
}

#[when(expr = "the countries are put in groups for {string}")]
fn the_countries_are_put_in_groups_for(world: &mut Countries, language: String) {
    // The order of the language is the domain's to give, and the groups are made with it, as a
    // page makes them with the order of its reader's language.
    let by_name = by_name_in(&language).expect("The language is one names can be put in order in.");
    world.groups = Some(in_country_groups(world.to_order.clone(), by_name));
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth) country of the (first|second|third) group is "(.*)"$"#
)]
fn the_country_of_the_group_is(world: &mut Countries, place: String, group: String, name: String) {
    let found = world
        .group(&group)
        .and_then(|countries| countries.get(ordinal(&place)))
        .map(|country| country.name.as_str());
    assert_eq!(found, Some(name.as_str()));
}

#[then(regex = r"^the (first|second|third) group has (\d+) countr(?:y|ies)$")]
fn the_group_has_countries(world: &mut Countries, group: String, count: usize) {
    assert_eq!(world.group(&group).map(Vec::len), Some(count));
}

#[then(regex = r"^there (?:is|are) (\d+) groups?$")]
fn there_are_groups(world: &mut Countries, count: usize) {
    assert_eq!(world.groups().len(), count);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed.
    futures::executor::block_on(
        Countries::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/web-units/country_order.feature"
            )),
    );
}
