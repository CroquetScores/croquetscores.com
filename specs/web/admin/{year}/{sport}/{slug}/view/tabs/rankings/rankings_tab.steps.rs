//! A tournament's Rankings tab (`rankings_tab.feature`).
//!
//! Read from the tab's own panel, in the words English gives each key with the test locale's
//! marks taken off, so that a step says the same thing whatever language the page is in. The
//! competitions the file leaves out are read from the list the tab begins with, by row, each
//! row's name and the reason that follows it. The world ranking names the site changed are read
//! from the list beneath the links, by row too: the player's name, the team's, what is said of
//! the change, and the day it was made, as the page writes it for a machine.
use cucumber::{given, then, when};
use playwright_rs::{AriaRole, BoundingBox, Locator};
use regex::Regex;

use crate::public_rankings_the_file::request;
use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::{attached, read};
use crate::support::locales::languages::unmarked;
use crate::support::locales::marks::unmarked_within;
use crate::support::locales::words::words_for;
use crate::support::on_pages::tournament_page::{Tab, eventually, open_tab, settled, tab_panel};
use crate::support::world::WebWorld;

#[given(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the rankings of "([^"]*)" are open(?:ed)?$"#)]
async fn the_rankings_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Rankings).await;
}

#[then(expr = "the tab does not say the words for {string}")]
async fn the_tab_does_not_say_the_words_for(world: &mut WebWorld, key: String) {
    let shown = said_in_the_tab(world).await;
    assert!(!shown.contains(words_for(&key)), "The tab says {shown:?}.");
}

fn link_called(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world).get_by_role(AriaRole::Link, Some(exact_role(name)))
}

async fn links_called(world: &WebWorld, name: &str) -> usize {
    link_called(world, name)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"))
}

/// Where the link called `name` leads, read once it is on the page, as Playwright for JavaScript
/// waits for it before it reads.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting, or cannot be read.
async fn href_of(world: &WebWorld, name: &str) -> Option<String> {
    link_called(world, name)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link {name} could not be read: {failure}"))
}

#[then(expr = "the tab's link {string} is offered")]
async fn the_tabs_link_is_offered(world: &mut WebWorld, name: String) {
    let offered = links_called(world, &name).await;
    assert_eq!(offered, 1, "The tab offers {offered} links called {name}.");
}

#[then(expr = "the tab's link {string} is not offered")]
async fn the_tabs_link_is_not_offered(world: &mut WebWorld, name: String) {
    let offered = links_called(world, &name).await;
    assert_eq!(offered, 0, "The tab offers {offered} links called {name}.");
}

#[then(expr = "the tab's link {string} leads to {string}")]
async fn the_tabs_link_leads_to(world: &mut WebWorld, name: String, path: String) {
    let href = href_of(world, &name).await;
    assert_eq!(
        href.as_deref(),
        Some(path.as_str()),
        "The link {name} leads to {href:?}."
    );
}

#[then(expr = "the tab's link {string} is at least {int} pixels tall")]
async fn the_tabs_link_is_at_least_pixels_tall(world: &mut WebWorld, name: String, pixels: u32) {
    let link = link_called(world, &name);
    // Measured once it is on the page, since Playwright for Rust does not wait for it before it
    // measures, as Playwright for JavaScript does.
    attached(&link).await;
    let found = link
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The link {name} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("The link {name} is not laid out."));
    assert!(
        found.height >= f64::from(pixels),
        "It is {} pixels tall.",
        found.height
    );
}

// Followed as a request of its own, since a file is saved rather than shown, and the browser has
// no page to leave for it.
#[when(expr = "the tab's link {string} is followed")]
async fn the_tabs_link_is_followed(world: &mut WebWorld, name: String) {
    let href = href_of(world, &name)
        .await
        .unwrap_or_else(|| panic!("The link {name} leads nowhere."));
    request(world, &href).await;
}

#[then("every word in the tab is in the test locale")]
async fn every_word_in_the_tab_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "#tab-panel", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the tab came from elsewhere: {stray:?}"
    );
}

