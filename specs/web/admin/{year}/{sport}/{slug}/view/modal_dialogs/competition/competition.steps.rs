//! The competition dialog (`modal_dialogs/competition/`), open over a tournament's Competitions
//! tab. What it shares with the player dialog, being a modal dialog of the same kind, is said once
//! for both in `player.steps.rs`; these are what it adds: the kind, the places and rounds, and what
//! was kept.

// The parts, a module for each.
#[path = "support/competition/dialogs_over_it.rs"]
mod dialogs_over_it;
#[path = "support/competition/its_kind.rs"]
mod its_kind;
#[path = "support/competition/its_round_robin.rs"]
mod its_round_robin;
#[path = "support/competition/its_tie_break.rs"]
mod its_tie_break;
#[path = "support/competition/places_and_rounds.rs"]
mod places_and_rounds;
#[path = "support/competition/what_it_says.rs"]
mod what_it_says;
#[path = "support/competition/what_was_kept.rs"]
mod what_was_kept;

use cucumber::then;
use playwright_rs::Locator;

use crate::support::browsing::page_reads::{read, trimmed};
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "The dialog could not be read")
}

#[then(
    regex = r#"^the (?:competition|player|team player|test|score|carry forward) dialog does not ask for "([^"]*)"$"#
)]
async fn the_dialog_does_not_ask_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        match count_of(&field_of(world, &label)).await? {
            0 => Ok(()),
            _ => Err(format!("The dialog asks for {label}.")),
        }
    })
    .await;
}

// Which field comes after which, by the words each is labelled with, in the order the reader comes
// to them.
#[then(
    regex = r#"^the field after "([^"]*)" in the (?:player|team player|competition|test) dialog is "([^"]*)"$"#
)]
async fn the_field_after_in_the_dialog_is(world: &mut WebWorld, before: String, label: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        // A box to tick is a field too, and is read in the order it is met among the others.
        let labels = trimmed(read(
            dialog_of(world)
                .locator(".field-label, .field-tick")
                .all_text_contents()
                .await,
            "The fields could not be read",
        )?);
        // As JavaScript finds the one after a field that is not there: the first.
        let next = labels
            .iter()
            .position(|each| *each == before)
            .map_or(0, |at| at + 1);
        if labels.get(next) == Some(&label) {
            Ok(())
        } else {
            Err(format!("The fields are {labels:?}."))
        }
    })
    .await;
}

// Its kind ---------------------------------------------------------------------

// Its tie break ------------------------------------------------------------------

// Its places ----------------------------------------------------------------------

// Its rounds ----------------------------------------------------------------------

// What it says -----------------------------------------------------------------------

// What was kept ------------------------------------------------------------------
