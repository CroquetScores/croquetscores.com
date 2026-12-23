//! The steps of `scores_tab.feature`, in its `scores_tab.steps.rs`: how a score is laid out.

use crate::support::browsing::page_reads::{nth, read};
use crate::support::on_pages::tournament_page::{eventually, tab_panel};
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::Locator;

use super::options::box_of;
use super::words_and_adding::style_of_first_in_use;
use super::{List, part_of, rows};

// Laid out as columns (scores_tab.feature): what each part of a row is drawn as is asked of the
// page, which is where the stylesheet is applied.
#[then(
    "the winner, the winner's score, the loser and the loser's score of the first score listed do not wrap"
)]
async fn the_parts_of_the_first_score_listed_do_not_wrap(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, Some(List::InUse)).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        for part in ["winner", "winner-score", "loser", "loser-score"] {
            let white_space =
                style_of_first_in_use(world, &format!(".score-{part}"), "whiteSpace").await?;
            if white_space != "nowrap" {
                return Err(format!("The {part} can wrap."));
            }
        }
        Ok(())
    })
    .await;
}

#[then("the losers of the scores listed start at the same place")]
async fn the_losers_of_the_scores_listed_start_at_the_same_place(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let all = rows(world, Some(List::InUse));
        let count = read(all.count().await, "The scores could not be counted")?;
        if count <= 1 {
            return Err("There is only one score to line up.".to_owned());
        }
        let mut starts = Vec::with_capacity(count);
        for each in 0..count {
            starts.push(
                box_of(&nth(&all, each).locator(".score-loser"), "A loser")
                    .await?
                    .x,
            );
        }
        if starts.iter().all(|start| (start - starts[0]).abs() < 1.0) {
            Ok(())
        } else {
            Err(format!("The losers start at {starts:?}."))
        }
    })
    .await;
}

#[then("what can be done with the first score listed reaches the right edge of the list")]
async fn what_can_be_done_reaches_the_right_edge_of_the_list(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let options = box_of(
            &rows(world, Some(List::InUse))
                .first()
                .locator(".listed-options"),
            "One",
        )
        .await?;
        let list = box_of(
            &tab_panel(world).locator(r#"[data-listed="in-use"]"#),
            "One",
        )
        .await?;
        if (options.x + options.width - (list.x + list.width)).abs() < 1.0 {
            Ok(())
        } else {
            Err(format!(
                "The buttons end at {}, the list at {}.",
                options.x + options.width,
                list.x + list.width
            ))
        }
    })
    .await;
}

#[then(expr = "what can be done with the first score listed has {int} pixels of padding before it")]
async fn what_can_be_done_has_pixels_of_padding_before_it(world: &mut WebWorld, pixels: i32) {
    let world = &*world;
    eventually(world, || async {
        if read(
            rows(world, Some(List::InUse)).count().await,
            "The scores could not be counted",
        )? == 0
        {
            return Err("No score is listed.".to_owned());
        }
        let padding = style_of_first_in_use(world, ".listed-options", "paddingInlineStart").await?;
        if padding == format!("{pixels}px") {
            Ok(())
        } else {
            Err(format!("It has {padding} before it."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second|third) score listed shows the number "([^"]*)"$"#)]
async fn the_score_listed_shows_the_number(world: &mut WebWorld, which: String, shown: String) {
    let world = &*world;
    let at = match which.as_str() {
        "second" => 1,
        "third" => 2,
        _ => 0,
    };
    eventually(world, || async {
        let found = part_of(&rows(world, Some(List::InUse)).nth(at), "number").await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the first archived score shows the number "([^"]*)"$"#)]
async fn the_first_archived_score_shows_the_number(world: &mut WebWorld, shown: String) {
    let world = &*world;
    eventually(world, || async {
        let found = part_of(&rows(world, Some(List::Archived)).first(), "number").await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then("the number of the first score listed is before its winner")]
async fn the_number_of_the_first_score_listed_is_before_its_winner(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        let number = box_of(&row.locator(".score-number"), "One").await?;
        let winner = box_of(&row.locator(".score-winner"), "One").await?;
        if number.x + number.width <= winner.x {
            Ok(())
        } else {
            Err("It is not before.".to_owned())
        }
    })
    .await;
}

// Semantic markup, which is asked of the page by the element, since a table is told to a reader
// who cannot see by being one and by no style.
pub(super) fn table_of(world: &WebWorld, list: List) -> Locator {
    tab_panel(world).locator(format!(
        r#"table:has(> tbody[data-listed="{}"])"#,
        list.name()
    ))
}
