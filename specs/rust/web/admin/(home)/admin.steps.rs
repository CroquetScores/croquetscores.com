//! The steps of the admin as a whole (`admin.feature`): what it says, where its panel and footer
//! are, and what its tab is called. The TypeScript is `specs/web/admin/(home)/admin.steps.ts`.
use cucumber::then;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::attached;
use crate::support::languages::{CLOSES, OPENS};
use crate::support::marks::unmarked_within;
use crate::support::world::WebWorld;

// Once the admin has drawn a heading, which every screen of it has, whether it is the screen
// asked for or what is said in its place: until then there are no words of the admin's to read.
#[then("every word in the admin's content is in the test locale")]
async fn every_word_in_the_admins_content_is_in_the_test_locale(world: &mut WebWorld) {
    world
        .page()
        .locator("main h1")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The admin drew no heading: {failure}"));
    let stray = unmarked_within(world, "main", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the admin came from elsewhere: {stray:?}"
    );
}

/// How far across the page the first of `selector` starts, to the nearest pixel.
///
/// # Panics
///
/// Where nothing on the page is `selector`, or it is not drawn.
async fn left_of(world: &WebWorld, selector: &str) -> f64 {
    let found = world.page().locator(selector);
    attached(&found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("\"{selector}\" could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("Nothing on the page is \"{selector}\"."))
        .x
        .round()
}

// The text rather than the panel's edge, since that is what the bars line up with (LAYOUT.md
// section 3). Where there is no panel there is no text in one, and the step times out waiting
// for it, which is the failure wanted.
#[then("the site name starts at the same left edge as the text in the panel")]
async fn the_site_name_starts_at_the_same_left_edge_as_the_text_in_the_panel(world: &mut WebWorld) {
    let site_name = left_of(world, "header .site-name").await;
    let text = left_of(world, ".panel > :first-child").await;
    assert!(
        (site_name - text).abs() < f64::EPSILON,
        "The site name starts {site_name} pixels across and the text in the panel {text}."
    );
}

#[then("the footer reaches the bottom of the window")]
async fn the_footer_reaches_the_bottom_of_the_window(world: &mut WebWorld) {
    let footer = world.page().locator("footer");
    attached(&footer).await;
    let found = footer
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The footer could not be measured: {failure}"))
        .expect("The page has no footer.");
    let height = f64::from(
        world
            .page()
            .viewport_size()
            .expect("the window has a size")
            .height,
    );
    let ends = (found.y + found.height).round();
    assert!(
        ends >= height,
        "The footer ends {ends} pixels down a window {height} tall."
    );
}

async fn title(world: &WebWorld) -> String {
    world
        .page()
        .title()
        .await
        .unwrap_or_else(|failure| panic!("The tab's name could not be read: {failure}"))
}

// The name of the site in the tab, which is the page's own name and never the words of the
// language, so it is read as it stands. Nothing in the tab but the site's name and what comes
// after says it is the admin.
#[then(expr = "the tab names the site {string}")]
async fn the_tab_names_the_site(world: &mut WebWorld, site_name: String) {
    let title = title(world).await;
    assert!(title.contains(&site_name), "The tab says \"{title}\".");
}

// The admin's own word in the tab, after the site's name, which is nobody's language and so is
// not marked.
#[then("the tab names the admin in the test locale")]
async fn the_tab_names_the_admin_in_the_test_locale(world: &mut WebWorld) {
    let title = title(world).await;
    let admin = format!("{OPENS}Admin{CLOSES}");
    assert!(title.ends_with(&admin), "The tab says \"{title}\".");
}
