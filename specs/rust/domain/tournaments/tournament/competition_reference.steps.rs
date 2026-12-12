//! The steps of `competition_reference.feature`, carried out against
//! `rust/crates/domain/src/tournaments/tournament/competition_reference.rs`. Not a harness of
//! cargo's: cucumber reads the feature and calls these, and there are no tests besides (`AI.md`
//! section 1).
#![warn(clippy::pedantic)]
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionReference, CompetitionReferenceDetails, CompetitionReferenceError,
};
use cucumber::{World, given, then, when};

#[path = "../../support/made_or_refused.rs"]
#[allow(
    dead_code,
    reason = "a reference is made and never changed, so nothing here asks what it was before"
)]
mod made_or_refused;
#[path = "../../support/unescape.rs"]
mod unescape;
use made_or_refused::{Called, MadeOrRefused};
use unescape::unescape;

// What a reference is when the scenario says nothing of one of the things it is made of: they are
// not what it is about.
const A_NAME: &str = "Block A";
const A_SLUG: &str = "block-a";
const AN_ORDER: f64 = 10_000.0;

/// The reference made or what it was refused for, the other it is compared with and whether they
/// are the same, and what the scenario says the next reference is to have.
#[derive(Debug, Default, World)]
struct References {
    reference: MadeOrRefused<CompetitionReference, CompetitionReferenceError>,
    other: Option<CompetitionReference>,
    same: Option<bool>,
    /// The slug the scenario says the next reference is to have.
    slug: Option<String>,
    /// The order the scenario says it is to have.
    order: Option<f64>,
}

impl Called for CompetitionReference {
    const CALLED: &'static str = "reference";
}

/// What a reference is made of, where the scenario says something of it.
#[derive(Default)]
struct Said {
    name: Option<String>,
    slug: Option<String>,
    order: Option<f64>,
    archived: Option<bool>,
}

/// Makes a reference to the competition `id`, of what the scenario said and, for the rest, of a
/// name, slug and order it is not about.
///
/// # Panics
///
/// Where the domain panics on making it, which `CompetitionReference::new` says never happens in
/// practice.
fn make(id: CompetitionId, said: &Said) -> Result<CompetitionReference, CompetitionReferenceError> {
    CompetitionReference::new(
        id,
        &CompetitionReferenceDetails {
            name: said.name.as_deref().unwrap_or(A_NAME),
            slug: said.slug.as_deref().unwrap_or(A_SLUG),
            order: said.order.unwrap_or(AN_ORDER),
            archived: said.archived,
        },
    )
}

/// What a reference is made of where the scenario names it `name` and says nothing more.
///
/// # Panics
///
/// Where `name` has a backslash in it that a scenario cannot write, as `unescape` says.
fn named(name: &str) -> Said {
    Said {
        name: Some(unescape(name)),
        ..Said::default()
    }
}

/// Makes a reference to a competition named `name`, to be compared.
///
/// # Panics
///
/// Where the reference is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says, or the domain panics on making it, which
/// `make` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a reference to a competition named {string}")]
fn a_reference_to_a_competition_named(world: &mut References, name: String) {
    world
        .reference
        .keep(make(CompetitionId::mint(), &named(&name)).expect("a reference"));
}

/// Makes another reference to the same competition, named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the first reference has not been made, or this one is refused, or what the feature wrote
/// for the name has a backslash in it that a scenario cannot write, as `unescape` says, or the
/// domain panics on making it, which `make` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another reference with the same id to a competition named {string}")]
fn another_reference_with_the_same_id(world: &mut References, name: String) {
    let id = world.reference.made().id().clone();
    world.other = Some(make(id, &named(&name)).expect("a reference"));
}

/// Makes another reference to another competition named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the reference is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says, or the domain panics on making it, which
/// `make` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another reference to a competition named {string}")]
fn another_reference_to_a_competition_named(world: &mut References, name: String) {
    world.other = Some(make(CompetitionId::mint(), &named(&name)).expect("a reference"));
}

#[given(expr = "the order {float}")]
fn the_order(world: &mut References, order: f64) {
    world.order = Some(order);
}

#[given(expr = "the slug {string}")]
fn the_slug(world: &mut References, slug: String) {
    world.slug = Some(slug);
}

/// Makes a reference to a competition named `name`, with the slug and order the scenario gave,
/// keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where what the feature wrote for the name has a backslash in it that a scenario cannot write, as
/// `unescape` says, or the domain panics on making it, which `make` says never happens in practice.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a reference to a competition named {string} is made")]
fn a_reference_to_a_competition_named_is_made(world: &mut References, name: String) {
    let said = Said {
        slug: world.slug.clone(),
        order: world.order,
        ..named(&name)
    };
    let made = make(CompetitionId::mint(), &said);
    world.reference.try_to_make(made);
}

