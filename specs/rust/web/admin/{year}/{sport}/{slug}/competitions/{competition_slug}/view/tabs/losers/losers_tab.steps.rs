//! A knockout's Losers tab and the dialog that adds a losers knockout from it
//! (`losers_tab.feature`). What a dialog is called and its buttons are the modal dialog's steps
//! (`support/modal_dialog.rs`); these are what the tab and this dialog have of their own. The
//! TypeScript is `specs/web/admin/{year}/{sport}/{slug}/competitions/{competition-slug}/view/tabs/
//! losers/losers-tab.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::protocol::{GetByRoleOptions, SelectOption};
use playwright_rs::{AriaRole, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::read;
use crate::support::kept::{KeptKind, kept_of};
use crate::support::tournament_page::eventually;
use crate::support::world::WebWorld;

fn tab(world: &WebWorld) -> Locator {
    world.page().locator(".losers-tab")
}

fn dialog(world: &WebWorld) -> Locator {
    world.page().locator("dialog[open]")
}

fn button_of(world: &WebWorld, button: &str) -> Locator {
    tab(world).get_by_role(
        AriaRole::Button,
        Some(GetByRoleOptions::default().name(button).exact(true)),
    )
}

#[then(expr = "the losers tab offers {string}")]
async fn the_losers_tab_offers(world: &mut WebWorld, button: String) {
    button_of(world, &button)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The losers tab does not offer {button}: {failure}"));
}

#[then(expr = "the losers tab does not offer {string}")]
async fn the_losers_tab_does_not_offer(world: &mut WebWorld, button: String) {
    tab(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no losers tab: {failure}"));
    let world = &*world;
    eventually(world, || async {
        match read(
            button_of(world, &button).count().await,
            "It could not be counted",
        )? {
            0 => Ok(()),
            _ => Err(format!("The losers tab offers {button}.")),
        }
    })
    .await;
}

#[given(expr = "{string} is pressed in the losers tab")]
#[when(expr = "{string} is pressed in the losers tab")]
async fn is_pressed_in_the_losers_tab(world: &mut WebWorld, button: String) {
    button_of(world, &button)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
}

#[given(expr = "{string} is chosen as the losers dialog's round")]
#[when(expr = "{string} is chosen as the losers dialog's round")]
async fn is_chosen_as_the_losers_dialogs_round(world: &mut WebWorld, round: String) {
    dialog(world)
        .locator("select")
        .select_option(SelectOption::Label(round.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("The round {round} could not be chosen: {failure}"));
}

async fn rounds_offered(world: &WebWorld) -> Result<Vec<String>, String> {
    Ok(read(
        dialog(world)
            .locator("select option")
            .all_text_contents()
            .await,
        "The rounds could not be read",
    )?
    .iter()
    .map(|words| words.trim().to_owned())
    .collect())
}

#[then(expr = "the losers dialog offers the round {string}")]
async fn the_losers_dialog_offers_the_round(world: &mut WebWorld, round: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = rounds_offered(world).await?;
        if offered.contains(&round) {
            Ok(())
        } else {
            Err(format!("Offered: {offered:?}"))
        }
    })
    .await;
}

#[then(expr = "the losers dialog does not offer the round {string}")]
async fn the_losers_dialog_does_not_offer_the_round(world: &mut WebWorld, round: String) {
    dialog(world)
        .locator("select")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The losers dialog offers no rounds: {failure}"));
    let offered = rounds_offered(world)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(!offered.contains(&round), "Offered: {offered:?}");
}

#[then(expr = "the losers knockout {string} is listed")]
async fn the_losers_knockout_is_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = read(
            tab(world)
                .locator(r#"[data-listed="losers"] .listed-name"#)
                .all_text_contents()
                .await,
            "The losers knockouts could not be read",
        )?;
        if listed.contains(&name) {
            Ok(())
        } else {
            Err(format!("Listed: {listed:?}"))
        }
    })
    .await;
}

