//! The section bar of a tournament's page and its competitions' pages, in a real browser. The
//! admin draws the bar once it knows the competitions, so every step waits for it before looking:
//! a bar looked at too soon is not yet there, and would read as one with nothing in it.
//!
//! Whether a section is marked as the page being read is asked as the public side's section bar
//! is (`navigation.steps.rs`), since it is the same bar. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/TournamentSections.steps.ts`.
use cucumber::then;
use playwright_rs::BoundingBox;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::attached;
use crate::support::world::WebWorld;

const BAR: &str = "nav.site-sections";

fn section(label: &str) -> String {
    format!(r#"{BAR} a:text-is("{label}")"#)
}

async fn drawn(world: &WebWorld) {
    world
        .page()
        .locator(BAR)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The section bar is not drawn: {failure}"));
}

// Measured once it is on the page, since Playwright for Rust does not wait for it before it
// measures, as Playwright for TypeScript does.
async fn box_of(world: &WebWorld, label: &str) -> BoundingBox {
    drawn(world).await;
    let found = world.page().locator(section(label));
    attached(&found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The section {label} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("The section {label} is not laid out."))
}

#[then(expr = "the section {string} is at least {int} pixels tall")]
async fn the_section_is_at_least_pixels_tall(world: &mut WebWorld, label: String, pixels: u32) {
    let found = box_of(world, &label).await;
    assert!(
        found.height >= f64::from(pixels),
        "The section {label} is {} pixels tall, and wanted {pixels}.",
        found.height.round()
    );
}

#[then(expr = "the section {string} is at most {int} pixels wide")]
async fn the_section_is_at_most_pixels_wide(world: &mut WebWorld, label: String, pixels: u32) {
    let found = box_of(world, &label).await;
    assert!(
        found.width <= f64::from(pixels),
        "The section {label} is {} pixels wide, and wanted at most {pixels}.",
        found.width.round()
    );
}
