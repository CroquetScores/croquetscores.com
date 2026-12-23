//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: its
//! kind.

use crate::support::browsing::page_reads::{attached, read};
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};

#[given(expr = "the kind {string} is chosen")]
#[when(expr = "the kind {string} is chosen")]
async fn the_kind_is_chosen(world: &mut WebWorld, kind: String) {
    field_of(world, &kind)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be chosen: {failure}"));
}

#[given("the kind of competition is chosen to be a knockout")]
#[when("the kind of competition is chosen to be a knockout")]
async fn the_kind_of_competition_is_chosen_to_be_a_knockout(world: &mut WebWorld) {
    dialog_of(world)
        .locator("#field-kind-knockout")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("A knockout could not be chosen: {failure}"));
}

#[then(expr = "the kind {string} is offered")]
async fn the_kind_is_offered(world: &mut WebWorld, kind: String) {
    opened(world).await;
    let kind_of_field = field_of(world, &kind)
        .get_attribute("type")
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be read: {failure}"));
    assert_eq!(
        kind_of_field.as_deref(),
        Some("radio"),
        "{kind} is not offered as a kind."
    );
}

#[then(expr = "the kind chosen is {string}")]
async fn the_kind_chosen_is(world: &mut WebWorld, kind: String) {
    let world = &*world;
    eventually(world, || async {
        if read(
            field_of(world, &kind).is_checked().await,
            "The kind could not be read",
        )? {
            Ok(())
        } else {
            Err(format!("The kind {kind} is not chosen."))
        }
    })
    .await;
}

// Pressed by its words as much as by its button, so the whole of what can be pressed is measured:
// the label the button is in.
#[then(expr = "the kind {string} is at least {int} pixels tall")]
async fn the_kind_is_at_least_pixels_tall(world: &mut WebWorld, kind: String, pixels: u32) {
    opened(world).await;
    // The label the kind's button is in, measured once it is on the page, since Playwright for
    // Rust does not wait for it before it measures, as Playwright for JavaScript does.
    let label = field_of(world, &kind).locator("xpath=..");
    attached(&label).await;
    let drawn = label
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be measured: {failure}"))
        .expect("It is not laid out.");
    assert!(
        drawn.height >= f64::from(pixels),
        "It is {} pixels tall.",
        drawn.height
    );
}
