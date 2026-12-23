//! The steps of `scores_tab.feature`, in its `scores_tab.steps.rs`: the words of the tab, adding a
//! score, and a score refused.

use cucumber::{given, then, when};
use playwright_rs::AriaRole;
use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::has_the_focus;
use crate::support::locales::marks::{none_stray, unmarked_within};
use crate::support::on_pages::modal_dialog::opened;
use crate::support::browsing::page_reads::{attribute_within, read};
use crate::support::on_pages::tournament_page::{eventually, settled, tab_panel};
use crate::support::world::WebWorld;

use super::options::{count_in_row, option_of};
use super::{row_of, rows};

// A player's name is what the manager typed, and nobody's language, and a score is a number and
// whatever the scorer wrote after it.
#[then("every word in the tab but the players' names is in the test locale")]
async fn every_word_in_the_tab_but_the_players_names(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[
                ".score-number",
                ".score-winner",
                ".score-winner-score",
                ".score-loser",
                ".score-loser-score",
            ],
        )
        .await;
        none_stray(&stray, "the tab")
    })
    .await;
}

// Every word in whatever modal dialog is open, which says nothing typed.
#[then("every word in the modal dialog is in the test locale")]
async fn every_word_in_the_modal_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "dialog[open]", &[]).await;
        none_stray(&stray, "the dialog")
    })
    .await;
}

#[given("the way to add a score is pressed")]
#[when("the way to add a score is pressed")]
async fn the_way_to_add_a_score_is_pressed(world: &mut WebWorld) {
    settled(world).await;
    tab_panel(world)
        .locator("section > p button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to add a score could not be pressed: {failure}"));
}

// By what it does rather than its words, which are the reader's language's.
#[given(expr = "the way to correct the score of {string} beating {string} is pressed")]
#[when(expr = "the way to correct the score of {string} beating {string} is pressed")]
async fn the_way_to_correct_the_score_of_beating_is_pressed(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    settled(world).await;
    row_of(world, &winner, &loser, None)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .locator(r#".listed-options button[data-action="edit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to correct the score could not be pressed: {failure}")
        });
}

#[then(expr = "{string} on the score of {string} beating {string} comes before {string}")]
async fn on_the_score_of_beating_comes_before(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    after: String,
) {
    let world = &*world;
    eventually(world, || async {
        // By the names they are read out by, since Up and Down are drawn as arrows and say
        // nothing as text.
        let buttons = read(
            row_of(world, &winner, &loser, None)
                .await?
                .locator(".listed-options")
                .get_by_role(AriaRole::Button, None)
                .all()
                .await,
            "The buttons could not be found",
        )?;
        let mut offered = Vec::with_capacity(buttons.len());
        for button in buttons {
            let label = read(
                button.get_attribute("aria-label").await,
                "A button could not be read",
            )?;
            offered.push(match label {
                Some(label) => label,
                None => read(button.inner_text().await, "A button could not be read")?
                    .trim()
                    .to_owned(),
            });
        }
        let first = offered.iter().position(|each| *each == option);
        let second = offered.iter().position(|each| *each == after);
        match (first, second) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The score offers {offered:?}.")),
        }
    })
    .await;
}

#[then(expr = "{string} on the score of {string} beating {string} has the focus")]
async fn on_the_score_of_beating_has_the_focus(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, None).await?;
        if has_the_focus(&found).await? {
            Ok(())
        } else {
            Err("Something else has the focus.".to_owned())
        }
    })
    .await;
}

// Beneath the score it was pressed on, by the refusal's code: the words beside it are only its
// words.
#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" says it was refused with "([^"]*)"$"#)]
async fn the_score_of_beating_says_it_was_refused_with(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let row = row_of(world, &winner, &loser, None).await?;
        let refused =
            attribute_within(&row.locator(".listed-score-refused"), "data-refused", 500.0).await?;
        if refused.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!("It says it was refused with {refused:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" says nothing was refused$"#)]
async fn the_score_of_beating_says_nothing_was_refused(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let count = count_in_row(world, &winner, &loser, ".listed-score-refused")
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(count, 0, "It says something was refused.");
}

#[then("nothing is said above the list of scores")]
async fn nothing_is_said_above_the_list_of_scores(world: &mut WebWorld) {
    // Once the list has been asked for again after the press.
    let world = &*world;
    eventually(world, || async {
        match read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )? {
            0 => Err("No score is listed.".to_owned()),
            _ => Ok(()),
        }
    })
    .await;
    assert_eq!(
        tab_panel(world)
            .locator(".listed-refused")
            .count()
            .await
            .unwrap_or_else(|failure| panic!("What is said could not be counted: {failure}")),
        0,
        "Something is said above the list."
    );
}

// An error rather than a panic where the page cannot be asked, as where the row has not been
// drawn yet, so that the step that asks asks again.
pub(super) async fn style_of_first_in_use(
    world: &WebWorld,
    within: &str,
    property: &str,
) -> Result<String, String> {
    read(
        world
            .page()
            .evaluate::<String>(
                &format!(
                    r#"getComputedStyle(document.querySelector('[data-listed="in-use"] > .listed-item {within}')).{property}"#
                ),
                (),
            )
            .await,
        "The page could not be asked",
    )
}