/// What the tab says once it has the competitions the file leaves out, with the test locale's marks
/// taken off.
///
/// # Panics
///
/// Where the tab never settles or cannot be read.
async fn said_in_the_tab(world: &WebWorld) -> String {
    settled(world).await;
    unmarked(
        &tab_panel(world)
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}")),
    )
}

// The tab is busy until it has asked which competitions the file leaves out, so it is whole once
// it has settled, and a step saying it does not say something need not wait any longer.
#[then(expr = "the tab says {string}")]
async fn the_tab_says(world: &mut WebWorld, words: String) {
    let shown = said_in_the_tab(world).await;
    assert!(shown.contains(&words), "The tab says {shown:?}.");
}

#[then(expr = "the tab begins by saying {string}")]
async fn the_tab_begins_by_saying(world: &mut WebWorld, words: String) {
    let shown = said_in_the_tab(world).await;
    assert!(
        shown.trim_start().starts_with(&words),
        "The tab says {shown:?}."
    );
}

#[then(expr = "the tab does not say {string}")]
async fn the_tab_does_not_say(world: &mut WebWorld, words: String) {
    let shown = said_in_the_tab(world).await;
    assert!(!shown.contains(&words), "The tab says {shown:?}.");
}

/// The rows of the list of competitions the file leaves out, and not those of the list of world
/// ranking names changed, which is laid out as the same kind of list.
fn rows_not_included(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".rankings-left-out ul.listed > .listed-item")
}

/// The rows of the list of competitions the file leaves out, each as its name and the reason
/// that follows it, in the order the tab lists them; none where it lists none.
async fn not_included(world: &WebWorld) -> Result<Vec<(String, String)>, String> {
    let rows = rows_not_included(world);
    let count = read(rows.count().await, "The list could not be read")?;
    let mut listed = Vec::with_capacity(count);
    for at in 0..count {
        let row = rows.nth(i32::try_from(at).map_err(|failure| failure.to_string())?);
        let name = read(
            row.locator(".rankings-left-out-name").inner_text().await,
            "A name could not be read",
        )?;
        let why = read(
            row.locator(".rankings-left-out-why").inner_text().await,
            "A reason could not be read",
        )?;
        listed.push((
            unmarked(&name).trim().to_owned(),
            unmarked(&why).trim().to_owned(),
        ));
    }
    Ok(listed)
}

