//! The header's navigation: the menu behind its button on a narrow window, the links it offers,
//! the sections bar, and the account's group. The TypeScript was
//! `specs/web/public/navigation/navigation.steps.ts`.
use std::time::Duration;

use cucumber::{then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::Viewport;

use crate::support::matching::exactly;
use crate::support::menu_link::menu_link;
use crate::support::page_reads::count_of;
use crate::support::press_outside::press_outside;
use crate::support::world::WebWorld;

// Named rather than left as "header summary" and "header a": the header also holds the account
// menu, which has a summary and links of its own, and a step about the primary navigation that
// lands on the first match in the page is one the order of the markup decides.
const MENU_BUTTON: &str = "header details.menu > summary";

fn link(label: &str) -> String {
    menu_link(label)
}

fn section(label: &str) -> String {
    format!(r#".site-sections a:text-is("{label}")"#)
}

fn found(world: &WebWorld, selector: &str) -> Locator {
    world.page().locator(selector)
}

// The first element the selector finds, as Playwright's page reads a selector it is handed in the
// TypeScript steps, rather than a locator's insistence on there being only one.
async fn is_visible(world: &WebWorld, selector: &str) -> bool {
    found(world, selector)
        .first()
        .is_visible()
        .await
        .unwrap_or_else(|failure| {
            panic!("Whether {selector} is shown could not be read: {failure}")
        })
}

async fn attribute_of(world: &WebWorld, selector: &str, name: &str) -> Option<String> {
    found(world, selector)
        .first()
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("The {name} of {selector} could not be read: {failure}"))
}

async fn evaluated<T: serde::de::DeserializeOwned>(world: &WebWorld, expression: &str) -> T {
    world
        .page()
        .evaluate::<(), T>(expression, None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked {expression}: {failure}"))
}

async fn wait(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

#[when(expr = "the window is made {int} pixels wide and {int} pixels tall")]
async fn the_window_is_made_pixels_wide_and_pixels_tall(
    world: &mut WebWorld,
    width: u32,
    height: u32,
) {
    world
        .page()
        .set_viewport_size(Viewport { width, height })
        .await
        .unwrap_or_else(|failure| panic!("The window could not be made that size: {failure}"));
}

// Whether the menu is open is what the script decides, so it is read from the element rather
// than from what can be seen, which a stylesheet decides too.
async fn menu_is_open(world: &WebWorld) -> bool {
    attribute_of(world, "header details.menu", "open")
        .await
        .is_some()
}

// A function waited for in the page is blocked by the page's policy on scripts. Reading the
// attribute through Playwright keeps the wait outside the page's scripts.
async fn wait_for_menu(world: &WebWorld, open: bool) {
    for _ in 0..300 {
        if menu_is_open(world).await == open {
            return;
        }
        wait(100).await;
    }
    panic!("The menu did not {}.", if open { "open" } else { "shut" });
}

#[then("the menu is open")]
async fn the_menu_is_open(world: &mut WebWorld) {
    wait_for_menu(world, true).await;
}

#[then("the menu is shut")]
async fn the_menu_is_shut(world: &mut WebWorld) {
    wait_for_menu(world, false).await;
}

#[when("the page outside the menu is pressed")]
async fn the_page_outside_the_menu_is_pressed(world: &mut WebWorld) {
    press_outside(world).await;
}

// Scrolling ----------------------------------------------------------------------------------

const PANEL: &str = "header details.menu .menu-panel";

#[then("the menu's panel ends within the window")]
async fn the_menus_panel_ends_within_the_window(world: &mut WebWorld) {
    let panel = found(world, PANEL)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The panel could not be measured: {failure}"));
    let size = world.page().viewport_size();
    let (Some(panel), Some(size)) = (panel, size) else {
        panic!("There is no panel to measure.");
    };
    assert!(
        panel.y + panel.height <= f64::from(size.height),
        "The panel ends at {}, below the window's {}.",
        panel.y + panel.height,
        size.height
    );
}

// The wheel is turned where the pointer is, so the pointer is put first on the panel's middle or
// at the window's left edge, which the panel, being at the right, does not reach.
async fn turn_wheel(world: &WebWorld, pixels: i32, over: bool) {
    let size = world
        .page()
        .viewport_size()
        .expect("The page has no viewport.");
    let mouse = world.page().mouse();
    if over {
        let panel = found(world, PANEL)
            .bounding_box()
            .await
            .unwrap_or_else(|failure| panic!("The panel could not be measured: {failure}"))
            .expect("There is no panel to turn the wheel over.");
        mouse
            .move_to(
                panel.x + panel.width / 2.0,
                panel.y + panel.height / 2.0,
                None,
            )
            .await
            .unwrap_or_else(|failure| panic!("The pointer could not be moved: {failure}"));
    } else {
        mouse
            .move_to(2.0, f64::from(size.height) / 2.0, None)
            .await
            .unwrap_or_else(|failure| panic!("The pointer could not be moved: {failure}"));
    }
    mouse
        .wheel(0.0, f64::from(pixels))
        .await
        .unwrap_or_else(|failure| panic!("The wheel could not be turned: {failure}"));
}

#[when(expr = "the wheel is turned {int} pixels down over the menu")]
async fn the_wheel_is_turned_pixels_down_over_the_menu(world: &mut WebWorld, pixels: i32) {
    turn_wheel(world, pixels, true).await;
}

#[when(expr = "the wheel is turned {int} pixels down beside the menu")]
async fn the_wheel_is_turned_pixels_down_beside_the_menu(world: &mut WebWorld, pixels: i32) {
    turn_wheel(world, pixels, false).await;
}

// Read again on a timer rather than waited for in the page, which never returned here when it was
// the first thing asked after the wheel was turned, though the panel had moved by then.
#[then("the menu has been scrolled")]
async fn the_menu_has_been_scrolled(world: &mut WebWorld) {
    let scrolled = format!(r#"document.querySelector("{PANEL}").scrollTop > 0"#);
    for _ in 0..50 {
        if evaluated::<bool>(world, &scrolled).await {
            return;
        }
        wait(100).await;
    }
    panic!("The menu's panel was not scrolled.");
}

#[then("the page has been scrolled")]
async fn the_page_has_been_scrolled(world: &mut WebWorld) {
    for _ in 0..50 {
        if evaluated::<bool>(world, "window.scrollY > 0").await {
            return;
        }
        wait(100).await;
    }
    panic!("The page was not scrolled.");
}

// Scrolling is not instant, so a page that is to stay where it was is given a moment in which to
// show that it did not.
#[then("the page has not been scrolled")]
async fn the_page_has_not_been_scrolled(world: &mut WebWorld) {
    wait(300).await;
    assert_eq!(evaluated::<f64>(world, "window.scrollY").await, 0.0);
}

// The heading is not a link, so pressing it is pressing the panel and nothing the panel would do.
#[when("the account group's heading is pressed")]
async fn the_account_groups_heading_is_pressed(world: &mut WebWorld) {
    found(world, &format!("{GROUP} .menu-account-heading"))
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be pressed: {failure}"));
}

#[then(expr = "the link {string} is visible")]
async fn the_link_is_visible(world: &mut WebWorld, label: String) {
    assert!(
        is_visible(world, &link(&label)).await,
        "The link {label} is not visible."
    );
}

#[then(expr = "the link {string} is not visible")]
async fn the_link_is_not_visible(world: &mut WebWorld, label: String) {
    assert!(
        !is_visible(world, &link(&label)).await,
        "The link {label} is visible."
    );
}

#[then("the menu button is visible")]
async fn the_menu_button_is_visible(world: &mut WebWorld) {
    assert!(
        is_visible(world, MENU_BUTTON).await,
        "The menu button is not visible."
    );
}

#[then("the menu button is not visible")]
async fn the_menu_button_is_not_visible(world: &mut WebWorld) {
    assert!(
        !is_visible(world, MENU_BUTTON).await,
        "The menu button is visible."
    );
}

#[then(expr = "the link {string} is at least {int} pixels tall")]
async fn the_link_is_at_least_pixels_tall(world: &mut WebWorld, label: String, height: u32) {
    let measured = found(world, &link(&label))
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The link {label} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("The link {label} has no box to measure."));
    assert!(
        measured.height >= f64::from(height),
        "The link {label} is {} pixels tall, and wanted {height}.",
        measured.height.round()
    );
}

#[then(expr = "the section {string} is visible")]
async fn the_section_is_visible(world: &mut WebWorld, label: String) {
    assert!(
        is_visible(world, &section(&label)).await,
        "The section {label} is not visible."
    );
}

#[then(expr = "the section {string} is marked as current")]
async fn the_section_is_marked_as_current(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute_of(world, &section(&label), "aria-current")
            .await
            .as_deref(),
        Some("page")
    );
}

#[then(expr = "the section {string} is not marked as current")]
async fn the_section_is_not_marked_as_current(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute_of(world, &section(&label), "aria-current").await,
        None
    );
}

#[then(regex = r"^(\d+) sections? (?:is|are) marked as current$")]
async fn sections_are_marked_as_current(world: &mut WebWorld, count: usize) {
    assert_eq!(
        count_of(
            &found(world, r#".site-sections a[aria-current="page"]"#),
            "The page could not be read"
        )
        .await,
        count
    );
}

// What the navigation offers -----------------------------------------------------------------

// Every link in it, in the order it offers them, whether or not the menu is open: what is offered
// is the same either way.
async fn offered(world: &WebWorld) -> Vec<String> {
    found(world, ".menu-links a")
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The navigation could not be read: {failure}"))
}

#[then(regex = r#"^the (first|second|third|fourth) link in the navigation is "([^"]*)"$"#)]
async fn the_link_in_the_navigation_is(world: &mut WebWorld, which: String, label: String) {
    let at = ["first", "second", "third", "fourth"]
        .iter()
        .position(|&each| each == which)
        .expect("a place");
    assert_eq!(offered(world).await.get(at), Some(&label));
}

#[then(expr = "the navigation holds {int} links")]
async fn the_navigation_holds_links(world: &mut WebWorld, count: usize) {
    assert_eq!(offered(world).await.len(), count);
}

// A picture in the link, with the word kept for those who cannot see it, so the link is found by
// its word all the same.
#[then(expr = "the link {string} is drawn as a picture")]
async fn the_link_is_drawn_as_a_picture(world: &mut WebWorld, label: String) {
    assert_eq!(
        count_of(
            &found(world, &format!("{} svg", link(&label))),
            "The page could not be read"
        )
        .await,
        1
    );
}

#[then(expr = "the link {string} leads to {string}")]
async fn the_link_leads_to(world: &mut WebWorld, label: String, address: String) {
    assert_eq!(
        attribute_of(world, &link(&label), "href").await,
        Some(address)
    );
}

// How the page being read is marked ----------------------------------------------------------

#[then(expr = "the link {string} is marked as the page being read")]
async fn the_link_is_marked_as_the_page_being_read(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute_of(world, &link(&label), "aria-current")
            .await
            .as_deref(),
        Some("page")
    );
}

#[then(expr = "the link {string} is not marked as the page being read")]
async fn the_link_is_not_marked_as_the_page_being_read(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute_of(world, &link(&label), "aria-current").await,
        None
    );
}