async fn none_said(world: &WebWorld) -> Result<Vec<String>, String> {
    read(
        tab(world).locator(".listed-none").all_text_contents().await,
        "What the tab says could not be read",
    )
}

#[then("the losers tab says there are no losers knockouts")]
async fn the_losers_tab_says_there_are_no_losers_knockouts(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let said = none_said(world).await?.join(" ");
        if said == "No losers knockouts." {
            Ok(())
        } else {
            Err(format!("The tab says {said:?}."))
        }
    })
    .await;
}

#[then("the losers tab says there is no round whose losers could play on")]
async fn the_losers_tab_says_there_is_no_round(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let said = none_said(world).await?;
        if said
            .iter()
            .any(|each| each == "This knockout has no round whose losers could play on.")
        {
            Ok(())
        } else {
            Err(format!("The tab says {said:?}."))
        }
    })
    .await;
}

fn players_tab(world: &WebWorld) -> Locator {
    world.page().locator(".competition-players-tab")
}

const READ_ONLY: &str = "This knockout's players are the losers of another knockout, put here as each match is decided.";

async fn players_tab_says(world: &WebWorld) -> Result<Vec<String>, String> {
    read(
        players_tab(world).locator("p").all_text_contents().await,
        "The players tab could not be read",
    )
}

#[then("the players tab says the players are the losers of another knockout")]
async fn the_players_tab_says_the_players_are_the_losers(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let said = players_tab_says(world).await?;
        if said.iter().any(|each| each == READ_ONLY) {
            Ok(())
        } else {
            Err(format!("The players tab says {said:?}."))
        }
    })
    .await;
}

#[then("the players tab does not say the players are the losers of another knockout")]
async fn the_players_tab_does_not_say_the_players_are_the_losers(world: &mut WebWorld) {
    players_tab(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no players tab: {failure}"));
    let world = &*world;
    eventually(world, || async {
        let said = players_tab_says(world).await?;
        if said.iter().any(|each| each == READ_ONLY) {
            Err(format!("The players tab says {said:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then("the players tab offers no way to change the players")]
async fn the_players_tab_offers_no_way_to_change_the_players(world: &mut WebWorld) {
    players_tab(world)
        .locator("p")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The players tab says nothing: {failure}"));
    let count = |selector: &'static str| {
        let found = players_tab(world).locator(selector);
        async move {
            found
                .count()
                .await
                .unwrap_or_else(|failure| panic!("The players tab could not be read: {failure}"))
        }
    };
    assert_eq!(
        count("select").await,
        0,
        "The players tab offers a drop-down."
    );
    assert_eq!(
        count(".listed-options button").await,
        0,
        "The players tab offers buttons."
    );
}

// Read from the tournament as the application has it, which the page was served from, rather than
// from anything the scenario holds.
#[then(expr = "the losers knockout {string} has a draw of {int} places")]
async fn the_losers_knockout_has_a_draw_of_places(world: &mut WebWorld, name: String, places: i64) {
    let world = &*world;
    eventually(world, || async {
        let tournament = kept_of(world, "Spring Open").await;
        let found = tournament
            .competitions
            .into_iter()
            .find(|each| each.name == name)
            .filter(|found| found.kind == KeptKind::Knockout)
            .ok_or_else(|| format!("{name} is not a knockout."))?;
        if found.places == Some(places) {
            Ok(())
        } else {
            Err(format!("It has a draw of {:?} places.", found.places))
        }
    })
    .await;
}

// The refusal arrives after the press, so it is waited for.
#[then(expr = "the losers dialog says {string}")]
async fn the_losers_dialog_says(world: &mut WebWorld, words: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            dialog(world).locator(".dialog-content").inner_text().await,
            "The dialog could not be read",
        )?;
        if said.contains(&words) {
            Ok(())
        } else {
            Err(format!("The dialog says {said:?}."))
        }
    })
    .await;
}
