//! A test's page, opened at its address beneath its tournament's. Its scores are listed as a
//! competition's Scores tab lists them, so the steps that read them are that tab's
//! (`scores_tab.steps.rs`), and those of the dialog it opens the score dialog's
//! (`score_modal_dialog.steps.rs`).
//!
//! The page is taken as open once it has drawn its heading: the test's name, or what it says in
//! its place where the reader cannot see it. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/tests/{test-slug}/view/view.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::{BoundingBox, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attribute_soon, read, there_soon,
};
use crate::admin_year_sport_slug_competitions_competition_slug_view_view::headed;
use crate::support::kept::{kept_of, test_of};
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::eventually;
use crate::support::world::WebWorld;

// Given and When alike: the features say it both ways.
#[given(regex = r#"^the page of the test "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
#[when(regex = r#"^the page of the test "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
async fn the_page_of_the_test_is_open(world: &mut WebWorld, test: String, name: String) {
    let tournament = kept_of(world, &name).await;
    let found = test_of(&tournament, &test);
    world
        .page()
        .goto(
            &format!(
                "{}/admin/{}/tests/{}",
                world.base_url, tournament.address, found.slug
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {test} would not open: {failure}"));
    // Where the reader is sent to sign in first there is no heading of the admin's to wait for,
    // and the sign in page is what the scenario looks at.
    headed(world).await;
}

// What is said beneath the heading -----------------------------------------------

fn about(world: &WebWorld) -> Locator {
    world.page().locator("main .page-about")
}

async fn says(world: &WebWorld, selector: &str, attribute: &str, wanted: String) {
    eventually(world, || async {
        let said = attribute_soon(&about(world).locator(selector), attribute).await?;
        if said.as_deref() == Some(wanted.as_str()) {
            Ok(())
        } else {
            Err(format!("The page says {said:?}, and not {wanted}."))
        }
    })
    .await;
}

#[then(regex = r"^the page says the test is expected to have (\d+) match(?:es)?$")]
async fn the_page_says_the_test_is_expected_to_have(world: &mut WebWorld, matches: u32) {
    says(world, ".test-matches", "data-matches", matches.to_string()).await;
}

#[then(expr = "the page says each match is the best of {int}")]
async fn the_page_says_each_match_is_the_best_of(world: &mut WebWorld, games: u32) {
    says(world, ".test-best-of", "data-best-of", games.to_string()).await;
}

// The scores, set out by team ---------------------------------------------------

fn score_table(world: &WebWorld) -> Locator {
    world.page().locator("#page-list table")
}

fn trimmed(texts: Vec<String>) -> Vec<String> {
    texts
        .into_iter()
        .map(|each| each.trim().to_owned())
        .collect()
}

#[then(expr = "the scores are headed {string}, {string} and {string}")]
async fn the_scores_are_headed(
    world: &mut WebWorld,
    first: String,
    between: String,
    second: String,
) {
    let world = &*world;
    let wanted = [first, between, second];
    eventually(world, || async {
        let headed = trimmed(read(
            score_table(world)
                .first()
                .locator("thead th")
                .all_inner_texts()
                .await,
            "The headings could not be read",
        )?);
        if headed.iter().take(3).eq(wanted.iter()) {
            Ok(())
        } else {
            Err(format!("The scores are headed {headed:?}."))
        }
    })
    .await;
}

// What a row says, cell by cell, before what it offers.
#[then(
    regex = r#"^the (first score listed|first archived score) reads "([^"]*)", "([^"]*)" and "([^"]*)"$"#
)]
async fn the_score_reads(
    world: &mut WebWorld,
    which: String,
    first: String,
    scores: String,
    second: String,
) {
    let world = &*world;
    let listed = if which == "first score listed" {
        "in-use"
    } else {
        "archived"
    };
    let wanted = [first, scores, second];
    eventually(world, || async {
        let row = world
            .page()
            .locator(format!(
                r#"#page-list [data-listed="{listed}"] > .listed-item"#
            ))
            .first();
        let cells = trimmed(read(
            row.locator("td").all_inner_texts().await,
            "The row could not be read",
        )?);
        if cells.iter().take(3).eq(wanted.iter()) {
            Ok(())
        } else {
            Err(format!("The {which} reads {cells:?}."))
        }
    })
    .await;
}

