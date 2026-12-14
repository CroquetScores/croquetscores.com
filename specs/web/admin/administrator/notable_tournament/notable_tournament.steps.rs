//! The page where an administrator judges a national or an international tournament
//! (`notable_tournament.feature`), in a real browser. What it shows is filled in once the API has
//! answered, so every step waits for what it looks at. The dialog it asks in is the modal
//! dialog's, whose steps are shared (`support/modal_dialog.rs`). The TypeScript was
//! `specs/web/admin/administrator/notable-tournament/notableTournament.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::WaitForOptions;

use crate::support::matching::exactly;
use crate::support::page_reads::{attached_within, attribute_within, read};
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

fn button_called(world: &WebWorld, words: &str) -> Locator {
    world
        .page()
        .locator(format!("main button >> {}", exactly(words)))
}

/// Waits for the page to say what it says where there is nothing to offer, which it says once it
/// has something to show, for up to three seconds as the TypeScript does.
///
/// # Panics
///
/// Where the page says nothing of the kind in that time.
async fn says_none(world: &WebWorld) {
    world
        .page()
        .locator("main [data-none]")
        .wait_for(WaitForOptions::builder().timeout(3000.0).build())
        .await
        .unwrap_or_else(|failure| panic!("The page does not say there is none: {failure}"));
}

#[then(expr = "the notable tournament page names the tournament {string}")]
async fn the_notable_tournament_page_names_the_tournament(world: &mut WebWorld, name: String) {
    let found = world.page().locator("main .notable-tournament-name");
    retried(|| async {
        attached_within(&found, 100.0).await?;
        let said = read(found.inner_text().await, "The name could not be read")?;
        if said.trim() == name {
            Ok(())
        } else {
            Err(format!("The page names \"{}\".", said.trim()))
        }
    })
    .await;
}

#[then(regex = r#"^the page's link to the (tournament|admin tournament) leads to "([^"]*)"$"#)]
async fn the_pages_link_to_leads_to(world: &mut WebWorld, which: String, address: String) {
    let link = if which == "tournament" {
        "tournament"
    } else {
        "admin-tournament"
    };
    let found = world
        .page()
        .locator(format!(r#"main a[data-link="{link}"]"#));
    retried(|| async {
        let said = attribute_within(&found, "href", 100.0).await?;
        if said.as_deref() == Some(address.as_str()) {
            Ok(())
        } else {
            Err(format!("The link to the {which} leads to {said:?}."))
        }
    })
    .await;
}

#[then(expr = "the page has the button {string}")]
async fn the_page_has_the_button(world: &mut WebWorld, words: String) {
    let found = button_called(world, &words);
    retried(|| async {
        let count = read(found.count().await, "It could not be counted")?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The page has {count} buttons \"{words}\"."))
        }
    })
    .await;
}

// Asked once the page has something to show, so that a button not yet drawn is not taken for one
// that is not offered.
#[then(expr = "the page has no button {string}")]
async fn the_page_has_no_button(world: &mut WebWorld, words: String) {
    says_none(world).await;
    let count = button_called(world, &words)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The buttons could not be counted: {failure}"));
    assert_eq!(count, 0, "The page has the button \"{words}\".");
}

#[given(expr = "the page's button {string} is pressed")]
#[when(expr = "the page's button {string} is pressed")]
async fn the_pages_button_is_pressed(world: &mut WebWorld, words: String) {
    button_called(world, &words)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("\"{words}\" could not be pressed: {failure}"));
}

#[then("the page says the tournament is neither national nor international")]
async fn the_page_says_the_tournament_is_neither_national_nor_international(world: &mut WebWorld) {
    says_none(world).await;
}

#[then(expr = "the page says it is refused with {string}")]
async fn the_page_says_it_is_refused_with(world: &mut WebWorld, code: String) {
    let found = world.page().locator("main [data-refused]");
    retried(|| async {
        let said = attribute_within(&found, "data-refused", 100.0).await?;
        if said.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!("The page is refused with {said:?}."))
        }
    })
    .await;
}
