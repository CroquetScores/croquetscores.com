//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: its layout.

use cucumber::then;
use playwright_rs::{BoundingBox, Locator};

use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::box_soon;
use super::narrowing::{severity, text};
use super::requests::first;

pub(super) fn show(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main form.log-narrowing button[type=submit]")
}

/// The severity's box and `other`'s, once both are drawn.
async fn boxes(world: &WebWorld, other: &Locator) -> Result<(BoundingBox, BoundingBox), String> {
    match (box_soon(&severity(world)).await?, box_soon(other).await?) {
        (Some(chosen), Some(found)) => Ok((chosen, found)),
        _ => Err("Not drawn.".to_owned()),
    }
}

// Two things are in one row where their vertical extents overlap, which holds however the row is
// aligned, whereas comparing their tops would not.
pub(super) async fn same_row_as_severity(world: &WebWorld, other: &Locator) {
    retried(|| async move {
        let (chosen, found) = boxes(world, other).await?;
        if found.y < chosen.y + chosen.height && chosen.y < found.y + found.height {
            Ok(())
        } else {
            Err("Not in the severity's row.".to_owned())
        }
    })
    .await;
}

#[then("the text box is in the severity's row")]
async fn the_text_box_is_in_the_severitys_row(world: &mut WebWorld) {
    same_row_as_severity(world, &text(world)).await;
}

#[then("the Show button is in the severity's row")]
async fn the_show_button_is_in_the_severitys_row(world: &mut WebWorld) {
    same_row_as_severity(world, &show(world)).await;
}

#[then("the Show button is below the severity")]
async fn the_show_button_is_below_the_severity(world: &mut WebWorld) {
    let world = &*world;
    let other = show(world);
    let other = &other;
    retried(|| async move {
        let (chosen, found) = boxes(world, other).await?;
        if found.y >= chosen.y + chosen.height {
            Ok(())
        } else {
            Err("Not below.".to_owned())
        }
    })
    .await;
}

/// How many lines of text the first entry's row is, as many times as tall as its severity, which
/// is one line, as the nearest whole number: the little space between entries is less than half a
/// line.
async fn first_entry_lines(world: &WebWorld) -> Result<f64, String> {
    let entry = first(world);
    let (row, severity) = (
        box_soon(&entry.locator("summary")).await?,
        box_soon(&entry.locator(".log-entry-severity")).await?,
    );
    match (row, severity) {
        (Some(row), Some(severity)) if severity.height > 0.0 => {
            Ok((row.height / severity.height).round())
        }
        _ => Err("Not drawn.".to_owned()),
    }
}

async fn first_entry_is_lines_tall(world: &WebWorld, expected: f64) {
    retried(|| async move {
        let lines = first_entry_lines(world).await?;
        if (lines - expected).abs() < f64::EPSILON {
            Ok(())
        } else {
            Err(format!("The first entry is {lines} lines tall."))
        }
    })
    .await;
}

#[then("the first entry is one line tall")]
async fn the_first_entry_is_one_line_tall(world: &mut WebWorld) {
    first_entry_is_lines_tall(world, 1.0).await;
}

#[then("the first entry is two lines tall")]
async fn the_first_entry_is_two_lines_tall(world: &mut WebWorld) {
    first_entry_is_lines_tall(world, 2.0).await;
}

#[then("the first entry's message is below its severity")]
async fn the_first_entrys_message_is_below_its_severity(world: &mut WebWorld) {
    let entry = first(world);
    let (severity, message) = (
        entry.locator(".log-entry-severity"),
        entry.locator(".log-entry-message"),
    );
    let (severity, message) = (&severity, &message);
    retried(|| async move {
        match (box_soon(severity).await?, box_soon(message).await?) {
            (Some(severity), Some(message)) if message.y >= severity.y + severity.height - 1.0 => {
                Ok(())
            }
            (Some(_), Some(_)) => Err("Not below.".to_owned()),
            _ => Err("Not drawn.".to_owned()),
        }
    })
    .await;
}

/// The columns of `entry`, the request's id by its link, which is what is drawn.
pub(super) fn columns_of(entry: &Locator) -> [Locator; 4] {
    [
        entry.locator(".log-entry-severity"),
        entry.locator("time.log-entry-written"),
        entry.locator(".log-entry-request a"),
        entry.locator(".log-entry-message"),
    ]
}

/// Checks that the first entry's columns are drawn in one font, at one size and weight, as the
/// browser works them out.
#[then("the first entry's columns are all in the same font, size and weight")]
async fn the_first_entrys_columns_are_alike(world: &mut WebWorld) {
    let columns = columns_of(&first(world));
    let columns = &columns;
    retried(|| async move {
        let mut looks = Vec::new();
        for column in columns {
            attached_within(column, 100.0).await?;
            looks.push(said(
                column
                    .evaluate::<String>(
                        "(found) => { const style = getComputedStyle(found); \
                         return `${style.fontFamily} ${style.fontSize} ${style.fontWeight}`; }",
                        (),
                    )
                    .await,
            )?);
        }
        if looks.iter().all(|look| *look == looks[0]) {
            Ok(())
        } else {
            Err(format!("The columns are drawn as {looks:?}."))
        }
    })
    .await;
}
