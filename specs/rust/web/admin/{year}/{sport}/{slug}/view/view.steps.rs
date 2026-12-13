//! A tournament's page in the admin (`view.feature`): opening it, its tabs, the buttons beside its
//! heading, and its help icons. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/view/view.steps.ts`.
//!
//! The admin draws the page itself, after asking the API for the tournament, so the page is taken
//! as open once it has drawn its heading: the tournament's name, or what it says in its place
//! where the reader cannot run it.
use std::collections::HashSet;

use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, Locator};
use serde::Deserialize;
use url::Url;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attached, read,
};
use crate::support::kept::kept_of;
use crate::support::marks::{announced_as, is_marked, unmarked_within};
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

const TAB_BAR: &str = ".tab-control";

fn exact_role(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name).exact(true)
}

/// The page's heading, which every screen of the admin draws, whether it is the screen asked for
/// or what is said in its place.
fn heading_of(world: &WebWorld) -> Locator {
    world.page().locator("main h1").first()
}

/// Waits for the page's heading, which is when the page has decided what to draw.
///
/// # Panics
///
/// Where it draws none before Playwright stops waiting.
async fn headed(world: &WebWorld) {
    heading_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page drew no heading: {failure}"));
}

/// Waits for `found` to be drawn.
///
/// # Panics
///
/// Where it is not drawn before Playwright stops waiting.
async fn drawn(found: &Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not drawn: {failure}"));
}

/// Where `found` is laid out, once it is on the page, since Playwright for Rust does not wait for
/// it before it measures, as Playwright for TypeScript does.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting, or cannot be measured.
async fn box_of(found: &Locator) -> Option<playwright_rs::protocol::BoundingBox> {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
}

