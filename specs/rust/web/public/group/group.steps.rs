//! A group's Summary and tests, offered above the heading of the group's page and of each of its
//! tests' pages (`group.feature`, `test.feature`). The TypeScript steps are
//! `specs/web/public/group/group.steps.ts`.
use cucumber::then;
use playwright_rs::Locator;

use crate::support::world::WebWorld;

const PLACES: [&str; 3] = ["first", "second", "third"];

fn links(world: &WebWorld) -> Locator {
    world.page().locator("main .group-links a")
}

fn link_to(world: &WebWorld, label: &str) -> Locator {
    world
        .page()
        .locator(format!(r#"main .group-links a:text-is("{label}")"#))
}

// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn attribute(found: &Locator, name: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("The link's {name} could not be read: {failure}"))
}

#[then(regex = r#"^the (first|second|third) of the group's links is "(.*)"$"#)]
async fn the_nth_of_the_groups_links_is(world: &mut WebWorld, which: String, label: String) {
    let place = PLACES
        .iter()
        .position(|&named| named == which)
        .expect("a place named");
    let index = i32::try_from(place).expect("a small place");
    assert_eq!(said(&links(world).nth(index)).await, label);
}

#[then(expr = "the group offers {int} links")]
async fn the_group_offers_links(world: &mut WebWorld, count: usize) {
    let found = links(world).count().await.expect("the links counted");
    assert_eq!(found, count);
}

// Asked once the page's heading is there, so that links looked for too soon are not taken for
// none.
#[then("the group offers no links")]
async fn the_group_offers_no_links(world: &mut WebWorld) {
    world
        .page()
        .locator("main h1")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page has no heading: {failure}"));
    let found = links(world).count().await.expect("the links counted");
    assert_eq!(found, 0);
}

#[then(expr = "the group's link {string} leads to {string}")]
async fn the_groups_link_leads_to(world: &mut WebWorld, label: String, href: String) {
    assert_eq!(attribute(&link_to(world, &label), "href").await, Some(href));
}

#[then(expr = "the group's link {string} is marked as the one being read")]
async fn the_groups_link_is_marked_as_the_one_being_read(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute(&link_to(world, &label), "aria-current").await,
        Some("page".to_owned())
    );
}

#[then(expr = "the group's link {string} is not marked as the one being read")]
async fn the_groups_link_is_not_marked_as_the_one_being_read(world: &mut WebWorld, label: String) {
    assert_eq!(
        attribute(&link_to(world, &label), "aria-current").await,
        None
    );
}
