//! The steps of `account_menu.feature`: the menu of a signed-in reader's account, as the browser
//! shows it.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{ClickOptions, Position};

use crate::support::languages::{CLOSES, OPENS};
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::press_outside::press_outside;
use crate::support::world::WebWorld;

// Where the account menu's way out leads.
const SIGN_OUT_PATH: &str = "/account/sign-out";

const MENU: &str = "details.account-menu";

fn menu_of(world: &WebWorld) -> Locator {
    world.page().locator(MENU)
}

/// What the menu offers, by what each item says: a link's words, or the sign-out button's.
async fn offered(world: &WebWorld) -> Vec<String> {
    menu_of(world)
        .locator(".account-menu-links a, .account-menu-links button")
        .all_text_contents()
        .await
        .expect("the menu read")
        .iter()
        .map(|each| each.trim().to_owned())
        .collect()
}

// The menu, pressed ------------------------------------------------------------------------------

#[given("the account menu is pressed")]
#[when("the account menu is pressed")]
async fn the_account_menu_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator(format!("{MENU} > summary"))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The account menu could not be pressed: {failure}"));
}

#[when("the page outside the account menu is pressed")]
async fn the_page_outside_the_account_menu_is_pressed(world: &mut WebWorld) {
    press_outside(world).await;
}

// The corner of the panel, since its middle is an item and pressing one follows it.
#[when("the account menu's panel is pressed")]
async fn the_account_menus_panel_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator(format!("{MENU} .account-menu-links"))
        .click(
            ClickOptions::builder()
                .position(Position { x: 1.0, y: 1.0 })
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The menu's panel could not be pressed: {failure}"));
}

// A details element carries open as an attribute, which is "" when it is there and nothing when
// it is not: read as an attribute rather than through the DOM, as the other steps here read the
// page.
async fn is_open(world: &WebWorld) -> bool {
    menu_of(world)
        .get_attribute("open")
        .await
        .expect("the menu read")
        .is_some()
}

#[then("the account menu is open")]
async fn the_account_menu_is_open(world: &mut WebWorld) {
    assert!(is_open(world).await, "The account menu is closed.");
}

#[then("the account menu is closed")]
async fn the_account_menu_is_closed(world: &mut WebWorld) {
    assert!(!is_open(world).await, "The account menu is open.");
}

// Where it is, and what it shows -----------------------------------------------------------------

// The bar carries one item for an account, the menu, so nothing of an account's is in the
// navigation beside it.
#[then(expr = "the primary navigation does not offer {string}")]
async fn the_primary_navigation_does_not_offer(world: &mut WebWorld, item: String) {
    let offers: Vec<String> = world
        .page()
        .locator(".menu-links a")
        .all_text_contents()
        .await
        .expect("the navigation read")
        .iter()
        .map(|each| each.trim().to_owned())
        .collect();
    assert!(
        !offers.contains(&item),
        "The navigation offers {}.",
        offers.join(", ")
    );
}

#[then("the account menu shows a person")]
async fn the_account_menu_shows_a_person(world: &mut WebWorld) {
    assert_eq!(
        menu_of(world)
            .locator("summary svg.person")
            .count()
            .await
            .expect("the menu read"),
        1
    );
}

// What it offers ---------------------------------------------------------------------------------

/// The one item whose words are these, so that a step naming an item by what it says lands on it
/// rather than on whatever comes first. Read as a pattern, as the TypeScript harness reads it.
fn item_for(world: &WebWorld, item: &str) -> Locator {
    menu_of(world).locator(format!(
        ".account-menu-links a >> internal:has-text={}",
        pattern_in_selector(&format!("^{item}$"))
    ))
}

#[then(expr = "the menu offers {string} at {string}")]
async fn the_menu_offers_at(world: &mut WebWorld, item: String, path: String) {
    let link = item_for(world, &item);
    assert_eq!(
        link.count().await.expect("the menu read"),
        1,
        "The menu does not offer {item}."
    );
    assert_eq!(
        link.get_attribute("href").await.expect("the item read"),
        Some(path)
    );
}

#[then(expr = "the menu does not offer {string}")]
async fn the_menu_does_not_offer(world: &mut WebWorld, item: String) {
    let items = offered(world).await;
    assert!(
        !items.contains(&item),
        "The menu offers {}.",
        items.join(", ")
    );
}

// Which of the menu's pages is being read --------------------------------------------------------

#[then(expr = "the menu marks {string} as the page being read")]
async fn the_menu_marks_as_the_page_being_read(world: &mut WebWorld, item: String) {
    assert_eq!(
        item_for(world, &item)
            .get_attribute("aria-current")
            .await
            .expect("the item read")
            .as_deref(),
        Some("page")
    );
}

