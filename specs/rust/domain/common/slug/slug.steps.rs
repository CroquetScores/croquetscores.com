// The steps of slug.feature, carried out against rust/crates/domain/src/slug.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and
// there are no tests besides (AI.md section 1).
use croquetscores_domain::slug::{Slug, SlugError};
use cucumber::{World, then, when};

#[derive(Debug, Default, World)]
struct Slugs {
    made: Option<Result<Slug, SlugError>>,
}

#[when(expr = "a slug is made from the name {string}")]
fn a_slug_is_made_from_the_name(world: &mut Slugs, name: String) {
    world.made = Some(Slug::from_name(&name));
}

#[when(expr = "a slug is read from {string}")]
fn a_slug_is_read_from(world: &mut Slugs, written: String) {
    world.made = Some(Slug::read(&written));
}

#[then(expr = "the slug is written {string}")]
fn the_slug_is_written(world: &mut Slugs, written: String) {
    match world.made.as_ref().expect("no slug was made or read") {
        Ok(slug) => assert_eq!(slug.as_str(), written),
        Err(refusal) => panic!("it was refused for breaking {}", refusal.code()),
    }
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Slugs, code: String) {
    match world.made.as_ref().expect("no slug was made or read") {
        Ok(slug) => panic!("a slug was made, {slug}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Slugs::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/common/slug"
    )));
}
