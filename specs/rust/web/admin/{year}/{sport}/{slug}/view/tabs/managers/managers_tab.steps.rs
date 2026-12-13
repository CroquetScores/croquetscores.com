//! A tournament's Managers tab (`managers_tab.feature`): what it adds to the Scorers tab's steps
//! (`support/people.rs`), the reader's own name, and what taking themselves off says and does.
//! The TypeScript is `specs/web/admin/{year}/{sport}/{slug}/view/tabs/managers/managers-tab.steps.ts`.
use cucumber::then;
use playwright_rs::protocol::{FilterOptions, GetByRoleOptions};
use playwright_rs::{AriaRole, Locator};
use url::form_urlencoded;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attribute_soon, read,
};
use crate::support::control::details_of_account;
use crate::support::kept::kept_of;
use crate::support::languages::unmarked;
use crate::support::pages::wait_for_address;
use crate::support::tournament_page::{eventually, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

/// Whether the manager `name` is said to be the reader, or what was found wrong where they are
/// not listed once.
async fn reader_is(world: &WebWorld, name: &str) -> Result<bool, String> {
    let row = tab_panel(world)
        .locator(r#"ul[data-listed="managers"] > .listed-item"#)
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(".listed-name")
                    .filter(FilterOptions::default().has_text(name)),
            ),
        );
    let listed = read(row.count().await, "The managers could not be read")?;
    if listed != 1 {
        return Err(format!("{name} is not listed."));
    }
    Ok(read(
        row.get_attribute("data-reader").await,
        "The manager could not be read",
    )?
    .is_some())
}

#[then(expr = "the manager {string} is said to be the reader")]
async fn the_manager_is_said_to_be_the_reader(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        if reader_is(world, &name).await? {
            Ok(())
        } else {
            Err(format!("{name} is not said to be the reader."))
        }
    })
    .await;
}

#[then(expr = "the manager {string} is not said to be the reader")]
async fn the_manager_is_not_said_to_be_the_reader(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        if reader_is(world, &name).await? {
            Err(format!("{name} is said to be the reader."))
        } else {
            Ok(())
        }
    })
    .await;
}

/// What the open modal dialog says, in whatever language the scenario reads the page in, with
/// the test locale's marks taken off, so that one step serves both.
///
/// # Panics
///
/// Where no modal dialog opens, or it cannot be read.
async fn dialog_says(world: &WebWorld) -> String {
    let dialog = world.page().locator("dialog[open]");
    dialog
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
    unmarked(
        &dialog
            .locator(".dialog-content")
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}")),
    )
}

#[then(expr = "the modal dialog says the words for {string}")]
async fn the_modal_dialog_says_the_words_for(world: &mut WebWorld, key: String) {
    let said = dialog_says(world).await;
    assert!(said.contains(words_for(&key)), "The dialog says {said}.");
}

#[then(expr = "the modal dialog does not say the words for {string}")]
async fn the_modal_dialog_does_not_say_the_words_for(world: &mut WebWorld, key: String) {
    let said = dialog_says(world).await;
    assert!(!said.contains(words_for(&key)), "The dialog says {said}.");
}

// As the tournament is kept, once the reader has been taken back to their list: the tab no longer
// shows it to them.
#[then(expr = "the account for {string} does not manage {string}")]
async fn the_account_for_does_not_manage(world: &mut WebWorld, address: String, name: String) {
    wait_for_address(world.page(), |url| url.path() == "/admin/").await;
    let tournament = kept_of(world, &name).await;
    let account = details_of_account(&address).await;
    assert!(
        !tournament.managers.contains(&account.id),
        "The account for {address} manages {name}."
    );
}

// The link that writes to the managers, by its words, and where it goes: a `mailto:` address of
// the managers' email addresses, a comma between each, with a subject (managers_tab.feature).
fn email_link(world: &WebWorld, words: &str) -> Locator {
    tab_panel(world).get_by_role(
        AriaRole::Link,
        Some(GetByRoleOptions::default().name(words).exact(true)),
    )
}

