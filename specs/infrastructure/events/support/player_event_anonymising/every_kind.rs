//! The steps of `player_event_anonymising.feature`, in `player_event_anonymising.steps.rs`: every kind
//! of event accounted for, rewritten or said to hold no player's name.

use croquetscores_domain::events::Kind;
use croquetscores_infrastructure::events::player_event_anonymising::{
    REWRITTEN, WRITING_REWRITTEN,
};
use cucumber::{given, then, when};

use super::{A_KIND, Anonymising, HOLDING_NO_PLAYER_NAME, field_of};

#[given(expr = "a kind of tournament event the site knows")]
pub(super) fn a_kind(world: &mut Anonymising) {
    world.known = vec![A_KIND.to_owned()];
    world.a_kind = Some(A_KIND.to_owned());
}

#[given(expr = "every kind of tournament event the site knows")]
pub(super) fn every_kind(world: &mut Anonymising) {
    world.known = Kind::ALL
        .iter()
        .map(|kind| kind.name())
        // Neither account events nor the record of an anonymising, which keeps the request that
        // names the person on purpose (`player_event_anonymising.feature`).
        .filter(|name| {
            !name.starts_with("account-")
                && *name != Kind::PlayersAnonymised.name()
                && *name != Kind::WritingAnonymised.name()
        })
        .map(str::to_owned)
        .collect();
    world.rewritten = REWRITTEN
        .iter()
        .map(|(kind, _)| *kind)
        .chain(WRITING_REWRITTEN.iter().map(|(kind, _)| *kind))
        .map(str::to_owned)
        .collect();
    world.holding_nothing = HOLDING_NO_PLAYER_NAME
        .iter()
        .map(|kind| (*kind).to_owned())
        .collect();
}

#[given(expr = "anonymising does not rewrite it")]
fn not_rewritten(world: &mut Anonymising) {
    assert!(
        !world
            .rewritten
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "anonymising rewrites it")]
pub(super) fn rewritten(world: &mut Anonymising) {
    let kind = world.a_kind.clone().expect("a kind");
    world.rewritten.push(kind);
}

#[given(expr = "it is not said to hold no player's name")]
fn not_said(world: &mut Anonymising) {
    assert!(
        !world
            .holding_nothing
            .contains(world.a_kind.as_ref().expect("a kind"))
    );
}

#[given(expr = "it is said to hold no player's name")]
pub(super) fn said(world: &mut Anonymising) {
    let kind = world.a_kind.clone().expect("a kind");
    world.holding_nothing.push(kind);
}

#[when(expr = "the kinds of tournament event are checked")]
pub(super) fn checked(world: &mut Anonymising) {
    world.not_accounted_for = Some(
        world
            .known
            .iter()
            .filter(|kind| !world.rewritten.contains(kind) && !world.holding_nothing.contains(kind))
            .cloned()
            .collect(),
    );
}

#[then(expr = "the kind is named as not accounted for")]
fn the_kind_named(world: &mut Anonymising) {
    assert_eq!(world.not_accounted_for, Some(vec![A_KIND.to_owned()]));
}

#[then(expr = "nothing is named as not accounted for")]
fn nothing_named(world: &mut Anonymising) {
    assert_eq!(
        world.not_accounted_for,
        Some(Vec::new()),
        "A kind of tournament event is neither rewritten by anonymising nor said to hold no player's name. Add it with its fields to REWRITTEN in player_event_anonymising.rs if it holds a player's name, slug or world ranking name, and to HOLDING_NO_PLAYER_NAME here if not."
    );
}

#[when(expr = "the fields anonymising rewrites are listed")]
fn fields_listed(world: &mut Anonymising) {
    world.fields = Some(
        REWRITTEN
            .iter()
            .flat_map(|(kind, fields)| {
                fields
                    .iter()
                    .map(|field| ((*kind).to_owned(), (*field).to_owned()))
            })
            .chain(WRITING_REWRITTEN.iter().flat_map(|(kind, fields)| {
                fields
                    .iter()
                    .map(|field| ((*kind).to_owned(), (*field).to_owned()))
            }))
            .collect(),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (name|slug|world ranking name|text|title|description) of "([^"]*)" is among them$"#
)]
fn among_them(world: &mut Anonymising, field: String, kind: String) {
    let fields = world.fields.as_ref().expect("the fields were listed");
    let wanted = (kind, field_of(&field).to_owned());
    assert!(
        fields.contains(&wanted),
        "{wanted:?} is not among {fields:?}"
    );
}
