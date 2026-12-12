//! The steps of `tournament_address.feature`, carried out against
//! `rust/crates/domain/src/tournaments/value_objects/tournament_address.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
use std::str::FromStr;

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_address::{
    TournamentAddress, TournamentAddressError,
};
use cucumber::{World, given, then, when};

type Made = Result<TournamentAddress, TournamentAddressError>;

/// The parts the scenario gave, the tournament address made of them or read, and what it was
/// compared with; and the moment a tournament starts, with the year of its address.
#[derive(Debug, Default, World)]
struct Worlds {
    year: Option<f64>,
    sport: Option<String>,
    slug: Option<String>,
    made: Option<Made>,
    other: Option<Made>,
    same: Option<bool>,
    starts: Option<ReadOnlyDate>,
    year_of: Option<i64>,
}

impl Worlds {
    /// The tournament address the scenario made or read.
    ///
    /// # Panics
    ///
    /// Where no tournament address was made, or it was refused.
    fn address(&self) -> &TournamentAddress {
        match self.made.as_ref().expect("no tournament address was made") {
            Ok(address) => address,
            Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
        }
    }
}

#[given(expr = "the year {float}")]
fn the_year(world: &mut Worlds, year: f64) {
    world.year = Some(year);
}

#[given(expr = "the sport {string}")]
#[when(expr = "the sport {string}")]
fn the_sport(world: &mut Worlds, code: String) {
    world.sport = Some(code);
}

#[given(expr = "the slug {string}")]
#[when(expr = "the slug {string}")]
fn the_slug(world: &mut Worlds, slug: String) {
    world.slug = Some(slug);
}

#[given(expr = "the tournament address {string}")]
#[when(expr = "a tournament address is read from {string}")]
fn a_tournament_address_is_read_from(world: &mut Worlds, written: String) {
    world.made = Some(TournamentAddress::from_str(&written));
}

/// Makes a tournament address of the year, sport and slug the scenario gave.
///
/// # Panics
///
/// Where the scenario gave no year or no sport, or, where the sport is one there is, no slug.
#[when("a tournament address is made from them")]
fn a_tournament_address_is_made_from_them(world: &mut Worlds) {
    let year = world.year.expect("no year was given");
    let made = (|| {
        let sport = Sport::from_str(world.sport.as_deref().expect("no sport was given"))
            .map_err(TournamentAddressError::Sport)?;
        let slug = Slug::from_str(world.slug.as_deref().expect("no slug was given"))
            .map_err(TournamentAddressError::Slug)?;
        TournamentAddress::new(year, sport, slug).map_err(TournamentAddressError::Address)
    })();
    world.made = Some(made);
}

/// Reads the tournament address `written` and compares the one made with it.
///
/// # Panics
///
/// Where no tournament address was made, or it was refused.
#[when(expr = "it is compared with the tournament address {string}")]
fn it_is_compared_with(world: &mut Worlds, written: String) {
    let other = TournamentAddress::from_str(&written);
    world.same = Some(Some(world.address()) == other.as_ref().ok());
    world.other = Some(other);
}

/// Checks how the tournament address made is written.
///
/// # Panics
///
/// Where the tournament address is not written `written`, or no tournament address was made, or it
/// was refused.
#[then(expr = "the tournament address is written {string}")]
fn the_tournament_address_is_written(world: &mut Worlds, written: String) {
    assert_eq!(world.address().to_string(), written);
}

/// Checks the year of the tournament address made.
///
/// # Panics
///
/// Where the tournament address's year is not `year`, or no tournament address was made, or it was
/// refused.
#[then(expr = "the tournament address's year is {int}")]
fn the_tournament_addresss_year_is(world: &mut Worlds, year: u16) {
    assert_eq!(world.address().year(), year);
}

/// Checks the sport of the tournament address made.
///
/// # Panics
///
/// Where the tournament address's sport is not `code`, or no tournament address was made, or it was
/// refused.
#[then(expr = "the tournament address's sport is {string}")]
fn the_tournament_addresss_sport_is(world: &mut Worlds, code: String) {
    assert_eq!(world.address().sport().code(), code);
}

/// Checks the slug of the tournament address made.
///
/// # Panics
///
/// Where the tournament address's slug is not `slug`, or no tournament address was made, or it was
/// refused.
#[then(expr = "the tournament address's slug is {string}")]
fn the_tournament_addresss_slug_is(world: &mut Worlds, slug: String) {
    assert_eq!(world.address().slug().as_str(), slug);
}

/// Checks that the tournament address made is the one it was compared with.
///
/// # Panics
///
/// Where they are different tournament addresses, or the one compared with was refused, or nothing
/// was compared.
#[then("they are the same tournament address")]
fn they_are_the_same(world: &mut Worlds) {
    assert_eq!(world.same, Some(true));
}

/// Checks that the tournament address made is not the one it was compared with.
///
/// # Panics
///
/// Where they are the same tournament address, or nothing was compared.
#[then("they are different tournament addresses")]
fn they_are_different(world: &mut Worlds) {
    assert_eq!(world.same, Some(false));
}

/// Gives the moment a tournament starts.
///
/// # Panics
///
/// Where `count` is too far from the start of 1970 to be a moment a date can hold.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Worlds, count: i64) {
    world.starts = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

/// Finds the year of the address of a tournament starting at the moment given.
///
/// # Panics
///
/// Where the scenario gave no moment.
#[when("the year of the address of a tournament starting then is found")]
fn the_year_of_the_address_is_found(world: &mut Worlds) {
    let starts = world.starts.expect("no moment was given");
    world.year_of = Some(TournamentAddress::year_of(starts));
}

/// Checks the year found.
///
/// # Panics
///
/// Where the year found is not `year`, or no year was found.
#[then(expr = "the year is {int}")]
fn the_year_is(world: &mut Worlds, year: i64) {
    assert_eq!(world.year_of, Some(year));
}

/// Checks that the tournament address was made.
///
/// # Panics
///
/// Where no tournament address was made, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Worlds) {
    let _ = world.address();
}

/// Checks that the tournament address was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where no tournament address was made, it was not refused, or it was refused for breaking another
/// rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Worlds, code: String) {
    match world.made.as_ref().expect("no tournament address was made") {
        Ok(address) => panic!("it was made, as {address}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Worlds::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/value_objects/tournament_address.feature"
    )));
}
