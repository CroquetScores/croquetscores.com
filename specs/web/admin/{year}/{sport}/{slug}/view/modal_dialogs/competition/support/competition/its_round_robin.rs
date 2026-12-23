//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: the
//! rounds a block is played in.

use crate::support::browsing::page_reads::{read, trimmed};
use crate::support::on_pages::modal_dialog::{field_of, opened};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{SelectOption, WaitForOptions, WaitForState};

fn rounds_of(world: &WebWorld) -> Locator {
    field_of(world, "Rounds")
}

// Those a reader can choose: the one that stands for a block of more rounds than are offered is
// hidden from them.
async fn rounds_offered(world: &WebWorld) -> Vec<String> {
    trimmed(
        rounds_of(world)
            .locator("option:not([hidden])")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The rounds could not be read: {failure}")),
    )
}

// The words of the rounds chosen, which are none where nothing offered is.
async fn rounds_chosen(world: &WebWorld) -> Result<String, String> {
    let select = rounds_of(world);
    read(
        select
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(500.0)
                    .build(),
            )
            .await,
        "The rounds are not on the page",
    )?;
    let chosen: String = read(
        select
            .evaluate(
                "(select) => select.selectedOptions[0]?.textContent ?? ''",
                (),
            )
            .await,
        "The rounds could not be read",
    )?;
    Ok(chosen.trim().to_owned())
}

async fn the_rounds_come_to_be(world: &WebWorld, wanted: &str) {
    eventually(world, || async {
        let chosen = rounds_chosen(world).await?;
        if chosen == wanted {
            Ok(())
        } else {
            Err(format!("The rounds chosen are {chosen:?}."))
        }
    })
    .await;
}

#[given(expr = "the rounds {string} are chosen")]
#[when(expr = "the rounds {string} are chosen")]
async fn the_rounds_are_chosen(world: &mut WebWorld, rounds: String) {
    rounds_of(world)
        .select_option(SelectOption::Label(rounds.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("The rounds {rounds} could not be chosen: {failure}"));
}

#[then(expr = "the rounds chosen are {string}")]
async fn the_rounds_chosen_are(world: &mut WebWorld, rounds: String) {
    the_rounds_come_to_be(world, &rounds).await;
}

#[then("no rounds are chosen")]
async fn no_rounds_are_chosen(world: &mut WebWorld) {
    the_rounds_come_to_be(world, "").await;
}

#[then(expr = "choice {int} of the rounds is {string}")]
async fn choice_of_the_rounds_is(world: &mut WebWorld, place: usize, rounds: String) {
    opened(world).await;
    let offered = rounds_offered(world).await;
    assert_eq!(
        offered.get(place - 1),
        Some(&rounds),
        "The rounds offered are {offered:?}."
    );
}

#[then(expr = "{int} choices of rounds are offered")]
async fn choices_of_rounds_are_offered(world: &mut WebWorld, count: usize) {
    opened(world).await;
    let offered = rounds_offered(world).await;
    assert_eq!(offered.len(), count, "The rounds offered are {offered:?}.");
}
