//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: what
//! it offers, and the dialogs opened over it.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::read;
use crate::support::on_pages::modal_dialog::{dialog_of, opened, pattern_in_selector};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::running::kept::KeptKind;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, SelectOption, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, Locator};
use regex::Regex;

use super::places_and_rounds::places_of;
use super::what_was_kept::{compared, competitions_of, kind_name, over_of};
use super::{OPEN, count_of};

#[then(expr = "the competition dialog offers {string}")]
async fn the_competition_dialog_offers(world: &mut WebWorld, button: String) {
    opened(world).await;
    dialog_of(world)
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The competition dialog never offered {button}: {failure}")
        });
}

#[then(expr = "the competition dialog does not offer {string}")]
async fn the_competition_dialog_does_not_offer(world: &mut WebWorld, button: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let offered =
            count_of(&dialog_of(world).get_by_role(AriaRole::Button, Some(exact_role(&button))))
                .await?;
        if offered == 0 {
            Ok(())
        } else {
            Err(format!("The competition dialog offers {button}."))
        }
    })
    .await;
}

// Given and When alike: the features say it both ways.
#[given(expr = "{string} is pressed in the competition dialog")]
#[when(expr = "{string} is pressed in the competition dialog")]
async fn is_pressed_in_the_competition_dialog(world: &mut WebWorld, button: String) {
    dialog_of(world)
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
}

async fn title_of(found: &Locator) -> Result<String, String> {
    Ok(read(
        found.locator(".dialog-title").inner_text().await,
        "The title could not be read",
    )?
    .trim()
    .to_owned())
}

#[then(expr = "the dialog open over the competition dialog is titled {string}")]
async fn the_dialog_open_over_the_competition_dialog_is_titled(
    world: &mut WebWorld,
    title: String,
) {
    let world = &*world;
    eventually(world, || async {
        let open = count_of(&world.page().locator(OPEN)).await?;
        if open != 2 {
            return Err(format!("{open} dialogs are open."));
        }
        compared(&title_of(&over_of(world)).await?, &title, "Its title")
    })
    .await;
}

#[given(expr = "{string} is typed in the losers dialog")]
#[when(expr = "{string} is typed in the losers dialog")]
async fn is_typed_in_the_losers_dialog(world: &mut WebWorld, name: String) {
    over_of(world)
        .locator("input[type=text]")
        .fill(&name, None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be typed: {failure}"));
}

// The button's words read as a pattern, and not escaped.
#[given(expr = "{string} is pressed in the losers dialog")]
#[when(expr = "{string} is pressed in the losers dialog")]
async fn is_pressed_in_the_losers_dialog(world: &mut WebWorld, button: String) {
    over_of(world)
        .locator(".dialog-buttons button")
        .locator(format!(
            "internal:has-text={}",
            pattern_in_selector(&format!("^{button}$"))
        ))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
    // Add closes it once the knockout is kept, so what follows is not read before then.
    world
        .page()
        .locator(OPEN)
        .nth(1)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The losers dialog stayed open: {failure}"));
}

#[then("the competition dialog is the only dialog open")]
async fn the_competition_dialog_is_the_only_dialog_open(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let open = count_of(&world.page().locator(OPEN)).await?;
        if open != 1 {
            return Err(format!("{open} dialogs are open."));
        }
        compared(
            &title_of(&dialog_of(world)).await?.as_str(),
            &"Edit Competition",
            "Its title",
        )
    })
    .await;
}

#[then(expr = "the knockout {string} of {string} takes the losers of the first round of {string}")]
async fn the_knockout_takes_the_losers_of_the_first_round_of(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    from: String,
) {
    let world = &*world;
    eventually(world, || async {
        let all = competitions_of(world, &tournament).await;
        let found = all.iter().find(|each| each.name == name);
        let source = all.iter().find(|each| each.name == from);
        let (Some(found), Some(source)) = (found, source) else {
            return Err(format!(
                "The competitions are {:?}.",
                all.iter().map(|each| &each.name).collect::<Vec<_>>()
            ));
        };
        if found.kind != KeptKind::Knockout {
            return Err(format!("{name} is a {}.", kind_name(found.kind)));
        }
        let losers_of = found
            .losers_of
            .as_ref()
            .ok_or_else(|| format!("{name} takes no losers."))?;
        compared(
            &losers_of.competition_id,
            &source.id,
            "The knockout it takes the losers of",
        )?;
        compared(&losers_of.round, &0, "The round it takes the losers of")
    })
    .await;
}

// The losers knockouts asked for while adding a knockout, listed in the dialog.
fn asked_of(world: &WebWorld) -> Locator {
    dialog_of(world).locator(r#"[data-listed="losers-asked"] .listed-item"#)
}

#[then(
    regex = r#"^the competition dialog (lists|does not list) the losers knockout "([^"]*)"(?: for "([^"]*)")?$"#
)]
async fn the_competition_dialog_lists_the_losers_knockout(
    world: &mut WebWorld,
    lists: String,
    name: String,
    round: String,
) {
    opened(world).await;
    let world = &*world;
    let listed = lists == "lists";
    let spaces = Regex::new(r"\s+").expect("the pattern");
    eventually(world, || async {
        let rows: Vec<String> = read(
            asked_of(world).all_inner_texts().await,
            "The losers knockouts could not be read",
        )?
        .iter()
        .map(|each| spaces.replace_all(each, " ").trim().to_owned())
        .collect();
        let found = rows
            .iter()
            .any(|row| row.starts_with(&name) && row.contains(&round));
        if found == listed {
            Ok(())
        } else {
            Err(format!("Listed: {rows:?}"))
        }
    })
    .await;
}

#[given(expr = "{string} is chosen as the round of the losers knockout asked for")]
#[when(expr = "{string} is chosen as the round of the losers knockout asked for")]
async fn is_chosen_as_the_round_of_the_losers_knockout(world: &mut WebWorld, round: String) {
    over_of(world)
        .locator("select")
        .select_option(SelectOption::Label(round.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{round} could not be chosen: {failure}"));
}

#[given(expr = "{string} is pressed on the losers knockout {string}")]
#[when(expr = "{string} is pressed on the losers knockout {string}")]
async fn is_pressed_on_the_losers_knockout(world: &mut WebWorld, button: String, name: String) {
    asked_of(world)
        .filter(FilterOptions::default().has_text(name.as_str()))
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed on {name}: {failure}"));
}

#[then(expr = "the tournament {string} has only the competition {string}")]
async fn the_tournament_has_only_the_competition(
    world: &mut WebWorld,
    tournament: String,
    name: String,
) {
    let world = &*world;
    let wanted = vec![name];
    eventually(world, || async {
        let names: Vec<String> = competitions_of(world, &tournament)
            .await
            .into_iter()
            .map(|each| each.name)
            .collect();
        compared(&names, &wanted, "Its competitions")
    })
    .await;
}

async fn places_can_be_chosen(world: &WebWorld, can: bool) {
    opened(world).await;
    eventually(world, || async {
        let enabled = read(
            places_of(world).is_enabled().await,
            "The places could not be read",
        )?;
        if enabled == can {
            Ok(())
        } else {
            Err(format!(
                "The places {} be chosen.",
                if enabled { "can" } else { "cannot" }
            ))
        }
    })
    .await;
}

#[then("the places cannot be chosen")]
async fn the_places_cannot_be_chosen(world: &mut WebWorld) {
    places_can_be_chosen(world, false).await;
}

#[then("the places can be chosen")]
async fn the_places_can_be_chosen(world: &mut WebWorld) {
    places_can_be_chosen(world, true).await;
}
