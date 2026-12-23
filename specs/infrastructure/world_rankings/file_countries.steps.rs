//! The steps of `world_rankings/file_countries.feature`, carried out against the lists as the files
//! they are kept in are read. The lists a scenario gives are written as those files, and read as
//! the site reads them, so that what is read is what the files hold and not what the scenario
//! means. Not a harness of cargo's: cucumber reads the feature and calls them, and there are no
//! tests besides (AI.md section 1).
use std::collections::HashSet;

use croquetscores_application::ports::world_rankings::world_ranking_countries::WorldRankingCountries;
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::refused::Refused;
use croquetscores_infrastructure::world_rankings::file_countries::{
    FileWorldRankingCountries, WorldRankingCountryFiles,
};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Lists {
    ac_rows: Vec<String>,
    gc_rows: Vec<String>,
    named: Option<HashSet<String>>,
    refusal: Option<Refused>,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "an Association Croquet list that lists {string}")]
fn an_ac_list_that_lists(world: &mut Lists, country: String) {
    let number = world.ac_rows.len() + 1;
    world.ac_rows.push(format!("{number},{country},,,"));
}

#[given(expr = "an Association Croquet list of countries with the row {string}")]
fn an_ac_list_with_the_row(world: &mut Lists, row: String) {
    world.ac_rows.push(row);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a Golf Croquet event in {string}")]
fn a_gc_event_in(world: &mut Lists, letters: String) {
    let number = world.gc_rows.len() + 1;
    world
        .gc_rows
        .push(format!("{number},1,Event,{letters},41000,2,31,1,31,2012"));
}

#[given(expr = "a Golf Croquet list of events with the row {string}")]
fn a_gc_list_with_the_row(world: &mut Lists, row: String) {
    world.gc_rows.push(row);
}

/// Reads the lists the scenario wrote, as the site reads the files, and keeps the countries the
/// list of `which` sport names, or the refusal.
///
/// # Panics
///
/// Never in practice, as `FileWorldRankingCountries::parse` and `countries_of` say.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r"^the countries of the (Association Croquet|Golf Croquet) list are asked for$")]
fn the_countries_are_asked_for(world: &mut Lists, which: String) {
    let sport = if which == "Association Croquet" {
        WorldRankingSport::AssociationCroquet
    } else {
        WorldRankingSport::GolfCroquet
    };
    let (ac_countries, gc_events) = (world.ac_rows.join("\n"), world.gc_rows.join("\n"));
    match FileWorldRankingCountries::parse(WorldRankingCountryFiles {
        ac_countries: &ac_countries,
        gc_events: &gc_events,
    }) {
        Ok(read) => world.named = Some(read.countries_of(sport).clone()),
        Err(refused) => world.refusal = Some(refused),
    }
}

impl Lists {
    /// The countries the list was read to name.
    ///
    /// # Panics
    ///
    /// Where the list has not been read, or was refused.
    fn named(&self) -> &HashSet<String> {
        self.named
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was read: {:?}.", self.refusal))
    }
}

/// Checks the list read names the country `code`.
///
/// # Panics
///
/// Where the list has not been read, or was refused, or does not name `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the list names the country {string}")]
fn the_list_names(world: &mut Lists, code: String) {
    assert!(world.named().contains(&code), "Named {:?}.", world.named());
}

/// Checks the list read names no country.
///
/// # Panics
///
/// Where the list has not been read, or was refused, or names a country.
#[then(expr = "the list names no country")]
fn the_list_names_none(world: &mut Lists) {
    assert!(world.named().is_empty(), "Named {:?}.", world.named());
}

/// Checks the list read names `count` countries.
///
/// # Panics
///
/// Where the list has not been read, or was refused, or names another number of countries.
#[then(expr = "the list names {int} country")]
fn the_list_names_so_many(world: &mut Lists, count: usize) {
    assert_eq!(world.named().len(), count);
}

/// Checks reading the list was refused with `code`.
///
/// # Panics
///
/// Where reading the list was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "reading the list is refused with {string}")]
fn reading_is_refused(world: &mut Lists, code: String) {
    let refusal = world.refusal.as_ref().expect("It was not refused.");
    assert_eq!(refusal.code(), code);
}

/// What the runner carries out of these steps: `world_rankings/file_countries.feature`, on the
/// runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/world_rankings/file_countries.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition,
                // since a scenario that quietly did nothing would read as one that passed.
                let writer = Lists::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