// What the stylesheet draws the link `label` with, found by its place among the navigation's
// links and read as an expression, as the other steps read what they run in the page.
async fn drawn(world: &WebWorld, label: &str, property: &str) -> String {
    let at = offered(world)
        .await
        .iter()
        .position(|each| each == label)
        .unwrap_or_else(|| panic!("The navigation has no link {label}."));
    evaluated(
        world,
        &format!(
            r#"getComputedStyle(document.querySelectorAll(".menu-links a")[{at}]).{property}"#
        ),
    )
    .await
}

#[then(expr = "the link {string} is on black")]
async fn the_link_is_on_black(world: &mut WebWorld, label: String) {
    assert_eq!(
        drawn(world, &label, "backgroundColor").await,
        "rgb(0, 0, 0)"
    );
}

// The colour a current section is drawn on, read off one drawn for the purpose as the section bar
// draws it, since the page being read need have no sections of its own: the home page's are
// years, and none of them is current.
#[then(expr = "the link {string} is on the colour the current section is on")]
async fn the_link_is_on_the_colour_the_current_section_is_on(world: &mut WebWorld, label: String) {
    let section: String = evaluated(
        world,
        r#"(() => {
        const bar = document.createElement("nav");
        bar.className = "site-sections";
        const current = bar.appendChild(document.createElement("a"));
        current.setAttribute("aria-current", "page");
        document.body.appendChild(bar);
        const colour = getComputedStyle(current).backgroundColor;
        bar.remove();
        return colour;
      })()"#,
    )
    .await;
    assert_eq!(drawn(world, &label, "backgroundColor").await, section);
}

