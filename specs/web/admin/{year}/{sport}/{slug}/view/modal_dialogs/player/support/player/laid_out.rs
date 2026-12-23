//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: laid out.

use crate::support::browsing::page_reads::{attached, read};
use crate::support::on_pages::modal_dialog::{dialog_of, opened, pattern_in_selector};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::{BoundingBox, Locator};

// Measured once it is on the page, since Playwright for Rust does not wait for it before it
// measures, as Playwright for JavaScript does.
pub(super) async fn box_of(found: &Locator, what: &str) -> Option<BoundingBox> {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
}

#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is no wider than the window$"
)]
async fn the_dialog_is_no_wider_than_the_window(world: &mut WebWorld) {
    opened(world).await;
    let drawn = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not laid out.");
    let width = world
        .page()
        .viewport_size()
        .map_or(0.0, |viewport| f64::from(viewport.width));
    assert!(
        drawn.x >= 0.0 && drawn.x + drawn.width <= width,
        "The dialog runs from {} to {} in a window {width} wide.",
        drawn.x,
        drawn.x + drawn.width
    );
}

#[then(expr = "{string} is above {string}")]
async fn is_above(world: &mut WebWorld, one: String, other: String) {
    opened(world).await;
    // A field by its label, or otherwise a button by its words.
    let box_of_words = async |words: &str| {
        let field = dialog_of(world).get_by_label(words, true);
        let fields = field
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
        if fields > 0 {
            box_of(&field, words).await
        } else {
            box_of(
                &dialog_of(world)
                    .locator(".dialog-buttons button")
                    .locator(format!(
                        "internal:has-text={}",
                        pattern_in_selector(&format!("^{words}$"))
                    )),
                words,
            )
            .await
        }
    };
    let first = box_of_words(&one).await;
    let second = box_of_words(&other).await;
    let (Some(first), Some(second)) = (first, second) else {
        panic!("One is not laid out.");
    };
    assert!(first.y + first.height <= second.y, "{one} is not above.");
}

#[then(expr = "the name of the player {string} has the focus")]
async fn the_name_of_the_player_has_the_focus(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let focused = read(
            world
                .page()
                .evaluate::<String>("document.activeElement?.textContent ?? ''", ())
                .await,
            "The page could not be asked",
        )?;
        if focused.trim() == name {
            Ok(())
        } else {
            Err(format!("{:?} has the focus.", focused.trim()))
        }
    })
    .await;
}