// On one line: the text of each cell laid out in one line box.
#[then("no part of the first score listed wraps")]
async fn no_part_of_the_first_score_listed_wraps(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let lines: Vec<i64> = read(
            world
                .page()
                .evaluate::<(), Vec<i64>>(
                    r#"(() => {
        const row = document.querySelector('#page-list [data-listed="in-use"] > .listed-item');
        if (!row) return [];
        return [...row.querySelectorAll("td")].slice(0, 3).map((cell) => {
          const range = document.createRange();
          range.selectNodeContents(cell);
          return new Set([...range.getClientRects()].map((box) => Math.round(box.top))).size;
        });
      })()"#,
                    None,
                )
                .await,
            "The page could not be asked",
        )?;
        if lines == [1, 1, 1] {
            Ok(())
        } else {
            Err(format!("The parts take {lines:?} lines."))
        }
    })
    .await;
}

// Each of the first three cells of the first score listed is no wider than its text and the room
// around it, which a column stretched to fill the table's width would be.
#[then("the players and the scores of the first score listed are no wider than what is in them")]
async fn the_players_and_the_scores_are_no_wider(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let spare: Vec<i64> = read(
            world
                .page()
                .evaluate::<(), Vec<i64>>(
                    r#"(() => {
        const row = document.querySelector('#page-list [data-listed="in-use"] > .listed-item');
        if (!row) return [];
        return [...row.querySelectorAll("td")].slice(0, 3).map((cell) => {
          const range = document.createRange();
          range.selectNodeContents(cell);
          const style = getComputedStyle(cell);
          const room = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
          return Math.round(cell.getBoundingClientRect().width - range.getBoundingClientRect().width - room);
        });
      })()"#,
                    None,
                )
                .await,
            "The page could not be asked",
        )?;
        if spare.len() != 3 {
            Err("The first score is not laid out.".to_owned())
        } else if spare.iter().all(|each| *each <= 1) {
            Ok(())
        } else {
            Err(format!("The cells have {spare:?} pixels to spare."))
        }
    })
    .await;
}

// Measured once it is on the page, since Playwright for Rust does not wait for it before it
// measures, as Playwright for TypeScript does.
async fn box_soon(found: &Locator) -> Result<BoundingBox, String> {
    there_soon(found).await?;
    read(found.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| "It is not laid out.".to_owned())
}

// The right edge of what a score offers, against the right edge of the room the page gives its
// scores.
#[then("what the first score listed offers ends at the right edge of the page")]
async fn what_the_first_score_listed_offers_ends_at_the_right_edge(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let offered = box_soon(
            &score_table(world)
                .first()
                .locator(r#"[data-listed="in-use"] > .listed-item"#)
                .first()
                .locator(".listed-options button")
                .last(),
        )
        .await?;
        let room = box_soon(&world.page().locator("#page-list")).await?;
        let gap = room.x + room.width - (offered.x + offered.width);
        if (0.0..=16.0).contains(&gap) {
            Ok(())
        } else {
            Err(format!(
                "What it offers ends {} pixels short of the right edge.",
                gap.round()
            ))
        }
    })
    .await;
}

// Laid out as a table is: each cell of a row starting and ending where the heading above it does,
// to the pixel, as the columns of one table do.
#[then("each part of the first score listed lines up under its heading")]
async fn each_part_of_the_first_score_listed_lines_up(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let table = score_table(world).first();
        let headings = read(
            table.locator("thead tr > *").all().await,
            "The headings could not be found",
        )?;
        let cells = read(
            table
                .locator(r#"[data-listed="in-use"] > .listed-item"#)
                .first()
                .locator("td")
                .all()
                .await,
            "The cells could not be found",
        )?;
        if cells.len() != headings.len() {
            return Err(format!(
                "The columns differ: {} headings and {} cells.",
                headings.len(),
                cells.len()
            ));
        }
        for (place, (heading, cell)) in headings.iter().zip(&cells).enumerate() {
            let above = box_soon(heading).await?;
            let below = box_soon(cell).await?;
            if (above.x - below.x).abs() >= 1.0 || (above.width - below.width).abs() >= 1.0 {
                return Err(format!(
                    "Column {} runs from {} for {} above and from {} for {} below.",
                    place + 1,
                    above.x,
                    above.width,
                    below.x,
                    below.width
                ));
            }
        }
        Ok(())
    })
    .await;
}

// The teams' names and short names and the players' are what the manager typed: none is
// anybody's language.
#[then(
    "every word in the admin's content but the test's, the teams' and the players' own is in the test locale"
)]
async fn every_word_in_the_admins_content_but_the_tests(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray =
            unmarked_within(world, "main", &["main h1", "th.test-team", ".score-player"]).await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the admin came from elsewhere: {stray:?}"))
        }
    })
    .await;
}