/// Makes a reference with the slug `slug`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making it, which `make` says never happens in practice.
#[when(expr = "a reference to a competition with the slug {string} is made")]
fn a_reference_to_a_competition_with_the_slug_is_made(world: &mut References, slug: String) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            slug: Some(slug),
            ..Said::default()
        },
    );
    world.reference.try_to_make(made);
}

/// Makes a reference with the order `order`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making it, which `make` says never happens in practice.
#[when(expr = "a reference to a competition with the order {float} is made")]
fn a_reference_to_a_competition_with_the_order_is_made(world: &mut References, order: f64) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            order: Some(order),
            ..Said::default()
        },
    );
    world.reference.try_to_make(made);
}

/// Makes a reference to an archived competition.
///
/// # Panics
///
/// Where the domain panics on making it, which `make` says never happens in practice.
#[when("a reference to an archived competition is made")]
fn a_reference_to_an_archived_competition_is_made(world: &mut References) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            archived: Some(true),
            ..Said::default()
        },
    );
    world.reference.try_to_make(made);
}

/// Makes a reference to a competition that is not archived.
///
/// # Panics
///
/// Where the domain panics on making it, which `make` says never happens in practice.
#[when("a reference to a competition that is not archived is made")]
fn a_reference_to_a_competition_that_is_not_archived_is_made(world: &mut References) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            archived: Some(false),
            ..Said::default()
        },
    );
    world.reference.try_to_make(made);
}

/// Makes a reference without saying whether its competition is archived.
///
/// # Panics
///
/// Where the domain panics on making it, which `make` says never happens in practice.
#[when("a reference to a competition is made without saying whether it is archived")]
fn a_reference_is_made_without_saying_whether_it_is_archived(world: &mut References) {
    let made = make(CompetitionId::mint(), &Said::default());
    world.reference.try_to_make(made);
}

/// Compares the two references.
///
/// # Panics
///
/// Where either reference has not been made.
#[when("the references are compared")]
fn the_references_are_compared(world: &mut References) {
    let other = world.other.as_ref().expect("no other reference was made");
    world.same = Some(world.reference.made() == other);
}

/// Checks the reference's name is `name`.
///
/// # Panics
///
/// Where it has some other name, or no reference has been made, or what the feature wrote for the
/// name has a backslash in it that a scenario cannot write, as `unescape` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reference's name is {string}")]
fn the_references_name_is(world: &mut References, name: String) {
    assert_eq!(world.reference.made().name().as_str(), unescape(&name));
}

/// Checks the reference's slug is `slug`.
///
/// # Panics
///
/// Where it has some other slug, or no reference has been made.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reference's slug is {string}")]
fn the_references_slug_is(world: &mut References, slug: String) {
    assert_eq!(world.reference.made().slug().as_str(), slug);
}

/// Checks the reference's order is `order`.
///
/// # Panics
///
/// Where it has some other order, or no reference has been made.
#[then(expr = "the reference's order is {int}")]
fn the_references_order_is(world: &mut References, order: i64) {
    assert_eq!(world.reference.made().order(), order);
}

/// Checks the reference's competition is archived.
///
/// # Panics
///
/// Where it is not, or no reference has been made.
#[then("the reference's competition is archived")]
fn the_references_competition_is_archived(world: &mut References) {
    assert!(world.reference.made().archived());
}

/// Checks the reference's competition is not archived.
///
/// # Panics
///
/// Where it is, or no reference has been made.
#[then("the reference's competition is not archived")]
fn the_references_competition_is_not_archived(world: &mut References) {
    assert!(!world.reference.made().archived());
}

/// Checks the two references compared are the same.
///
/// # Panics
///
/// Where they are different, or they have not been compared.
#[then("they are the same reference")]
fn they_are_the_same_reference(world: &mut References) {
    assert_eq!(world.same, Some(true));
}

/// Checks the two references compared are different.
///
/// # Panics
///
/// Where they are the same, or they have not been compared.
#[then("they are different references")]
fn they_are_different_references(world: &mut References) {
    assert_eq!(world.same, Some(false));
}

/// Checks the reference was not refused.
///
/// # Panics
///
/// Where it was.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut References) {
    assert_eq!(world.reference.refusal(), None);
}

/// Checks the reference was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused for breaking another rule.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut References, code: String) {
    let refusal = world.reference.refusal().expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        References::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/tournament/competition_reference.feature"
            )),
    );
}