#[then(expr = "the link {string} is not underlined")]
async fn the_link_is_not_underlined(world: &mut WebWorld, label: String) {
    assert!(
        !drawn(world, &label, "textDecorationLine")
            .await
            .contains("underline"),
        "{label} is underlined."
    );
}

// The account, behind the button -------------------------------------------------------------

// The group is found by its own class and not by "nav" or "ul", which the navigation beside it is
// also made of.
const GROUP: &str = ".menu-account";

#[then("the account menu is visible")]
async fn the_account_menu_is_visible(world: &mut WebWorld) {
    assert!(
        is_visible(world, "details.account-menu").await,
        "The account menu is not visible."
    );
}

#[then("the account menu is not visible")]
async fn the_account_menu_is_not_visible(world: &mut WebWorld) {
    assert!(
        !is_visible(world, "details.account-menu").await,
        "The account menu is visible."
    );
}

#[then("the account group is visible")]
async fn the_account_group_is_visible(world: &mut WebWorld) {
    assert!(
        is_visible(world, GROUP).await,
        "The account group is not visible."
    );
}

#[then("the account group is not visible")]
async fn the_account_group_is_not_visible(world: &mut WebWorld) {
    assert!(
        !is_visible(world, GROUP).await,
        "The account group is visible."
    );
}

