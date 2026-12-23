//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: its flag.

use crate::support::browsing::page_reads::{attached, read, trimmed};
use crate::support::on_pages::modal_dialog::{dialog_of, pattern_in_selector};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{SelectOption, WaitForOptions, WaitForState};

fn flag_list(world: &WebWorld) -> Locator {
    dialog_of(world).locator("#field-flag")
}

// The flags are asked for once the dialog is open, so they are waited on: every flag there is,
// which takes a moment to arrive.
async fn flags_offered(world: &WebWorld) -> Vec<String> {
    flag_list(world)
        .locator("option")
        .nth(1)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(10_000.0)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("No flags arrived: {failure}"));
    trimmed(
        flag_list(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The flags could not be read: {failure}")),
    )
}

#[given(expr = "the flag {string} is chosen")]
#[when(expr = "the flag {string} is chosen")]
async fn the_flag_is_chosen(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    flag_list(world)
        .select_option(SelectOption::Label(flag.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("The flag {flag} could not be chosen: {failure}"));
}

#[given("none is chosen for the flag")]
#[when("none is chosen for the flag")]
async fn none_is_chosen_for_the_flag(world: &mut WebWorld) {
    flags_offered(world).await;
    flag_list(world)
        .select_option(SelectOption::Value(String::new()), None)
        .await
        .unwrap_or_else(|failure| panic!("No flag could be chosen: {failure}"));
}

#[then("no flag is chosen")]
async fn no_flag_is_chosen(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            flag_list(world).input_value(None).await,
            "The flag could not be read",
        )?;
        if chosen.is_empty() {
            Ok(())
        } else {
            Err(format!("The flag {chosen} is chosen."))
        }
    })
    .await;
}

#[then(expr = "the flag chosen is {string}")]
async fn the_flag_chosen_is(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            flag_list(world)
                .locator("option:checked")
                .inner_text()
                .await,
            "The flag could not be read",
        )?;
        if chosen.trim() == flag {
            Ok(())
        } else {
            Err(format!("The flag chosen is {chosen:?}."))
        }
    })
    .await;
}

#[then("the first flag offered is none")]
async fn the_first_flag_offered_is_none(world: &mut WebWorld) {
    flags_offered(world).await;
    let value = flag_list(world)
        .locator("option")
        .first()
        .get_attribute("value")
        .await
        .unwrap_or_else(|failure| panic!("The first flag could not be read: {failure}"));
    assert_eq!(
        value.as_deref(),
        Some(""),
        "The first flag offered is not none."
    );
}

#[then(expr = "the flag {string} is offered")]
async fn the_flag_is_offered(world: &mut WebWorld, flag: String) {
    assert!(
        flags_offered(world).await.contains(&flag),
        "{flag} is not offered."
    );
}

#[then(expr = "the flag {string} is offered before the flag {string}")]
async fn the_flag_is_offered_before_the_flag(world: &mut WebWorld, one: String, other: String) {
    let flags = flags_offered(world).await;
    let one_at = flags
        .iter()
        .position(|each| *each == one)
        .unwrap_or_else(|| panic!("{one} is not offered."));
    let other_at = flags
        .iter()
        .position(|each| *each == other)
        .unwrap_or_else(|| panic!("{other} is not offered."));
    assert!(one_at < other_at, "{one} is offered after {other}.");
}

#[then(expr = "the list of flags has {int} lines drawn in it")]
async fn the_list_of_flags_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    flags_offered(world).await;
    let drawn = flag_list(world)
        .locator("hr")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The flags could not be read: {failure}"));
    assert_eq!(
        drawn, count,
        "The list of flags has {drawn} lines drawn in it."
    );
}

// A line is drawn after a flag when the next thing in the list is one. The flag is read as a
// pattern, and not escaped.
#[then(expr = "a line is drawn in the list of flags after {string}")]
async fn a_line_is_drawn_in_the_list_of_flags_after(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    let option = flag_list(world).locator("option").locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{flag}$"))
    ));
    attached(&option).await;
    let next: Option<String> = option
        .evaluate("(option) => option.nextElementSibling?.tagName ?? null", ())
        .await
        .unwrap_or_else(|failure| panic!("The flag {flag} could not be asked: {failure}"));
    assert_eq!(
        next.as_deref(),
        Some("HR"),
        "No line is drawn after {flag}."
    );
}
