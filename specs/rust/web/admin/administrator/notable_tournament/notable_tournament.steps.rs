//! The page where an administrator judges a national or an international tournament
//! (`notable_tournament.feature`), in a real browser. What it shows is filled in once the API has
//! answered, so every step waits for what it looks at. The dialog it asks in is the modal
//! dialog's, whose steps are shared (`support/modal_dialog.rs`). The TypeScript is
//! `specs/web/admin/administrator/notable-tournament/notableTournament.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};

use crate::support::modal_dialog::pattern_in_selector;
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

/// The words exactly, rather than anything whose words hold them, written as a selector to narrow
/// a locator by, since playwright-rs's `filter` takes text and not a pattern.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{escaped}$"))
    )
}

// Waited for a tenth of a second, as the TypeScript reads with `{ timeout: 100 }`, so that what is
// not drawn yet is asked about again rather than waited out.
async fn soon(found: &Locator) -> Result<(), String> {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(100.0)
                .build(),
        )
        .await
        .map_err(|failure| format!("It is not on the page: {failure}"))
}

async fn attribute_soon(found: &Locator, name: &str) -> Result<Option<String>, String> {
    soon(found).await?;
    found
        .get_attribute(name)
        .await
        .map_err(|failure| format!("It could not be read: {failure}"))
}

fn button_called(world: &WebWorld, words: &str) -> Locator {
    world
        .page()
        .locator(format!("main button >> {}", exactly(words)))
}

async fn count_of(found: &Locator) -> Result<usize, String> {
    found
        .count()
        .await
        .map_err(|failure| format!("It could not be counted: {failure}"))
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
        soon(&found).await?;
        let said = found
            .inner_text()
            .await
            .map_err(|failure| format!("The name could not be read: {failure}"))?;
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
        let said = attribute_soon(&found, "href").await?;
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
        let count = count_of(&found).await?;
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
        let said = attribute_soon(&found, "data-refused").await?;
        if said.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!("The page is refused with {said:?}."))
        }
    })
    .await;
}