#[then(expr = "the account group is headed {string}")]
async fn the_account_group_is_headed(world: &mut WebWorld, heading: String) {
    let said = found(world, &format!("{GROUP} .menu-account-heading"))
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(said.as_deref().map(str::trim), Some(heading.as_str()));
}

// The item's words exactly, any character in them that a pattern would read as more than itself
// escaped (`exactly`).
fn account_item(world: &WebWorld, item: &str) -> Locator {
    found(world, &format!("{GROUP} a >> {}", exactly(item)))
}

#[then(expr = "the account group offers {string} at {string}")]
async fn the_account_group_offers_at(world: &mut WebWorld, item: String, path: String) {
    let offering = account_item(world, &item);
    assert_eq!(
        count_of(&offering, "The page could not be read").await,
        1,
        "The group does not offer {item}."
    );
    let href = offering
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("Where {item} leads could not be read: {failure}"));
    assert_eq!(href, Some(path));
}

#[then(expr = "the account group does not offer {string}")]
async fn the_account_group_does_not_offer(world: &mut WebWorld, item: String) {
    assert_eq!(
        count_of(&account_item(world, &item), "The page could not be read").await,
        0
    );
}

#[then("the account group offers a button to sign out")]
async fn the_account_group_offers_a_button_to_sign_out(world: &mut WebWorld) {
    assert_eq!(
        count_of(
            &found(world, &format!("{GROUP} form button")),
            "The page could not be read"
        )
        .await,
        1
    );
}

#[then(expr = "the account group's form posts to {string}")]
async fn the_account_groups_form_posts_to(world: &mut WebWorld, path: String) {
    assert_eq!(
        attribute_of(world, &format!("{GROUP} form"), "action").await,
        Some(path)
    );
}

#[then(expr = "the account group's {string} is at least {int} pixels tall")]
async fn the_account_groups_is_at_least_pixels_tall(
    world: &mut WebWorld,
    item: String,
    height: u32,
) {
    let measured = account_item(world, &item)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{item} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{item} has no box to measure."));
    assert!(
        measured.height >= f64::from(height),
        "{item} is {} pixels tall, and wanted {height}.",
        measured.height.round()
    );
}
