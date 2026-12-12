//! The steps of `tournament_filter.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_filter.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use std::str::FromStr;

use croquetscores_domain::tournaments::value_objects::countries::Countries;
use croquetscores_domain::tournaments::value_objects::country::Country;
use croquetscores_domain::tournaments::value_objects::tournament_filter::{
    Chosen, TournamentFilter, TournamentFilterError,
};
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{World, given, then, when};

/// What the scenario chose to filter tournaments by, and the filter made of it, or why it was
/// refused.
#[derive(Debug, Default, World)]
struct Worlds {
    website: Option<Website>,
    country: Option<Country>,
    region: Option<String>,
    sport: Option<String>,
    first_day: Option<String>,
    last_day: Option<String>,
    made: Option<Result<TournamentFilter, TournamentFilterError>>,
}

impl Worlds {
    /// The filter the scenario made.
    ///
    /// # Panics
    ///
    /// Where no filter was made, or it was refused.
    fn filter(&self) -> &TournamentFilter {
        match self.made.as_ref().expect("no filter was made") {
            Ok(filter) => filter,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }
}

/// Gives the website the tournaments are filtered on.
///
/// # Panics
///
/// Where `host` is not a website.
#[given(expr = "the website {string}")]
fn the_website(world: &mut Worlds, host: String) {
    world.website = Some(Website::from_str(&host).expect("a website"));
}

/// Chooses the country `code` to filter by.
///
/// # Panics
///
/// Where there is no country `code`, or the domain panics on finding the countries there are, which
/// `Countries::there_are` says is a fault in its tables.
#[given(expr = "the country {string}")]
fn the_country(world: &mut Worlds, code: String) {
    let found = Countries::there_are().find(&code).cloned();
    world.country = Some(found.unwrap_or_else(|| panic!("there is no country {code}")));
}

#[given(expr = "the region {string}")]
fn the_region(world: &mut Worlds, code: String) {
    world.region = Some(code);
}

#[given(expr = "the sport {string}")]
fn the_sport(world: &mut Worlds, code: String) {
    world.sport = Some(code);
}

#[given(expr = "the first day {string}")]
fn the_first_day(world: &mut Worlds, day: String) {
    world.first_day = Some(day);
}

#[given(expr = "the last day {string}")]
fn the_last_day(world: &mut Worlds, day: String) {
    world.last_day = Some(day);
}

#[when("the filter is made")]
fn the_filter_is_made(world: &mut Worlds) {
    // A website is the one that offers croquet unless the scenario names another.
    let website = world
        .website
        .unwrap_or_else(|| Website::from_str("croquetscores.com").expect("a website"));
    let chosen = Chosen {
        country: world.country.as_ref(),
        region: world.region.as_deref(),
        sport: world.sport.as_deref(),
        first_day: world.first_day.as_deref(),
        last_day: world.last_day.as_deref(),
    };
    world.made = Some(TournamentFilter::new(website, &chosen));
}

/// Checks that the filter made filters by the country `code`.
///
/// # Panics
///
/// Where it filters by no country or by another, or no filter was made, or it was refused.
#[then(expr = "it filters by the country {string}")]
fn it_filters_by_the_country(world: &mut Worlds, code: String) {
    assert_eq!(
        world.filter().country().map(Country::code),
        Some(code.as_str())
    );
}

/// Checks that the filter made filters by no country.
///
/// # Panics
///
/// Where it filters by a country, or no filter was made, or it was refused.
#[then("it filters by no country")]
fn it_filters_by_no_country(world: &mut Worlds) {
    assert!(world.filter().country().is_none());
}

/// Checks that the filter made filters by the region `code`.
///
/// # Panics
///
/// Where it filters by no region or by another, or no filter was made, or it was refused.
#[then(expr = "it filters by the region {string}")]
fn it_filters_by_the_region(world: &mut Worlds, code: String) {
    assert_eq!(
        world.filter().region().map(|region| region.code()),
        Some(code.as_str())
    );
}

/// Checks that the filter made filters by no region.
///
/// # Panics
///
/// Where it filters by a region, or no filter was made, or it was refused.
#[then("it filters by no region")]
fn it_filters_by_no_region(world: &mut Worlds) {
    assert!(world.filter().region().is_none());
}

/// Checks that the filter made filters by the sport `code`.
///
/// # Panics
///
/// Where it filters by no sport or by another, or no filter was made, or it was refused.
#[then(expr = "it filters by the sport {string}")]
fn it_filters_by_the_sport(world: &mut Worlds, code: String) {
    assert_eq!(
        world.filter().sport().map(|sport| sport.code()),
        Some(code.as_str())
    );
}

/// Checks that the filter made filters by no sport.
///
/// # Panics
///
/// Where it filters by a sport, or no filter was made, or it was refused.
#[then("it filters by no sport")]
fn it_filters_by_no_sport(world: &mut Worlds) {
    assert!(world.filter().sport().is_none());
}

/// Checks that the filter made filters by the first day `day`.
///
/// # Panics
///
/// Where it filters by no first day or by another, or no filter was made, or it was refused.
#[then(expr = "it filters by the first day {string}")]
fn it_filters_by_the_first_day(world: &mut Worlds, day: String) {
    assert_eq!(world.filter().first_day(), Some(day.as_str()));
}

/// Checks that the filter made filters by no first day.
///
/// # Panics
///
/// Where it filters by a first day, or no filter was made, or it was refused.
#[then("it filters by no first day")]
fn it_filters_by_no_first_day(world: &mut Worlds) {
    assert!(world.filter().first_day().is_none());
}

/// Checks that the filter made filters by the last day `day`.
///
/// # Panics
///
/// Where it filters by no last day or by another, or no filter was made, or it was refused.
#[then(expr = "it filters by the last day {string}")]
fn it_filters_by_the_last_day(world: &mut Worlds, day: String) {
    assert_eq!(world.filter().last_day(), Some(day.as_str()));
}

/// Checks that the filter made filters by no last day.
///
/// # Panics
///
/// Where it filters by a last day, or no filter was made, or it was refused.
#[then("it filters by no last day")]
fn it_filters_by_no_last_day(world: &mut Worlds) {
    assert!(world.filter().last_day().is_none());
}

/// Checks that the filter was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no filter was made, it was not refused, or it was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no filter was made") {
        Ok(_) => panic!("it was made"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tournament_filter.feature"
    )));
}
