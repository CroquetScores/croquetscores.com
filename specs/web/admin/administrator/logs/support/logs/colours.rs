//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: its colours.

use cucumber::then;
use playwright_rs::Locator;

use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::layout::columns_of;
use super::requests::{entry_saying, first};

/// The colour the browser draws the words of `found` in.
async fn colour_of(found: &Locator) -> Result<String, String> {
    attached_within(found, 100.0).await?;
    said(
        found
            .evaluate::<String>("(found) => getComputedStyle(found).color", ())
            .await,
    )
}

// By what the entry says and not as the first: at Trace the site's own line for the page's request
// can come before it.
#[then(expr = "the columns of the entry {string} are all in the colour {string}")]
async fn the_entrys_columns_are_in_the_colour(
    world: &mut WebWorld,
    words: String,
    expected: String,
) {
    let columns = columns_of(&entry_saying(world, &words).first());
    let (columns, expected) = (&columns, &expected);
    retried(|| async move {
        let mut colours = Vec::new();
        for column in columns {
            colours.push(colour_of(column).await?);
        }
        if colours.iter().all(|colour| colour == expected) {
            Ok(())
        } else {
            Err(format!("The columns are in {colours:?}."))
        }
    })
    .await;
}

#[then(expr = "the first entry's details are in the colour {string}")]
async fn the_first_entrys_details_are_in_the_colour(world: &mut WebWorld, expected: String) {
    let details = first(world).locator(".log-entry-details");
    let (details, expected) = (&details, &expected);
    retried(|| async move {
        if !said(details.is_visible().await)? {
            return Err("The details are hidden.".to_owned());
        }
        let colour = colour_of(details).await?;
        if colour == *expected {
            Ok(())
        } else {
            Err(format!("The details are in {colour}."))
        }
    })
    .await;
}

#[then("the first entry's request's id is underlined")]
async fn the_first_entrys_request_is_underlined(world: &mut WebWorld) {
    let found = first(world).locator(".log-entry-request a");
    let found = &found;
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let line = said(
            found
                .evaluate::<String>("(found) => getComputedStyle(found).textDecorationLine", ())
                .await,
        )?;
        if line == "underline" {
            Ok(())
        } else {
            Err(format!("The request's id is drawn with the line {line:?}."))
        }
    })
    .await;
}