/// The email addresses the link `words` writes to, or what was found wrong where it is not a
/// `mailto:` link.
async fn written_to(world: &WebWorld, words: &str) -> Result<Vec<String>, String> {
    let href = attribute_soon(&email_link(world, words), "href").await?;
    let Some(addresses) = href
        .as_deref()
        .and_then(|href| href.strip_prefix("mailto:"))
    else {
        return Err(format!("The link goes to {href:?}."));
    };
    let addresses = addresses.split('?').next().unwrap_or_default();
    Ok(addresses.split(',').map(decoded).collect())
}

/// `written` with each `%` and the two hexadecimal digits after it read as the byte they stand
/// for, as JavaScript's `decodeURIComponent` reads it: a `+` stays a `+`, as it does in an address
/// and not in a query.
fn decoded(written: &str) -> String {
    let bytes = written.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes.get(at + 1..at + 3).and_then(|digits| {
            std::str::from_utf8(digits)
                .ok()
                .and_then(|digits| u8::from_str_radix(digits, 16).ok())
        });
        match (bytes[at], byte) {
            (b'%', Some(byte)) => {
                read.push(byte);
                at += 3;
            }
            (each, _) => {
                read.push(each);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&read).into_owned()
}

#[then(expr = "the tab offers the link {string}")]
async fn the_tab_offers_the_link(world: &mut WebWorld, words: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = read(
            email_link(world, &words).count().await,
            "The tab could not be read",
        )?;
        if offered == 1 {
            Ok(())
        } else {
            Err(format!("The tab offers {offered} links called {words}."))
        }
    })
    .await;
}

/// Waits for the tab's list to be drawn, so that one not drawn yet is not taken for one not
/// offered.
///
/// # Panics
///
/// Where it is never drawn.
async fn listed(world: &WebWorld) {
    eventually(world, || async {
        let lists = read(
            tab_panel(world).locator("ul.listed").count().await,
            "The tab could not be read",
        )?;
        if lists > 0 {
            Ok(())
        } else {
            Err("The list is not drawn.".to_owned())
        }
    })
    .await;
}

#[then(expr = "the tab does not offer the link {string}")]
async fn the_tab_does_not_offer_the_link(world: &mut WebWorld, words: String) {
    listed(world).await;
    let offered = email_link(world, &words)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"));
    assert_eq!(offered, 0, "The tab offers the link {words}.");
}

#[then(expr = "{string} writes to {string}")]
async fn writes_to(world: &mut WebWorld, words: String, address: String) {
    let world = &*world;
    eventually(world, || async {
        let written = written_to(world, &words).await?;
        if written.contains(&address) {
            Ok(())
        } else {
            Err(format!("{words} writes to {written:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} does not write to {string}")]
async fn does_not_write_to(world: &mut WebWorld, words: String, address: String) {
    let world = &*world;
    eventually(world, || async {
        let written = written_to(world, &words).await?;
        if written.contains(&address) {
            Err(format!("{words} writes to {written:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "{string} has the subject {string}")]
async fn has_the_subject(world: &mut WebWorld, words: String, subject: String) {
    let href = email_link(world, &words)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link {words} could not be read: {failure}"))
        .unwrap_or_default();
    let query = href.split_once('?').map_or("", |(_, query)| query);
    let found = form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name == "subject")
        .map(|(_, value)| value.into_owned());
    assert_eq!(
        found.as_deref(),
        Some(subject.as_str()),
        "{words} has the subject {found:?}."
    );
}

#[then(expr = "the tab does not ask for {string}")]
async fn the_tab_does_not_ask_for(world: &mut WebWorld, label: String) {
    listed(world).await;
    let asked = tab_panel(world)
        .get_by_label(&label, true)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"));
    assert_eq!(asked, 0, "The tab asks for {label}.");
}
