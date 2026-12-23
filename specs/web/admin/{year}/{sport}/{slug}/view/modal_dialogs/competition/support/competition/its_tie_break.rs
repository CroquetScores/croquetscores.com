//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: its
//! tie break.

use crate::support::browsing::page_reads::{read, trimmed};
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{SelectOption, WaitForOptions, WaitForState};

fn tie_break_of(world: &WebWorld) -> Locator {
    field_of(world, "Tie Breaks")
}

async fn tie_breaks_offered(world: &WebWorld) -> Vec<String> {
    trimmed(
        tie_break_of(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The tie breaks could not be read: {failure}")),
    )
}

#[given(expr = "the tie break {string} is chosen")]
#[when(expr = "the tie break {string} is chosen")]
async fn the_tie_break_is_chosen(world: &mut WebWorld, tie_break: String) {
    tie_break_of(world)
        .select_option(SelectOption::Label(tie_break.clone()), None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The tie break {tie_break} could not be chosen: {failure}")
        });
}

#[then(expr = "the tie break {string} is offered")]
async fn the_tie_break_is_offered(world: &mut WebWorld, tie_break: String) {
    opened(world).await;
    let offered = tie_breaks_offered(world).await;
    assert!(offered.contains(&tie_break), "{tie_break} is not offered.");
}

// Found by its place and not by its words, which are in another language where a scenario is
// about the words.
#[when("the box for Advantage is ticked")]
async fn the_box_for_advantage_is_ticked(world: &mut WebWorld) {
    dialog_of(world)
        .locator("#field-advantage")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The box for Advantage could not be ticked: {failure}"));
}

#[then(expr = "the tie break {string} is not offered")]
async fn the_tie_break_is_not_offered(world: &mut WebWorld, tie_break: String) {
    opened(world).await;
    let offered = tie_breaks_offered(world).await;
    assert!(!offered.contains(&tie_break), "{tie_break} is offered.");
}

#[then(expr = "the tie break chosen is {string}")]
async fn the_tie_break_chosen_is(world: &mut WebWorld, tie_break: String) {
    let world = &*world;
    eventually(world, || async {
        let select = tie_break_of(world);
        read(
            select
                .wait_for(
                    WaitForOptions::builder()
                        .state(WaitForState::Attached)
                        .timeout(500.0)
                        .build(),
                )
                .await,
            "The tie breaks are not on the page",
        )?;
        let chosen: String = read(
            select
                .evaluate(
                    "(select) => select.selectedOptions[0]?.textContent ?? ''",
                    (),
                )
                .await,
            "The tie break could not be read",
        )?;
        if chosen.trim() == tie_break {
            Ok(())
        } else {
            Err(format!("The tie break chosen is {chosen:?}."))
        }
    })
    .await;
}
