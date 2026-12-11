// The steps of free_slugs.feature, carried out against
// rust/crates/domain/src/tournaments/free_slugs.rs. Not a harness of cargo's:
// cucumber reads the feature and calls these, and there are no tests besides (AI.md
// section 1).
use std::str::FromStr;

use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::free_slugs::{first_free, slugs_for};
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Searching {
    slug: Option<Slug>,
    id: Option<ManagerNoteId>,
    taken: Vec<String>,
    found: Option<Slug>,
    listed: Vec<Slug>,
}

impl Searching {
    fn slug(&self) -> &Slug {
        self.slug.as_ref().expect("no slug was given")
    }

    fn id(&self) -> &ManagerNoteId {
        self.id.as_ref().expect("no id was given")
    }
}

#[given(expr = "the slug {string}")]
fn the_slug(world: &mut Searching, written: String) {
    world.slug = Some(Slug::from_str(&written).expect("a slug"));
}

#[given(expr = "the id {string}")]
fn the_id(world: &mut Searching, written: String) {
    world.id = Some(ManagerNoteId::from_str(&written).expect("an id of a manager note"));
}

#[given(expr = "{string} is taken")]
fn is_taken(world: &mut Searching, slug: String) {
    world.taken.push(slug);
}

// The first so many slugs numbered after the slug the scenario gave, written as the
// search writes them: a hyphen and the number in two digits.
#[given(expr = "the first {int} slugs numbered after it are taken")]
fn the_first_slugs_numbered_after_it_are_taken(world: &mut Searching, count: u32) {
    let slug = world.slug().to_string();
    for at in 1..=count {
        world.taken.push(format!("{slug}-{at:02}"));
    }
}

#[when("the first free slug is found")]
fn the_first_free_slug_is_found(world: &mut Searching) {
    world.found = Some(first_free(world.slug(), world.id(), &world.taken));
}

#[when("the slugs it may be found at are listed")]
fn the_slugs_it_may_be_found_at_are_listed(world: &mut Searching) {
    world.listed = slugs_for(world.slug(), world.id()).collect();
}

#[then(expr = "the slug found is {string}")]
fn the_slug_found_is(world: &mut Searching, slug: String) {
    assert_eq!(world.found.as_ref().map(Slug::as_str), Some(slug.as_str()));
}

#[then(expr = "there are {int} of them")]
fn there_are_of_them(world: &mut Searching, count: usize) {
    assert_eq!(world.listed.len(), count);
}

fn listed_at(world: &Searching, position: usize) -> &str {
    world
        .listed
        .get(position)
        .unwrap_or_else(|| panic!("there is no slug at {}", position + 1))
        .as_str()
}

#[then(expr = "the first is {string}")]
fn the_first_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, 0), slug);
}

#[then(expr = "the second is {string}")]
fn the_second_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, 1), slug);
}

#[then(expr = "the one before the last is {string}")]
fn the_one_before_the_last_is(world: &mut Searching, slug: String) {
    assert_eq!(listed_at(world, world.listed.len() - 2), slug);
}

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
