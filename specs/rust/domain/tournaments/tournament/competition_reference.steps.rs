// The steps of competition_reference.feature, carried out against
// rust/crates/domain/src/tournaments/tournament/competition_reference.rs. Not a harness of cargo's: cucumber
// reads the feature and calls these, and there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionReference, CompetitionReferenceDetails, CompetitionReferenceError,
};
use cucumber::{World, given, then, when};

#[path = "../../support/unescape.rs"]
mod unescape;
use unescape::unescape;

// What a reference is when the scenario says nothing of one of the things it is made of: they are
// not what it is about.
const A_NAME: &str = "Block A";
const A_SLUG: &str = "block-a";
const AN_ORDER: f64 = 10_000.0;

#[derive(Debug, Default, World)]
struct References {
    reference: Option<CompetitionReference>,
    other: Option<CompetitionReference>,
    same: Option<bool>,
    // The slug the scenario says the next reference is to have.
    slug: Option<String>,
    // The order the scenario says it is to have.
    order: Option<f64>,
    refusal: Option<CompetitionReferenceError>,
}

// What a reference is made of, where the scenario says something of it.
#[derive(Default)]
struct Said {
    name: Option<String>,
    slug: Option<String>,
    order: Option<f64>,
    archived: Option<bool>,
}

fn make(id: CompetitionId, said: &Said) -> Result<CompetitionReference, CompetitionReferenceError> {
    CompetitionReference::from(
        id,
        &CompetitionReferenceDetails {
            name: said.name.as_deref().unwrap_or(A_NAME),
            slug: said.slug.as_deref().unwrap_or(A_SLUG),
            order: said.order.unwrap_or(AN_ORDER),
            archived: said.archived,
        },
    )
}

fn named(name: &str) -> Said {
    Said {
        name: Some(unescape(name)),
        ..Said::default()
    }
}

impl References {
    fn reference(&self) -> &CompetitionReference {
        self.reference
            .as_ref()
            .unwrap_or_else(|| panic!("no reference was made: {:?}", self.refusal))
    }

    fn try_to_make(&mut self, made: Result<CompetitionReference, CompetitionReferenceError>) {
        match made {
            Ok(reference) => self.reference = Some(reference),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }
}

#[given(expr = "a reference to a competition named {string}")]
fn a_reference_to_a_competition_named(world: &mut References, name: String) {
    world.reference = Some(make(CompetitionId::mint(), &named(&name)).expect("a reference"));
}

#[given(expr = "another reference with the same id to a competition named {string}")]
fn another_reference_with_the_same_id(world: &mut References, name: String) {
    let id = world.reference().id().clone();
    world.other = Some(make(id, &named(&name)).expect("a reference"));
}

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

#[when(expr = "a reference to a competition named {string} is made")]
fn a_reference_to_a_competition_named_is_made(world: &mut References, name: String) {
    let said = Said {
        slug: world.slug.clone(),
        order: world.order,
        ..named(&name)
    };
    let made = make(CompetitionId::mint(), &said);
    world.try_to_make(made);
}

#[when(expr = "a reference to a competition with the slug {string} is made")]
fn a_reference_to_a_competition_with_the_slug_is_made(world: &mut References, slug: String) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            slug: Some(slug),
            ..Said::default()
        },
    );
    world.try_to_make(made);
}

#[when(expr = "a reference to a competition with the order {float} is made")]
fn a_reference_to_a_competition_with_the_order_is_made(world: &mut References, order: f64) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            order: Some(order),
            ..Said::default()
        },
    );
    world.try_to_make(made);
}

#[when("a reference to an archived competition is made")]
fn a_reference_to_an_archived_competition_is_made(world: &mut References) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            archived: Some(true),
            ..Said::default()
        },
    );
    world.try_to_make(made);
}

#[when("a reference to a competition that is not archived is made")]
fn a_reference_to_a_competition_that_is_not_archived_is_made(world: &mut References) {
    let made = make(
        CompetitionId::mint(),
        &Said {
            archived: Some(false),
            ..Said::default()
        },
    );
    world.try_to_make(made);
}

#[when("a reference to a competition is made without saying whether it is archived")]
fn a_reference_is_made_without_saying_whether_it_is_archived(world: &mut References) {
    let made = make(CompetitionId::mint(), &Said::default());
    world.try_to_make(made);
}

#[when("the references are compared")]
fn the_references_are_compared(world: &mut References) {
    let other = world.other.as_ref().expect("no other reference was made");
    world.same = Some(world.reference() == other);
}

#[then(expr = "the reference's name is {string}")]
fn the_references_name_is(world: &mut References, name: String) {
    assert_eq!(world.reference().name().as_str(), unescape(&name));
}

#[then(expr = "the reference's slug is {string}")]
fn the_references_slug_is(world: &mut References, slug: String) {
    assert_eq!(world.reference().slug().as_str(), slug);
}

#[then(expr = "the reference's order is {int}")]
fn the_references_order_is(world: &mut References, order: i64) {
    assert_eq!(world.reference().order(), order);
}

#[then("the reference's competition is archived")]
fn the_references_competition_is_archived(world: &mut References) {
    assert!(world.reference().archived());
}

#[then("the reference's competition is not archived")]
fn the_references_competition_is_not_archived(world: &mut References) {
    assert!(!world.reference().archived());
}

#[then("they are the same reference")]
fn they_are_the_same_reference(world: &mut References) {
    assert_eq!(world.same, Some(true));
}

#[then("they are different references")]
fn they_are_different_references(world: &mut References) {
    assert_eq!(world.same, Some(false));
}

#[then("it is not refused")]
fn it_is_not_refused(world: &mut References) {
    assert_eq!(world.refusal, None);
}

#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut References, code: String) {
    let refusal = world.refusal.as_ref().expect("it was not refused");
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