async fn names_not_included(world: &WebWorld) -> Vec<String> {
    not_included(world)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

// Waited for, since a tab chosen again may still be showing the one before it for a moment.
#[then(expr = "{string} is listed as not included")]
async fn is_listed_as_not_included(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = not_included(world).await?;
        if listed.iter().any(|(listed_name, _)| *listed_name == name) {
            Ok(())
        } else {
            Err(format!("The tab lists as not included {listed:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is not listed as not included")]
async fn is_not_listed_as_not_included(world: &mut WebWorld, name: String) {
    settled(world).await;
    let names = names_not_included(world).await;
    assert!(
        !names.contains(&name),
        "The tab lists as not included {names:?}."
    );
}

#[then(regex = r#"^the (first|second) competition listed as not included is "([^"]*)"$"#)]
async fn the_competition_listed_as_not_included_is(
    world: &mut WebWorld,
    place: String,
    name: String,
) {
    let at = usize::from(place == "second");
    settled(world).await;
    let names = names_not_included(world).await;
    assert_eq!(
        names.get(at),
        Some(&name),
        "The tab lists as not included {names:?}."
    );
}

// The reason is said in brackets after the name, which are the language's to write, so a step
// names the reason without them.
#[then(expr = "the reason given for {string} is {string}")]
async fn the_reason_given_for_is(world: &mut WebWorld, name: String, why: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = not_included(world).await?;
        let given = listed
            .iter()
            .find(|(listed_name, _)| *listed_name == name)
            .map(|(_, given)| given.trim_start_matches('(').trim_end_matches(')'));
        if given == Some(why.as_str()) {
            Ok(())
        } else {
            Err(format!("The tab lists as not included {listed:?}."))
        }
    })
    .await;
}

/// Where `found` is laid out, once it is on the page.
///
/// # Panics
///
/// Where it is not on the page, or cannot be measured.
async fn laid_out(found: &Locator, what: &str) -> BoundingBox {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not laid out."))
}

// The tops of the two are compared, which are the top of the line they begin on, since both are
// in the same line and the same size of type. A reason beneath its name would begin a line lower.
#[then(expr = "the reason given for {string} begins on the line of its name")]
async fn the_reason_given_for_begins_on_the_line_of_its_name(world: &mut WebWorld, name: String) {
    settled(world).await;
    // Found by its whole name, as the other steps find one, so that "Block B" is not taken for
    // "Block B2".
    let at = names_not_included(world)
        .await
        .iter()
        .position(|listed| *listed == name)
        .unwrap_or_else(|| panic!("{name} is not listed as not included."));
    let row = rows_not_included(world)
        .nth(i32::try_from(at).unwrap_or_else(|failure| panic!("Too many rows: {failure}")));
    let named = laid_out(&row.locator(".rankings-left-out-name"), "The name").await;
    let why = laid_out(&row.locator(".rankings-left-out-why"), "The reason").await;
    assert!(
        (why.y - named.y).abs() < 1.0,
        "The name's top is at {} and the reason's at {}.",
        named.y,
        why.y
    );
}

// Measured from the bottom of the heading to the top of the first competition's row, which is the
// top of the line its name is on, against a line of the heading, since a blank line is as tall as
// a line of what is around it.
#[then("the first competition listed as not included is one blank line beneath the list's heading")]
async fn the_first_competition_is_one_blank_line_beneath_the_heading(world: &mut WebWorld) {
    settled(world).await;
    let heading = tab_panel(world).locator("#rankings-left-out");
    let headed = laid_out(&heading, "The heading").await;
    let first = laid_out(&rows_not_included(world).first(), "The first competition").await;
    let line = heading
        .evaluate::<f64>(
            "(element) => parseFloat(getComputedStyle(element).lineHeight)",
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The heading's line could not be measured: {failure}"));
    let gap = first.y - (headed.y + headed.height);
    assert!(
        (gap - line).abs() < 1.0,
        "The gap is {gap} pixels, and a line {line}."
    );
}

// The world ranking names changed --------------------------------------------------------------

/// A row of the list of world ranking names the site changed, as a reader sees it, with the test
/// locale's marks taken off.
#[derive(Debug)]
struct Change {
    player: String,
    team: Option<String>,
    said: String,
    day: Option<String>,
}

fn rows_of_changes(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".rankings-renames ul.listed > .listed-item")
}

async fn changes(world: &WebWorld) -> Result<Vec<Change>, String> {
    let rows = rows_of_changes(world);
    let count = read(rows.count().await, "The list could not be read")?;
    let mut listed = Vec::with_capacity(count);
    for at in 0..count {
        let row = rows.nth(i32::try_from(at).map_err(|failure| failure.to_string())?);
        let player = read(
            row.locator(".rankings-rename-player").inner_text().await,
            "A player could not be read",
        )?;
        let team = row.locator(".rankings-rename-team");
        let team = if read(team.count().await, "A team could not be read")? == 0 {
            None
        } else {
            Some(read(team.inner_text().await, "A team could not be read")?)
        };
        let said = read(
            row.locator(".rankings-rename-names").inner_text().await,
            "A change could not be read",
        )?;
        let day = read(
            row.locator("time").get_attribute("datetime").await,
            "A day could not be read",
        )?;
        listed.push(Change {
            player: unmarked(&player).trim().to_owned(),
            team: team.map(|team| unmarked(&team).trim().to_owned()),
            said: unmarked(&said).trim().to_owned(),
            day,
        });
    }
    Ok(listed)
}

/// Waits until the change to the player called `name` is listed and `holds` is true of it, since
/// a tab chosen again may still be showing the one before it for a moment.
///
/// # Panics
///
/// Where it never is.
async fn change_to(world: &WebWorld, name: &str, holds: impl Fn(&Change) -> bool) {
    eventually(world, || async {
        let listed = changes(world).await?;
        if listed
            .iter()
            .any(|change| change.player == name && holds(change))
        {
            Ok(())
        } else {
            Err(format!("The tab lists the changes {listed:?}."))
        }
    })
    .await;
}

/// Whether `said` is what English says for `key` with each place named in `filled` filled as it
/// says, and any other place filled with anything. So a step names one thing of a phrase that
/// names two, and the words around them are still the catalogue's.
fn says(key: &str, filled: &[(&str, &str)], said: &str) -> bool {
    let mut pattern = regex::escape(words_for(key));
    for place in ["from", "to", "team"] {
        let value = filled
            .iter()
            .find(|(name, _)| *name == place)
            .map_or_else(|| ".+".to_owned(), |(_, value)| regex::escape(value));
        pattern = pattern.replace(&regex::escape(&format!("{{{place}}}")), &value);
    }
    Regex::new(&format!("^{pattern}$"))
        .unwrap_or_else(|failure| panic!("The words for {key} make no pattern: {failure}"))
        .is_match(said)
}

#[then(expr = "{string} is listed among the changes")]
async fn is_listed_among_the_changes(world: &mut WebWorld, name: String) {
    change_to(world, &name, |_| true).await;
}

#[then(expr = "the change to {string} was from {string}")]
async fn the_change_was_from(world: &mut WebWorld, name: String, from: String) {
    change_to(world, &name, |change| {
        says("admin.rankings.renamed", &[("from", &from)], &change.said)
    })
    .await;
}

#[then(expr = "the change to {string} was to {string}")]
async fn the_change_was_to(world: &mut WebWorld, name: String, to: String) {
    change_to(world, &name, |change| {
        says("admin.rankings.renamed", &[("to", &to)], &change.said)
    })
    .await;
}

// Read from the day the page gives a machine, since the words it shows are the browser's to write
// in the reader's language.
#[then(expr = "the change to {string} was made on {string}")]
async fn the_change_was_made_on(world: &mut WebWorld, name: String, day: String) {
    change_to(world, &name, |change| {
        change.day.as_deref() == Some(day.as_str())
    })
    .await;
}

#[then(expr = "the change to {string} names the team {string}")]
async fn the_change_names_the_team(world: &mut WebWorld, name: String, team: String) {
    change_to(world, &name, |change| {
        change
            .team
            .as_deref()
            .is_some_and(|said| says("admin.rankings.renamedInTeam", &[("team", &team)], said))
    })
    .await;
}

#[then(regex = r#"^the (first|second) change listed is to "([^"]*)"$"#)]
async fn the_change_listed_is_to(world: &mut WebWorld, place: String, name: String) {
    let at = usize::from(place == "second");
    let world = &*world;
    eventually(world, || async {
        let listed = changes(world).await?;
        if listed.get(at).is_some_and(|change| change.player == name) {
            Ok(())
        } else {
            Err(format!("The tab lists the changes {listed:?}."))
        }
    })
    .await;
}

// The top of the list's heading against the bottom of the link, since beneath is lower down the
// tab, whatever lies between.
#[then(expr = "the world ranking names changed are beneath the link {string}")]
async fn the_changes_are_beneath_the_link(world: &mut WebWorld, name: String) {
    settled(world).await;
    let link = laid_out(&link_called(world, &name), "The link").await;
    let heading = laid_out(
        &tab_panel(world).locator("#rankings-renames"),
        "The heading of the changes",
    )
    .await;
    assert!(
        heading.y >= link.y + link.height,
        "The link's bottom is at {} and the heading's top at {}.",
        link.y + link.height,
        heading.y
    );
}

// The player's name and the team's are what their managers called them, and a day's month is
// named by the browser, so none is anybody's language. The team is said inside a phrase of the
// catalogue's, which is marked whole, so it is not left out.
#[then("every word in the tab but the names and the days is in the test locale")]
async fn every_word_in_the_tab_but_the_names_and_the_days(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[".rankings-rename-player", "time"],
        )
        .await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the tab came from elsewhere: {stray:?}"))
        }
    })
    .await;
}
