//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: its pages,
//! and pruning.

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use serde_json::json;

use crate::support::browsing::page_reads::{attached_within, said};
use crate::support::locales::marks::is_marked;
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::requests::{answered, entries};
use super::text_soon;
use super::while_reading::SlowLog;

// A Given too, for a scenario that changes how the log is read once the page has read it.
#[given(expr = "the page shows {int} entries")]
#[then(expr = "the page shows {int} entries")]
async fn the_page_shows_so_many_entries(world: &mut WebWorld, count: usize) {
    let found = entries(world);
    let found = &found;
    retried(|| async move {
        let shown = said(found.count().await)?;
        if shown == count {
            Ok(())
        } else {
            Err(format!("The page shows {shown} entries."))
        }
    })
    .await;
}

/// The link to the older, newer or newest entries, as the step names it.
fn page_link(world: &WebWorld, which: &str) -> Locator {
    let class = match which {
        "older" => "log-older",
        "newer" => "log-newer",
        "the newest" => "log-newest",
        other => panic!("There is no link to {other} entries."),
    };
    world
        .page()
        .locator(format!("main nav.log-pages a.{class}"))
}

#[then(regex = r"^the page has (a|no) link to (older|newer|the newest) entries$")]
async fn the_page_has_a_link(world: &mut WebWorld, has: String, which: String) {
    answered(world).await;
    let found = page_link(world, &which);
    let (found, expected, which) = (&found, usize::from(has == "a"), &which);
    retried(|| async move {
        let count = said(found.count().await)?;
        if count == expected {
            Ok(())
        } else {
            Err(format!("The page has {count} links to {which} entries."))
        }
    })
    .await;
}

// The admin opens the link in place and asks for the entries again, so the step waits until the
// page that had the link has gone, its link with it: the next page's links start from other
// entries.
#[given(regex = r"^the link to (older|newer) entries has been pressed$")]
#[when(regex = r"^the link to (older|newer) entries is pressed$")]
async fn the_link_is_pressed(world: &mut WebWorld, which: String) {
    let found = page_link(world, &which);
    let found = &found;
    retried(|| async move { attached_within(found, 100.0).await }).await;
    let href = found
        .get_attribute("href")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("The link to {which} entries goes nowhere."));
    found.click(None).await.unwrap_or_else(|failure| {
        panic!("The link to {which} entries could not be pressed: {failure}")
    });
    let gone = world
        .page()
        .locator(format!("main nav.log-pages a[href={}]", json!(href)));
    let gone = &gone;
    retried(|| async move {
        if said(gone.count().await)? == 0 {
            Ok(())
        } else {
            Err("The page has not moved.".to_owned())
        }
    })
    .await;
    // A log that is slow is not answered until the scenario says so, which is after this step.
    if world.kept::<SlowLog>().is_none() {
        answered(world).await;
    }
}

#[then(expr = "the link to the newest entries goes to {string}")]
async fn the_link_to_the_newest_goes_to(world: &mut WebWorld, address: String) {
    let found = page_link(world, "the newest");
    let (found, address) = (&found, &address);
    retried(|| async move {
        attached_within(found, 100.0).await?;
        let read = said(found.get_attribute("href").await)?;
        if read.as_deref() == Some(address.as_str()) {
            Ok(())
        } else {
            Err(format!("The link to the newest entries goes to {read:?}."))
        }
    })
    .await;
}

#[then(regex = r"^the link to (older|newer) entries is in the test locale$")]
async fn the_link_is_in_the_test_locale(world: &mut WebWorld, which: String) {
    let found = page_link(world, &which);
    let found = &found;
    retried(|| async move {
        let shown = text_soon(found).await?;
        if is_marked(&shown) {
            Ok(())
        } else {
            Err(format!("The link says {shown:?}."))
        }
    })
    .await;
}

// Any button that says Prune, wherever it is on the page and whatever it is called, since what is
// held is that there is no way to prune at all.
#[then("the page has no Prune button")]
async fn the_page_has_no_prune_button(world: &mut WebWorld) {
    answered(world).await;
    let count = world
        .page()
        .locator("main button")
        .filter(FilterOptions::default().has_text("Prune"))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page has a Prune button.");
}
