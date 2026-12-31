//! The steps of `scores_tab.feature`, in its `scores_tab.steps.rs`: each score's options, and the
//! scores archived.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::read;
use crate::support::on_pages::pressed_twice::press_twice_at_once;
use crate::support::on_pages::tournament_page::{eventually, settled, tab_panel};
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::FilterOptions;
use playwright_rs::{AriaRole, BoundingBox, Locator};

use super::{row_of, rows, scores_of};

// By the name it is read out by, which for Up and Down is not what is shown: they are drawn as
// arrows.
pub(super) async fn option_of(
    world: &WebWorld,
    option: &str,
    winner: &str,
    loser: &str,
    scores: Option<&str>,
) -> Result<Locator, String> {
    Ok(row_of(world, winner, loser, scores)
        .await?
        .locator(".listed-options")
        .get_by_role(AriaRole::Button, Some(exact_role(option))))
}

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? (offers|does not offer) "([^"]*)"$"#
)]
async fn the_score_of_beating_offers(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    scores: String,
    offers: String,
    option: String,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, scores_of(&scores)).await?;
        let count = read(found.count().await, "It could not be counted")?;
        if count == usize::from(offers == "offers") {
            Ok(())
        } else {
            Err(format!("It is offered {count} times."))
        }
    })
    .await;
}

#[given(
    regex = r#"^"([^"]*)" is pressed on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))?$"#
)]
#[when(
    regex = r#"^"([^"]*)" is pressed on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))?$"#
)]
async fn is_pressed_on_the_score_of_beating(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    scores: String,
) {
    settled(world).await;
    option_of(world, &option, &winner, &loser, scores_of(&scores))
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed: {failure}"));
    settled(world).await;
}

#[when(
    regex = r#"^"([^"]*)" is pressed twice at once on the score of "([^"]*)" beating "([^"]*)"$"#
)]
async fn is_pressed_twice_at_once_on_the_score_of_beating(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
) {
    settled(world).await;
    let button = option_of(world, &option, &winner, &loser, None)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    press_twice_at_once(&button, &option).await;
}

#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)" is (not )?struck through$"#)]
async fn the_score_of_beating_is_struck_through(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    not: String,
) {
    let world = &*world;
    eventually(world, || async {
        let line: String = read(
            row_of(world, &winner, &loser, None)
                .await?
                .locator(".score-winner")
                .evaluate(
                    "(element) => getComputedStyle(element).textDecorationLine",
                    (),
                )
                .await,
            "The line could not be read",
        )?;
        if line.contains("line-through") == not.is_empty() {
            Ok(())
        } else {
            Err(format!("It is drawn with {line:?}."))
        }
    })
    .await;
}

pub(super) async fn count_in_row(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    selector: &str,
) -> Result<usize, String> {
    read(
        row_of(world, winner, loser, None)
            .await?
            .locator(selector)
            .count()
            .await,
        "It could not be counted",
    )
}

// By what it is marked with, since the words are in the reader's language.
#[then(expr = "the score of {string} beating {string} is announced as withdrawn")]
async fn the_score_of_beating_is_announced_as_withdrawn(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        match count_in_row(
            world,
            &winner,
            &loser,
            r#".visually-hidden[data-said="withdrawn"]"#,
        )
        .await?
        {
            1 => Ok(()),
            count => Err(format!("It is announced as withdrawn {count} times.")),
        }
    })
    .await;
}

#[then(expr = "the score of {string} beating {string} is announced as archived")]
async fn the_score_of_beating_is_announced_as_archived(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        match count_in_row(world, &winner, &loser, ".visually-hidden").await? {
            1 => Ok(()),
            count => Err(format!("{count} things are announced of it.")),
        }
    })
    .await;
}

fn heading(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".listed-archived-heading")
}

#[then(expr = "the archived scores are headed {string}")]
async fn the_archived_scores_are_headed(world: &mut WebWorld, words: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            heading(world).inner_text().await,
            "The heading could not be read",
        )?;
        if said.trim() == words {
            Ok(())
        } else {
            Err(format!("They are headed {said:?}."))
        }
    })
    .await;
}

#[then("no heading for the archived scores is shown")]
async fn no_heading_for_the_archived_scores_is_shown(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        match read(
            heading(world).count().await,
            "The heading could not be counted",
        )? {
            0 => Ok(()),
            count => Err(format!("{count} headings are shown.")),
        }
    })
    .await;
}

// The tab's own list, or a test's page's, which is its scores.
#[then(regex = r"^the (?:tab|page) says there are no scores$")]
async fn the_tab_says_there_are_no_scores(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rows(world, None).count().await,
            "The scores could not be counted",
        )?;
        if count != 0 {
            return Err(format!("{count} scores are listed."));
        }
        match read(
            tab_panel(world).locator(".listed-none").count().await,
            "What the tab says could not be counted",
        )? {
            1 => Ok(()),
            count => Err(format!("It says there are none {count} times.")),
        }
    })
    .await;
}

pub(super) async fn box_of(found: &Locator, what: &str) -> Result<BoundingBox, String> {
    read(found.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| format!("{what} is not laid out."))
}

#[then(expr = "{string} is above the scores")]
async fn is_above_the_scores(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offer = box_of(
            &tab_panel(world)
                .locator("section > p button")
                .filter(FilterOptions::default().has_text(&option)),
            "One",
        )
        .await?;
        let list = box_of(&tab_panel(world).locator("[data-listed]").first(), "One").await?;
        if offer.y + offer.height <= list.y {
            Ok(())
        } else {
            Err(format!("{option} is not above."))
        }
    })
    .await;
}

#[then(
    regex = r#"^"([^"]*)" on the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? is at least (\d+) pixels tall$"#
)]
async fn on_the_score_of_beating_is_at_least_pixels_tall(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
    scores: String,
    pixels: f64,
) {
    let world = &*world;
    eventually(world, || async {
        let found = option_of(world, &option, &winner, &loser, scores_of(&scores)).await?;
        let height = box_of(&found, "It").await?.height;
        if height >= pixels {
            Ok(())
        } else {
            Err(format!("It is {height}."))
        }
    })
    .await;
}