#[then(expr = "the menu does not mark {string} as the page being read")]
async fn the_menu_does_not_mark_as_the_page_being_read(world: &mut WebWorld, item: String) {
    assert_eq!(
        item_for(world, &item)
            .get_attribute("aria-current")
            .await
            .expect("the item read"),
        None
    );
}

#[then("the menu marks nothing as the page being read")]
async fn the_menu_marks_nothing_as_the_page_being_read(world: &mut WebWorld) {
    let marked = menu_of(world).locator(".account-menu-links [aria-current]");
    let count = marked.count().await.expect("the menu read");
    assert_eq!(
        count,
        0,
        "The menu marks {}.",
        marked
            .all_text_contents()
            .await
            .expect("the menu read")
            .join(", ")
    );
}

// Signing out ------------------------------------------------------------------------------------

fn sign_out_button(world: &WebWorld) -> Locator {
    menu_of(world).locator(".account-menu-links form button")
}

#[then("the menu offers a button to sign out")]
async fn the_menu_offers_a_button_to_sign_out(world: &mut WebWorld) {
    assert_eq!(
        sign_out_button(world).count().await.expect("the menu read"),
        1
    );
}

#[then("the menu offers no link to sign out")]
async fn the_menu_offers_no_link_to_sign_out(world: &mut WebWorld) {
    let all = menu_of(world)
        .locator(".account-menu-links a")
        .all()
        .await
        .expect("the menu read");
    let mut links = Vec::new();
    for each in all {
        links.push(each.get_attribute("href").await.expect("the link read"));
    }
    assert!(
        !links
            .iter()
            .any(|link| link.as_deref() == Some(SIGN_OUT_PATH)),
        "The menu links to {SIGN_OUT_PATH}: {links:?}"
    );
}

#[then("the form the button is in asks to post")]
async fn the_form_the_button_is_in_asks_to_post(world: &mut WebWorld) {
    let method = menu_of(world)
        .locator(".account-menu-links form")
        .get_attribute("method")
        .await
        .expect("the form read");
    assert_eq!(
        method.map(|method| method.to_lowercase()).as_deref(),
        Some("post")
    );
}

#[then(expr = "the form the button is in posts to {string}")]
async fn the_form_the_button_is_in_posts_to(world: &mut WebWorld, path: String) {
    let action = menu_of(world)
        .locator(".account-menu-links form")
        .get_attribute("action")
        .await
        .expect("the form read");
    assert_eq!(action, Some(path));
}

// Its words --------------------------------------------------------------------------------------

async fn hidden_name(world: &WebWorld) -> String {
    menu_of(world)
        .locator("summary .visually-hidden")
        .text_content()
        .await
        .expect("the menu's name read")
        .unwrap_or_default()
}

#[then("every word in the account menu is in the test locale")]
async fn every_word_in_the_account_menu_is_in_the_test_locale(world: &mut WebWorld) {
    let mut words = offered(world).await;
    words.push(hidden_name(world).await);
    let stray: Vec<String> = words
        .into_iter()
        .filter(|each| !(each.starts_with(OPENS) && each.ends_with(CLOSES)))
        .collect();
    assert_eq!(
        stray,
        Vec::<String>::new(),
        "Words in the menu came from elsewhere."
    );
}

#[then("the account menu is named in the test locale for a reader who cannot see it")]
async fn the_account_menu_is_named_in_the_test_locale_for_a_reader_who_cannot_see_it(
    world: &mut WebWorld,
) {
    let named = hidden_name(world).await;
    assert!(
        named.starts_with(OPENS) && named.ends_with(CLOSES),
        "The menu is named {named}."
    );
}

/// What the stylesheet draws the item `item` with, found by its place among the menu's links and
/// read as an expression, as the other steps read what they run in the page.
async fn drawn_item(world: &WebWorld, item: &str, property: &str) -> String {
    let items = ".account-menu-links a";
    let at = menu_of(world)
        .locator(items)
        .all_text_contents()
        .await
        .expect("the menu read")
        .iter()
        .position(|each| each == item)
        .unwrap_or_else(|| panic!("The menu has no item {item}."));
    world
        .page()
        .evaluate::<(), String>(
            &format!(
                r#"getComputedStyle(document.querySelectorAll(".account-menu {items}")[{at}]).{property}"#
            ),
            None,
        )
        .await
        .expect("the page asked how the item is drawn")
}

#[then(expr = "the menu shows {string} on black")]
async fn the_menu_shows_on_black(world: &mut WebWorld, item: String) {
    assert_eq!(
        drawn_item(world, &item, "backgroundColor").await,
        "rgb(0, 0, 0)"
    );
}

#[then(expr = "the menu does not underline {string}")]
async fn the_menu_does_not_underline(world: &mut WebWorld, item: String) {
    assert!(
        !drawn_item(world, &item, "textDecorationLine")
            .await
            .contains("underline"),
        "{item} is underlined."
    );
}