/// Opens the page of the tournament the scenario calls `name`.
///
/// # Panics
///
/// Where the page will not open, or draws no heading.
pub async fn open_page_of(world: &WebWorld, name: &str) {
    let tournament = kept_of(world, name).await;
    world
        .page()
        .goto(
            &format!("{}/admin/{}", world.base_url, tournament.address),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {name} would not open: {failure}"));
    // Where the reader is sent to sign in first there is no heading of the admin's to wait for,
    // and the sign in page is what the scenario looks at.
    let at = world.page().url();
    if !Url::parse(&at).is_ok_and(|url| url.path().starts_with("/admin/")) {
        return;
    }
    headed(world).await;
}

#[given(expr = "the page of {string} is open")]
#[when(expr = "the page of {string} is open")]
async fn the_page_of_is_open(world: &mut WebWorld, name: String) {
    open_page_of(world, &name).await;
}

#[when(expr = "the page of {string} is opened")]
async fn the_page_of_is_opened(world: &mut WebWorld, name: String) {
    open_page_of(world, &name).await;
}

fn tab_called(world: &WebWorld, tab: &str) -> Locator {
    world
        .page()
        .locator(TAB_BAR)
        .get_by_role(AriaRole::Tab, Some(exact_role(tab)))
}

fn tabs_of(world: &WebWorld) -> Locator {
    world
        .page()
        .locator(TAB_BAR)
        .get_by_role(AriaRole::Tab, None)
}

// Given and When alike: the features say it both ways.
#[given(expr = "the tab {string} is chosen")]
#[when(expr = "the tab {string} is chosen")]
async fn the_tab_is_chosen(world: &mut WebWorld, tab: String) {
    tab_called(world, &tab)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab {tab} could not be chosen: {failure}"));
}

#[then(expr = "the tab {string} is offered")]
async fn the_tab_is_offered(world: &mut WebWorld, tab: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
}

// Once the page has drawn the tabs the reader is offered, which it does with their part in the
// tournament, so that one missing is missing rather than still to come.
#[then(expr = "the tab {string} is not offered")]
async fn the_tab_is_not_offered(world: &mut WebWorld, tab: String) {
    drawn(&tabs_of(world).first(), "No tab").await;
    let offered = tab_called(world, &tab)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tabs could not be read: {failure}"));
    assert_eq!(offered, 0, "{tab} is offered.");
}

// Once the page has said why it was refused, which is when it has decided what to draw.
#[then("no tab is offered")]
async fn no_tab_is_offered(world: &mut WebWorld) {
    headed(world).await;
    let offered = world
        .page()
        .get_by_role(AriaRole::Tab, None)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tabs could not be read: {failure}"));
    assert_eq!(offered, 0, "{offered} tabs are offered.");
}

const PLACES: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

#[then(regex = r#"^the tab "([^"]*)" is the (first|second|third|fourth|fifth|sixth) tab$"#)]
async fn the_tab_is_the_nth_tab(world: &mut WebWorld, tab: String, place: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
    let all: Vec<String> = tabs_of(world)
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The tabs could not be read: {failure}"))
        .into_iter()
        .map(|words| words.trim().to_owned())
        .collect();
    let at = PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place of the six");
    assert_eq!(
        all.get(at).map(String::as_str),
        Some(tab.as_str()),
        "The tabs are {all:?}."
    );
}

// The tabs are parts of the one page, so they are in its panel, beneath its heading, rather than
// in the section bar, which is for moving between pages.
#[then(expr = "the tab {string} is in the panel")]
async fn the_tab_is_in_the_panel(world: &mut WebWorld, tab: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
    let in_the_panel = world
        .page()
        .locator(".panel")
        .get_by_role(AriaRole::Tab, Some(exact_role(&tab)))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The panel could not be read: {failure}"));
    assert_eq!(in_the_panel, 1, "The tab {tab} is not in the panel.");
}

// The pencil beside the heading, by the name it is given: a link where it leads to a page, as a
// tournament's does, and a button where it opens a dialog, as a competition's does.
fn edit_beside_heading(world: &WebWorld) -> Locator {
    let heading = world.page().locator("main .page-heading");
    heading
        .get_by_role(AriaRole::Link, Some(exact_role("Edit")))
        .or_(&heading.get_by_role(AriaRole::Button, Some(exact_role("Edit"))))
}

/// That `found` is on the heading's line, and after it.
///
/// # Panics
///
/// Where it is not, or one of them is not laid out.
async fn beside_the_heading(world: &WebWorld, found: &Locator, what: &str) {
    let heading = box_of(&heading_of(world)).await;
    let found = box_of(found).await;
    let (Some(heading), Some(found)) = (heading, found) else {
        panic!("One is not laid out.");
    };
    // On the heading's line, and after it.
    assert!(
        found.y < heading.y + heading.height && heading.y < found.y + found.height,
        "{what} is not on the heading's line: {heading:?} {found:?}"
    );
    assert!(
        found.x >= heading.x + heading.width,
        "{what} is not after it."
    );
}

#[then("Edit is beside the page's heading")]
async fn edit_is_beside_the_pages_heading(world: &mut WebWorld) {
    let edit = edit_beside_heading(world);
    drawn(&edit, "Edit").await;
    beside_the_heading(world, &edit, "Edit").await;
}

/// That `found` is drawn as the picture `icon` and says nothing in words.
///
/// # Panics
///
/// Where it is drawn otherwise, or cannot be read.
async fn drawn_as(found: &Locator, icon: &str) {
    let pictures = found
        .locator(icon)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"));
    assert_eq!(pictures, 1, "It is drawn with {pictures} of {icon}.");
    let words = found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(words.trim(), "", "It says {words:?}.");
}

#[then("Edit beside the page's heading is a pencil")]
async fn edit_beside_the_pages_heading_is_a_pencil(world: &mut WebWorld) {
    let edit = edit_beside_heading(world);
    drawn(&edit, "Edit").await;
    drawn_as(&edit, ".icon-pencil").await;
}

#[given("Edit beside the page's heading is pressed")]
#[when("Edit beside the page's heading is pressed")]
async fn edit_beside_the_pages_heading_is_pressed(world: &mut WebWorld) {
    edit_beside_heading(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Edit could not be pressed: {failure}"));
}

// The trash can after the pencil: a button, since it opens a dialog.
fn delete_beside_heading(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("main .page-heading")
        .get_by_role(AriaRole::Button, Some(exact_role("Delete")))
}

#[then("Delete is beside the page's heading")]
async fn delete_is_beside_the_pages_heading(world: &mut WebWorld) {
    let button = delete_beside_heading(world);
    drawn(&button, "Delete").await;
    beside_the_heading(world, &button, "Delete").await;
}

#[then("Delete beside the page's heading is a trash can")]
async fn delete_beside_the_pages_heading_is_a_trash_can(world: &mut WebWorld) {
    let button = delete_beside_heading(world);
    drawn(&button, "Delete").await;
    drawn_as(&button, ".icon-trash-can").await;
}

#[then("Delete comes after Edit beside the page's heading")]
async fn delete_comes_after_edit_beside_the_pages_heading(world: &mut WebWorld) {
    let button = delete_beside_heading(world);
    drawn(&button, "Delete").await;
    let edit = box_of(&edit_beside_heading(world)).await;
    let found = box_of(&button).await;
    let (Some(edit), Some(found)) = (edit, found) else {
        panic!("One is not laid out.");
    };
    assert!(found.x >= edit.x + edit.width, "Delete is not after Edit.");
}

#[given("Delete beside the page's heading is pressed")]
#[when("Delete beside the page's heading is pressed")]
async fn delete_beside_the_pages_heading_is_pressed(world: &mut WebWorld) {
    delete_beside_heading(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Delete could not be pressed: {failure}"));
}

#[then("Delete is not offered beside the page's heading")]
async fn delete_is_not_offered_beside_the_pages_heading(world: &mut WebWorld) {
    headed(world).await;
    let offered = delete_beside_heading(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(offered, 0, "Delete is offered.");
}

#[then("Edit is not offered beside the page's heading")]
async fn edit_is_not_offered_beside_the_pages_heading(world: &mut WebWorld) {
    headed(world).await;
    let offered = edit_beside_heading(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(offered, 0, "Edit is offered.");
}

#[then(expr = "the tab {string} is beneath the page's heading")]
async fn the_tab_is_beneath_the_pages_heading(world: &mut WebWorld, tab: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
    let heading = box_of(&heading_of(world)).await;
    let found = box_of(&tab_called(world, &tab)).await;
    let (Some(heading), Some(found)) = (heading, found) else {
        panic!("One is not laid out.");
    };
    assert!(
        heading.y + heading.height <= found.y,
        "The tab is not beneath."
    );
}

#[then("the tabs are named in the test locale")]
async fn the_tabs_are_named_in_the_test_locale(world: &mut WebWorld) {
    drawn(&world.page().locator(TAB_BAR), "The row of tabs").await;
    let named = announced_as(world, TAB_BAR)
        .await
        .expect("The tabs are not named.");
    assert!(is_marked(&named), "The tabs are named {named:?}.");
}

// Retried, since the tabs are measured one after another and the page can still be settling,
// which moved the last two a line down from the first four in one run of a few thousand: a row
// that really wraps is still wrapped when the retries are over.
#[then("the tabs are on one row")]
async fn the_tabs_are_on_one_row(world: &mut WebWorld) {
    let tabs = tabs_of(world);
    drawn(&tabs.first(), "No tab").await;
    let tabs = &tabs;
    retried(|| async move {
        let mut tops = Vec::new();
        for tab in read(tabs.all().await, "The tabs could not be read")? {
            let found = read(tab.bounding_box().await, "A tab could not be measured")?
                .ok_or_else(|| "A tab is not laid out.".to_owned())?;
            // To the nearest pixel, as the TypeScript rounds it.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a tab's top is a few hundred pixels at most"
            )]
            tops.push(found.y.round() as i64);
        }
        if tops.iter().collect::<HashSet<_>>().len() == 1 {
            Ok(())
        } else {
            Err(format!("The tabs start at {tops:?}."))
        }
    })
    .await;
}

#[then(expr = "the tab {string} is at least {int} pixels tall")]
async fn the_tab_is_at_least_pixels_tall(world: &mut WebWorld, tab: String, pixels: u32) {
    let found = box_of(&tab_called(world, &tab))
        .await
        .unwrap_or_else(|| panic!("The tab {tab} is not laid out."));
    assert!(
        found.height >= f64::from(pixels),
        "The tab {tab} is {} pixels tall.",
        found.height
    );
}

// Which tab is being read is what a screen reader is told, and what the stylesheet marks: one is
// the other.
async fn is_being_read(world: &WebWorld, tab: &str) -> bool {
    tab_called(world, tab)
        .get_attribute("aria-selected")
        .await
        .unwrap_or_else(|failure| panic!("The tab {tab} could not be read: {failure}"))
        .as_deref()
        == Some("true")
}

#[then(expr = "the tab {string} is the one being read")]
async fn the_tab_is_the_one_being_read(world: &mut WebWorld, tab: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
    assert!(
        is_being_read(world, &tab).await,
        "The tab {tab} is not the one being read."
    );
}

#[then(expr = "the tab {string} is not the one being read")]
async fn the_tab_is_not_the_one_being_read(world: &mut WebWorld, tab: String) {
    drawn(&tab_called(world, &tab), &format!("The tab {tab}")).await;
    assert!(
        !is_being_read(world, &tab).await,
        "The tab {tab} is the one being read."
    );
}

#[then("every word in the tabs is in the test locale")]
async fn every_word_in_the_tabs_is_in_the_test_locale(world: &mut WebWorld) {
    drawn(&world.page().locator(TAB_BAR), "The row of tabs").await;
    let stray = unmarked_within(world, TAB_BAR, &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the tabs came from elsewhere: {stray:?}"
    );
}

// The help icons ------------------------------------------------------------------

// Of the page's title bar, which a form that is a page's purpose has (new.feature), and of the
// row of tabs.
fn page_help(world: &WebWorld) -> Locator {
    world.page().locator("section.dialog a.dialog-help")
}

fn row_help(world: &WebWorld) -> Locator {
    world.page().locator(".tab-row a.dialog-help")
}

async fn attribute_of(found: &Locator, name: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("The help icon could not be read: {failure}"))
}

/// That `within` has one link called `name`, waited for, since the page is drawn in the browser
/// and a count taken at once can be taken before the icon is there.
///
/// # Panics
///
/// Where it has none, or more than one.
async fn has_one_link_called(within: &Locator, name: &str) {
    let icon = within.get_by_role(AriaRole::Link, Some(exact_role(name)));
    drawn(&icon.first(), &format!("The help icon {name}")).await;
    let count = icon
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The help icons could not be read: {failure}"));
    assert_eq!(count, 1, "There are {count} help icons called {name}.");
}

#[then(expr = "the page has a help icon called {string}")]
async fn the_page_has_a_help_icon_called(world: &mut WebWorld, name: String) {
    has_one_link_called(&world.page().locator("section.dialog"), &name).await;
}

#[then(expr = "the page's help icon leads to {string}")]
async fn the_pages_help_icon_leads_to(world: &mut WebWorld, address: String) {
    drawn(&page_help(world), "The page's help icon").await;
    assert_eq!(
        attribute_of(&page_help(world), "href").await.as_deref(),
        Some(address.as_str())
    );
}

#[then("the page's help icon opens another tab")]
async fn the_pages_help_icon_opens_another_tab(world: &mut WebWorld) {
    drawn(&page_help(world), "The page's help icon").await;
    assert_eq!(
        attribute_of(&page_help(world), "target").await.as_deref(),
        Some("_blank")
    );
}

#[then("the page's help icon is level with the page's title")]
async fn the_pages_help_icon_is_level_with_the_pages_title(world: &mut WebWorld) {
    drawn(&page_help(world), "The page's help icon").await;
    let icon = box_of(&page_help(world)).await;
    let title = box_of(&world.page().locator("section.dialog .dialog-title")).await;
    let (Some(icon), Some(title)) = (icon, title) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        icon.y >= title.y && icon.y + icon.height <= title.y + title.height,
        "The icon is drawn at {icon:?} and the title at {title:?}."
    );
}

#[then(expr = "the tab row's help icon leads to {string}")]
async fn the_tab_rows_help_icon_leads_to(world: &mut WebWorld, address: String) {
    drawn(&row_help(world), "The tab row's help icon").await;
    assert_eq!(
        attribute_of(&row_help(world), "href").await.as_deref(),
        Some(address.as_str())
    );
}

#[then("the tab row's help icon opens another tab")]
async fn the_tab_rows_help_icon_opens_another_tab(world: &mut WebWorld) {
    drawn(&row_help(world), "The tab row's help icon").await;
    assert_eq!(
        attribute_of(&row_help(world), "target").await.as_deref(),
        Some("_blank")
    );
}

#[then(expr = "the tab row has a help icon called {string}")]
async fn the_tab_row_has_a_help_icon_called(world: &mut WebWorld, name: String) {
    has_one_link_called(&world.page().locator(".tab-row"), &name).await;
}

#[derive(Deserialize)]
struct Edges {
    top: f64,
    bottom: f64,
}

#[derive(Deserialize)]
struct IconAndBar {
    icon: Edges,
    bar: Edges,
}

#[then("the tab row's help icon is level with the tabs")]
async fn the_tab_rows_help_icon_is_level_with_the_tabs(world: &mut WebWorld) {
    drawn(&row_help(world), "The tab row's help icon").await;
    // One snapshot keeps a busy page from moving between the two measurements.
    let measuring = format!(
        r#"(() => {{
          const icon = document.querySelector(".tab-row a.dialog-help");
          const bar = document.querySelector({});
          if (icon === null || bar === null) return null;
          const iconBox = icon.getBoundingClientRect();
          const barBox = bar.getBoundingClientRect();
          return {{
            icon: {{ top: iconBox.top, bottom: iconBox.bottom }},
            bar: {{ top: barBox.top, bottom: barBox.bottom }},
          }};
        }})()"#,
        serde_json::to_string(TAB_BAR).expect("the selector written as JSON")
    );
    let page = world.page();
    let measuring = &measuring;
    retried(|| async move {
        let boxes: Option<IconAndBar> = read(
            page.evaluate::<(), Option<IconAndBar>>(measuring, None)
                .await,
            "The page could not be measured",
        )?;
        let boxes = boxes.ok_or_else(|| "One of them is not drawn.".to_owned())?;
        if boxes.icon.top >= boxes.bar.top && boxes.icon.bottom <= boxes.bar.bottom {
            Ok(())
        } else {
            Err(format!(
                "The icon runs from {} to {} and the tabs from {} to {}.",
                boxes.icon.top, boxes.icon.bottom, boxes.bar.top, boxes.bar.bottom
            ))
        }
    })
    .await;
}
