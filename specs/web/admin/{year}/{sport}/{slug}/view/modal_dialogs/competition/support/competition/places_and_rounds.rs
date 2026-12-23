//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: its
//! places and its rounds.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::{read, trimmed};
use crate::support::on_pages::modal_dialog::{dialog_of, field_of};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::SelectOption;
use playwright_rs::{AriaRole, Locator};

use super::count_of;

pub(super) fn places_of(world: &WebWorld) -> Locator {
    field_of(world, "Places")
}

async fn places_offered(world: &WebWorld) -> Vec<String> {
    trimmed(
        places_of(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The places could not be read: {failure}")),
    )
}

#[given(expr = "{int} places are chosen")]
#[when(expr = "{int} places are chosen")]
async fn places_are_chosen(world: &mut WebWorld, places: u32) {
    places_of(world)
        .select_option(SelectOption::Label(places.to_string()), None)
        .await
        .unwrap_or_else(|failure| panic!("{places} places could not be chosen: {failure}"));
}

#[then(expr = "{int} places are offered")]
async fn places_are_offered(world: &mut WebWorld, places: u32) {
    assert!(
        places_offered(world).await.contains(&places.to_string()),
        "{places} places are not offered."
    );
}

#[then(expr = "{int} numbers of places are offered")]
async fn numbers_of_places_are_offered(world: &mut WebWorld, count: usize) {
    let offered = places_offered(world).await;
    assert_eq!(offered.len(), count, "The places offered are {offered:?}.");
}

#[then(expr = "the places chosen are {int}")]
async fn the_places_chosen_are(world: &mut WebWorld, places: u32) {
    let world = &*world;
    let wanted = places.to_string();
    eventually(world, || async {
        let chosen = read(
            places_of(world).input_value(None).await,
            "The places could not be read",
        )?;
        if chosen == wanted {
            Ok(())
        } else {
            Err(format!("The places chosen are {chosen}."))
        }
    })
    .await;
}

// The group the rounds are asked for in, found as a screen reader finds it: a group, by the words
// it is named with.
fn rounds_under(world: &WebWorld, heading: &str) -> Locator {
    dialog_of(world).get_by_role(AriaRole::Group, Some(exact_role(heading)))
}

#[then(expr = "the rounds are asked for under {string}")]
async fn the_rounds_are_asked_for_under(world: &mut WebWorld, heading: String) {
    let world = &*world;
    eventually(world, || async {
        let rounds =
            count_of(&rounds_under(world, &heading).get_by_role(AriaRole::Textbox, None)).await?;
        if rounds == 3 {
            Ok(())
        } else {
            Err(format!("The rounds are not asked for under {heading}."))
        }
    })
    .await;
}

// The round in that place among the rounds, in the order a reader meets them, is the field named
// `name`: one element found both ways, which is what both locators together find.
#[then(expr = "round {int} is asked for as {string}")]
async fn round_is_asked_for_as(world: &mut WebWorld, round: i32, name: String) {
    let world = &*world;
    eventually(world, || async {
        let in_place = dialog_of(world)
            .locator(".field-best-ofs input")
            .nth(round - 1);
        if count_of(&in_place.and_(&field_of(world, &name))).await? == 1 {
            Ok(())
        } else {
            Err(format!("Round {round} is not asked for as {name}."))
        }
    })
    .await;
}
