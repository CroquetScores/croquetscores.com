//! The steps of `free_slugs.feature`, carried out against
//! `rust/crates/domain/src/tournaments/free_slugs.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::free_slugs::{first_free, slugs_for};
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use cucumber::{World, given, then, when};

/// The slug and the id of a manager note being searched for, the slugs taken, and what was found
/// and listed.
#[derive(Debug, Default, World)]
struct Searching {
    slug: Option<Slug>,
    id: Option<ManagerNoteId>,
    taken: Vec<String>,
    found: Option<Slug>,
    listed: Vec<Slug>,
}

impl Searching {
    /// The slug the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no slug has been given.
    fn slug(&self) -> &Slug {
        self.slug.as_ref().expect("no slug was given")
    }

    /// The id of a manager note the scenario gave.
    ///
    /// # Panics
    ///
    /// Where no id has been given.
    fn id(&self) -> &ManagerNoteId {
        self.id.as_ref().expect("no id was given")
    }
}

/// Gives the slug `written` to search from.
///
/// # Panics
///
/// Where `written` cannot be read as a slug.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the slug {string}")]
fn the_slug(world: &mut Searching, written: String) {
    world.slug = Some(Slug::from_str(&written).expect("a slug"));
}

/// Gives the id `written` of a manager note to search for.
///
/// # Panics
///
/// Where `written` cannot be read as the id of a manager note.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the id {string}")]
fn the_id(world: &mut Searching, written: String) {
    world.id = Some(ManagerNoteId::from_str(&written).expect("an id of a manager note"));
}

#[given(expr = "{string} is taken")]
fn is_taken(world: &mut Searching, slug: String) {
    world.taken.push(slug);
}

/// The first so many slugs numbered after the slug the scenario gave, written as the search writes
/// them: a hyphen and the number in two digits.
///
/// # Panics
///
/// Where no slug has been given.
#[given(expr = "the first {int} slugs numbered after it are taken")]
fn the_first_slugs_numbered_after_it_are_taken(world: &mut Searching, count: u32) {
    let slug = world.slug().to_string();
    for at in 1..=count {
        world.taken.push(format!("{slug}-{at:02}"));
    }
}

/// Finds the first slug that is not taken.
///
/// # Panics
///
/// Where no slug has been given, or no id has been given, or the domain panics on finding it, which
/// `first_free` says never happens in practice.
#[when("the first free slug is found")]
fn the_first_free_slug_is_found(world: &mut Searching) {
    world.found = Some(first_free(world.slug(), world.id(), &world.taken));
}

/// Lists the slugs the manager note may be found at.
///
/// # Panics
///
/// Where no slug has been given, or no id has been given, or the domain panics on listing them,
/// which `slugs_for` says never happens in practice.
#[when("the slugs it may be found at are listed")]
fn the_slugs_it_may_be_found_at_are_listed(world: &mut Searching) {
    world.listed = slugs_for(world.slug(), world.id()).collect();
}

/// Checks the slug found is `slug`.
///
/// # Panics
///
/// Where some other slug was found, or none has been.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the slug found is {string}")]
fn the_slug_found_is(world: &mut Searching, slug: String) {
    assert_eq!(world.found.as_ref().map(Slug::as_str), Some(slug.as_str()));
}

/// Checks `count` slugs were listed.
///
/// # Panics
///
/// Where some other number were.
#[then(expr = "there are {int} of them")]
fn there_are_of_them(world: &mut Searching, count: usize) {
    assert_eq!(world.listed.len(), count);
}

/// The slug listed at `position`, counting from nought.
///
/// # Panics
///
/// Where no slug was listed there.
fn listed_at(world: &Searching, position: usize) -> &str {
    world
        .listed
        .get(position)
        .unwrap_or_else(|| panic!("there is no slug at {}", position + 1))
        .as_str()
}

/// Checks the first slug listed is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or no slug was listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first is {string}")]
fn the_first_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, 0), slug);
}

/// Checks the second slug listed is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or fewer than two were listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second is {string}")]
fn the_second_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, 1), slug);
}

/// Checks the slug listed before the last is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or fewer than two were listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the one before the last is {string}")]
fn the_one_before_the_last_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, world.listed.len() - 2), slug);
}

/// Checks the last slug listed is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or no slug was listed.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last is {string}")]
fn the_last_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, world.listed.len() - 1), slug);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Searching::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/free_slugs.feature"
            )),
    );
}
