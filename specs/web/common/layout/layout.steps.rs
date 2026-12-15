//! The steps of `layout.feature`: what every page is laid out in, the banner, the site bar, the
//! footer and the panel, as the browser draws it.
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use playwright_rs::protocol::FilterOptions;
use playwright_rs::{BoundingBox, Locator};
use serde_json::{Map, Value};
use url::Url;

use crate::common_remembered_sorting_remembered_sorting::decoded;
use crate::support::languages::{CLOSES, OPENS};
use crate::support::page_reads::{self, nth};
use crate::support::site::site_told;
use crate::support::tournaments::change_tournament;
use crate::support::world::WebWorld;

const BANNER: &str = ".try-banner";

/// The box `locator` is drawn in, where it is drawn.
async fn drawn_box(locator: &Locator) -> Option<BoundingBox> {
    locator
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{} could not be measured: {failure}", locator.selector()))
}

#[then("the try website's banner is above the site bar")]
async fn the_try_websites_banner_is_above_the_site_bar(world: &mut WebWorld) {
    let above = drawn_box(&world.page().locator(BANNER)).await;
    let bar = drawn_box(&world.page().locator("header.site-bar")).await;
    let (Some(above), Some(bar)) = (above, bar) else {
        panic!("The banner or the bar is not shown.");
    };
    assert!(
        above.y + above.height <= bar.y,
        "The banner ends {} pixels down, and the bar starts at {}.",
        above.y + above.height,
        bar.y
    );
}

// Read as the browser draws them, so that a rule which no longer reaches the banner is seen, and
// not only one that was never written.
#[then("the try website's banner is black on yellow")]
async fn the_try_websites_banner_is_black_on_yellow(world: &mut WebWorld) {
    let drawn: Vec<String> = world
        .page()
        .locator(BANNER)
        .evaluate(
            "(element) => { const style = getComputedStyle(element); \
             return [style.backgroundColor, style.color]; }",
            None::<()>,
        )
        .await
        .expect("the banner's colours read");
    assert_eq!(drawn, ["rgb(255, 235, 59)", "rgb(0, 0, 0)"]);
}

// Cloudflare's web analytics ----------------------------------------------------------------------

// Looked for in the page's markup and not in what the browser fetched, so that the scenarios do
// not depend on Cloudflare being reachable from wherever they are run.
const ANALYTICS_SCRIPT: &str =
    r#"script[src="https://static.cloudflareinsights.com/beacon.min.js"]"#;

async fn count_of(world: &WebWorld, selector: &str) -> usize {
    page_reads::count_of(
        &world.page().locator(selector),
        &format!("{selector} could not be counted"),
    )
    .await
}

#[then("the page carries Cloudflare's web analytics")]
async fn the_page_carries_cloudflares_web_analytics(world: &mut WebWorld) {
    assert_eq!(count_of(world, ANALYTICS_SCRIPT).await, 1);
}

#[then("the page carries no Cloudflare web analytics")]
async fn the_page_carries_no_cloudflare_web_analytics(world: &mut WebWorld) {
    assert_eq!(count_of(world, ANALYTICS_SCRIPT).await, 0);
}

// The tournament named in the header --------------------------------------------------------------

// On the strip beneath the pinned bar rather than in it, so that it scrolls away with the page.
fn tournament_in_header(world: &WebWorld) -> Locator {
    world.page().locator(".site-names-bar .site-tournament")
}

fn site_name_in_header(world: &WebWorld) -> Locator {
    world.page().locator("header.site-bar .site-name")
}

#[then("the tournament named in the header is beneath the site's name")]
async fn the_tournament_named_in_the_header_is_beneath_the_sites_name(world: &mut WebWorld) {
    let site = drawn_box(&site_name_in_header(world)).await;
    let tournament = drawn_box(&tournament_in_header(world)).await;
    let (Some(site), Some(tournament)) = (site, tournament) else {
        panic!("One of them is not shown.");
    };
    assert!(
        tournament.y >= site.y + site.height,
        "It starts {} pixels down.",
        tournament.y
    );
}

/// The face, size and weight `found` is set in, as the browser draws it.
async fn set_in(found: &Locator) -> String {
    found
        .evaluate(
            "(element) => { const { fontFamily, fontSize, fontWeight } = \
             getComputedStyle(element); return `${fontFamily} ${fontSize} ${fontWeight}`; }",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("{} could not be read: {failure}", found.selector()))
}

#[then("the tournament named in the header is set as the site's name is")]
async fn the_tournament_named_in_the_header_is_set_as_the_sites_name_is(world: &mut WebWorld) {
    assert_eq!(
        set_in(&tournament_in_header(world)).await,
        set_in(&site_name_in_header(world)).await
    );
}

#[when("the tournament named in the header is pressed")]
async fn the_tournament_named_in_the_header_is_pressed(world: &mut WebWorld) {
    tournament_in_header(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tournament could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page it leads to loaded");
}

// The tournament's subtitle -----------------------------------------------------------------------

#[given(expr = "the tournament {string} has the subtitle:")]
async fn the_tournament_has_the_subtitle(world: &mut WebWorld, name: String, step: &Step) {
    let given = step
        .docstring
        .as_deref()
        .expect("The step gives the subtitle as a docstring.");
    // As Cucumber for JavaScript gives a docstring: without the line breaks around it.
    let subtitle = given.strip_prefix('\n').unwrap_or(given);
    let subtitle = subtitle.strip_suffix('\n').unwrap_or(subtitle);
    let mut changed = Map::new();
    changed.insert("subtitle".to_owned(), Value::String(subtitle.to_owned()));
    change_tournament(world, &name, &changed).await;
}

#[when("the page is scrolled to its bottom")]
async fn the_page_is_scrolled_to_its_bottom(world: &mut WebWorld) {
    world
        .page()
        .evaluate::<(), Value>(
            "globalThis.scrollTo(0, globalThis.document.body.scrollHeight)",
            None,
        )
        .await
        .expect("the page scrolled");
}

fn subtitle_in_header(world: &WebWorld) -> Locator {
    world.page().locator(".tournament-subtitle")
}

#[then(expr = "the header shows the subtitle {string}")]
async fn the_header_shows_the_subtitle(world: &mut WebWorld, subtitle: String) {
    let shown = subtitle_in_header(world)
        .inner_text()
        .await
        .expect("the subtitle read");
    assert_eq!(shown.trim(), subtitle);
}

#[then("the header shows no subtitle")]
async fn the_header_shows_no_subtitle(world: &mut WebWorld) {
    assert_eq!(
        subtitle_in_header(world)
            .count()
            .await
            .expect("the subtitle counted"),
        0
    );
}

#[then("the subtitle in the header is beneath the tournament named there")]
async fn the_subtitle_in_the_header_is_beneath_the_tournament_named_there(world: &mut WebWorld) {
    let tournament = drawn_box(&tournament_in_header(world)).await;
    let subtitle = drawn_box(&subtitle_in_header(world)).await;
    let (Some(tournament), Some(subtitle)) = (tournament, subtitle) else {
        panic!("One of them is not shown.");
    };
    assert!(
        subtitle.y >= tournament.y + tournament.height,
        "It starts {} pixels down.",
        subtitle.y
    );
}

/// Checks that `found` is out of sight: its last line is either above the window or under the
/// pinned bar, which stays at the top of the window while what is beneath it scrolls under it. Asked
/// of the browser at that line, rather than worked out from where the bar ends, because something
/// drawn inside the bar also ends above where the bar does, and is in sight.
pub async fn out_of_sight(found: &Locator) {
    let in_sight: bool = found
        .evaluate(
            "(element) => { const box = element.getBoundingClientRect(); \
             const x = box.left + 1; const y = box.bottom - 1; \
             if (y < 0 || y >= innerHeight || x < 0 || x >= innerWidth) return false; \
             const seen = document.elementFromPoint(x, y); \
             return seen !== null && element.contains(seen); }",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("{} could not be found: {failure}", found.selector()));
    assert!(!in_sight, "{} is in sight.", found.selector());
}

#[then("the subtitle in the header is out of sight")]
async fn the_subtitle_in_the_header_is_out_of_sight(world: &mut WebWorld) {
    out_of_sight(&subtitle_in_header(world)).await;
}

#[then("the tournament named in the header is out of sight")]
async fn the_tournament_named_in_the_header_is_out_of_sight(world: &mut WebWorld) {
    out_of_sight(&tournament_in_header(world)).await;
}

// In sight is wholly within the window: a bar that scrolled away with the page would have taken the
// site's name above its top edge.
#[then("the site's name in the header is in sight")]
async fn the_sites_name_in_the_header_is_in_sight(world: &mut WebWorld) {
    let Some(name) = drawn_box(&site_name_in_header(world)).await else {
        panic!("The site's name is not drawn.");
    };
    assert!(name.y >= 0.0, "It starts {} pixels down.", name.y);
}

#[then(expr = "the subtitle in the header draws {string} bold")]
async fn the_subtitle_in_the_header_draws_bold(world: &mut WebWorld, words: String) {
    let bold = subtitle_in_header(world)
        .locator("strong")
        .all_inner_texts()
        .await
        .expect("the subtitle read");
    assert_eq!(bold, [words]);
}

fn link_in_subtitle(world: &WebWorld, words: &str) -> Locator {
    subtitle_in_header(world)
        .locator("a")
        .filter(FilterOptions::default().has_text(words))
}

#[then(expr = "the subtitle's link {string} leads to {string}")]
async fn the_subtitles_link_leads_to(world: &mut WebWorld, words: String, href: String) {
    assert_eq!(
        link_in_subtitle(world, &words)
            .get_attribute("href")
            .await
            .expect("the link read"),
        Some(href)
    );
}

#[then(expr = "the subtitle's link {string} is marked as not vouched for")]
async fn the_subtitles_link_is_marked_as_not_vouched_for(world: &mut WebWorld, words: String) {
    let rel = link_in_subtitle(world, &words)
        .get_attribute("rel")
        .await
        .expect("the link read")
        .unwrap_or_default();
    let rel: Vec<&str> = rel.split_whitespace().collect();
    assert!(rel.contains(&"nofollow"), "It is marked {}.", rel.join(" "));
    assert!(rel.contains(&"ugc"), "It is marked {}.", rel.join(" "));
}

#[then(expr = "the subtitle in the header is a numbered list of {int} items")]
async fn the_subtitle_in_the_header_is_a_numbered_list_of_items(
    world: &mut WebWorld,
    items: usize,
) {
    assert_eq!(
        subtitle_in_header(world)
            .locator("ol > li")
            .count()
            .await
            .expect("the list counted"),
        items
    );
}

// The version in the footer -----------------------------------------------------------------------

fn version_in_footer(world: &WebWorld) -> Locator {
    world.page().locator("footer.site-footer .site-version")
}

#[given(expr = "a site running version {int}")]
async fn a_site_running_version(world: &mut WebWorld, version: u64) {
    world.base_url = site_told(&[("TEST_SITE_VERSION", &version.to_string())])
        .await
        .base_url;
}

#[given("a site running no version")]
async fn a_site_running_no_version(world: &mut WebWorld) {
    world.base_url = site_told(&[("TEST_SITE_VERSION", "none")]).await.base_url;
}

#[then(expr = "the footer carries the version {string}")]
async fn the_footer_carries_the_version(world: &mut WebWorld, version: String) {
    let carried = version_in_footer(world)
        .inner_text()
        .await
        .expect("the version read");
    let carried = carried.trim();
    assert_eq!(
        carried, version,
        "The footer carries \"{carried}\", not \"{version}\"."
    );
}

#[then("the footer carries no version")]
async fn the_footer_carries_no_version(world: &mut WebWorld) {
    assert_eq!(
        version_in_footer(world)
            .count()
            .await
            .expect("the version counted"),
        0
    );
}

// The link to report a bug in the footer ----------------------------------------------------------

fn bug_report(world: &WebWorld) -> Locator {
    world.page().locator("footer.site-footer a.report-bug")
}

/// `link`'s address, which is a mailto: whose path is who it writes to and whose subject is a
/// parameter of it.
async fn address_of(link: &Locator) -> Url {
    let href = link
        .get_attribute("href")
        .await
        .expect("the link read")
        .expect("The link has no address.");
    Url::parse(&href).unwrap_or_else(|failure| panic!("{href} is no address: {failure}"))
}

fn subject_of(address: &Url) -> Option<String> {
    address
        .query_pairs()
        .find(|(name, _)| name == "subject")
        .map(|(_, subject)| subject.into_owned())
}

#[given(expr = "a site whose administrator is {string}")]
async fn a_site_whose_administrator_is(world: &mut WebWorld, email_address: String) {
    world.base_url = site_told(&[("ADMINISTRATOR_EMAIL_ADDRESS", &email_address)])
        .await
        .base_url;
}

// Among the footer's links, which are for finding: the one that writes about a bug is asked for
// by its own steps below, and any other by its words.
async fn links_offered(world: &WebWorld) -> Vec<String> {
    let mut offered = Vec::new();
    for link in footer_links(world).all().await.expect("the links read") {
        // One that is kept from sight is not offered, whatever words it holds.
        if link.is_visible().await.expect("the link read") {
            offered.push(
                link.inner_text()
                    .await
                    .expect("the link read")
                    .trim()
                    .to_owned(),
            );
        }
    }
    offered
}

#[then(expr = "the footer offers the link {string}")]
async fn the_footer_offers_the_link(world: &mut WebWorld, words: String) {
    assert!(
        links_offered(world).await.contains(&words),
        "The footer does not offer {words}."
    );
}

#[then(expr = "the footer does not offer the link {string}")]
async fn the_footer_does_not_offer_the_link(world: &mut WebWorld, words: String) {
    assert!(
        !links_offered(world).await.contains(&words),
        "The footer offers {words}."
    );
}

#[then(expr = "the bug report is addressed to {string}")]
async fn the_bug_report_is_addressed_to(world: &mut WebWorld, email_address: String) {
    let address = address_of(&bug_report(world)).await;
    assert_eq!(address.scheme(), "mailto");
    assert_eq!(decoded(address.path()), email_address);
}

#[then(expr = "the bug report has the subject {string}")]
async fn the_bug_report_has_the_subject(world: &mut WebWorld, subject: String) {
    let address = address_of(&bug_report(world)).await;
    assert_eq!(subject_of(&address), Some(subject));
}

#[then("the bug report link is in the test locale")]
async fn the_bug_report_link_is_in_the_test_locale(world: &mut WebWorld) {
    let shown = bug_report(world).inner_text().await.expect("the link read");
    let shown = shown.trim();
    assert!(
        shown.starts_with(OPENS) && shown.ends_with(CLOSES),
        "{shown}"
    );
}

// The administrator's name in the footer's copyright line -----------------------------------------

fn name_in_copyright(world: &WebWorld, name: &str) -> Locator {
    world
        .page()
        .locator("footer.site-footer .copyright a")
        .filter(FilterOptions::default().has_text(name))
}

/// The name as an address, a mailto: as the bug report's is, found by the name it shows.
async fn name_address(world: &WebWorld, name: &str) -> Url {
    let link = name_in_copyright(world, name);
    assert_eq!(
        link.count().await.expect("the copyright read"),
        1,
        "The copyright does not link {name}."
    );
    address_of(&link).await
}

#[then(expr = "the name {string} in the copyright writes to {string}")]
async fn the_name_in_the_copyright_writes_to(
    world: &mut WebWorld,
    name: String,
    email_address: String,
) {
    let address = name_address(world, &name).await;
    assert_eq!(address.scheme(), "mailto");
    assert_eq!(decoded(address.path()), email_address);
}

#[then(expr = "the name {string} in the copyright has the subject {string}")]
async fn the_name_in_the_copyright_has_the_subject(
    world: &mut WebWorld,
    name: String,
    subject: String,
) {
    let address = name_address(world, &name).await;
    assert_eq!(subject_of(&address), Some(subject));
}

#[then(expr = "the name {string} in the copyright is announced as {string}")]
async fn the_name_in_the_copyright_is_announced_as(
    world: &mut WebWorld,
    name: String,
    announced: String,
) {
    assert_eq!(
        name_in_copyright(world, &name)
            .get_attribute("aria-label")
            .await
            .expect("the link read"),
        Some(announced)
    );
}

// Where the footer's links are --------------------------------------------------------------------

fn footer_links(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("footer.site-footer .site-footer-links a")
}

async fn box_of(locator: &Locator, what: &str) -> BoundingBox {
    drawn_box(locator)
        .await
        .unwrap_or_else(|| panic!("{what} is not on the page."))
}

// A pixel or two either way is a rounding of where a box starts, not a place.
fn near(one: f64, other: f64) -> bool {
    (one - other).abs() <= 2.0
}

#[then("the footer's links are beneath the donation and the copyright")]
async fn the_footers_links_are_beneath_the_donation_and_the_copyright(world: &mut WebWorld) {
    let bar = box_of(
        &world.page().locator("footer.site-footer .site-footer-bar"),
        "The footer's first row",
    )
    .await;
    assert_eq!(
        footer_links(world)
            .count()
            .await
            .expect("the links counted"),
        4
    );
    for link in footer_links(world).all().await.expect("the links read") {
        let found = box_of(&link, "A link").await;
        assert!(
            found.y >= bar.y + bar.height - 2.0,
            "A link starts {} down, above the end of the first row at {}.",
            found.y,
            bar.y + bar.height
        );
    }
}

#[then("the footer's links are side by side")]
async fn the_footers_links_are_side_by_side(world: &mut WebWorld) {
    // By the middle of each and not the top, since a link that is as tall as a thumb needs
    // (home_screen_link.feature) is centred in the row with the shorter ones, and starts above
    // them without being on a row of its own.
    let mut tops = Vec::new();
    for link in footer_links(world).all().await.expect("the links read") {
        let found = box_of(&link, "A link").await;
        tops.push(found.y + found.height / 2.0);
    }
    assert_eq!(tops.len(), 4);
    assert!(
        tops.iter().all(|top| near(*top, tops[0])),
        "The links start {tops:?} down."
    );
}

#[then(regex = r#"^the (first|second|third|fourth) footer link is "([^"]*)"$"#)]
async fn the_footer_link_is(world: &mut WebWorld, place: String, words: String) {
    let at = ["first", "second", "third", "fourth"]
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows");
    let shown = nth(&footer_links(world), at)
        .inner_text()
        .await
        .expect("the link read");
    assert_eq!(shown.trim(), words);
}

#[then("the footer's links end where the theme choice ends")]
async fn the_footers_links_end_where_the_theme_choice_ends(world: &mut WebWorld) {
    let last = box_of(&footer_links(world).last(), "The last link").await;
    let choice = box_of(
        &world
            .page()
            .locator("footer.site-footer .site-footer-theme > *")
            .last(),
        "The theme choice",
    )
    .await;
    assert!(
        near(last.x + last.width, choice.x + choice.width),
        "The links end at {} and the choice at {}.",
        last.x + last.width,
        choice.x + choice.width
    );
}

#[then("the theme choice is beneath the footer's links")]
async fn the_theme_choice_is_beneath_the_footers_links(world: &mut WebWorld) {
    let last = box_of(&footer_links(world).last(), "The last link").await;
    let choice = box_of(
        &world
            .page()
            .locator("footer.site-footer .site-footer-theme"),
        "The theme choice",
    )
    .await;
    assert!(
        choice.y >= last.y + last.height - 2.0,
        "The theme choice starts {} down, and the last link ends at {}.",
        choice.y,
        last.y + last.height
    );
}

// Where the panel is, against the window ----------------------------------------------------------

fn panel(world: &WebWorld) -> Locator {
    world.page().locator("main > .page > .panel")
}

/// How far in from the panel's own edge its text starts: its border and padding.
async fn text_inset_of(locator: &Locator) -> f64 {
    locator
        .evaluate(
            "(element) => { const style = getComputedStyle(element); \
             return parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft); }",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("{} could not be read: {failure}", locator.selector()))
}

#[then("the panel starts at the left edge of the window")]
async fn the_panel_starts_at_the_left_edge_of_the_window(world: &mut WebWorld) {
    let found = box_of(&panel(world), "The panel").await;
    assert!(
        near(found.x, 0.0),
        "The panel starts {} pixels in.",
        found.x
    );
}

#[then("the panel ends at the right edge of the window")]
async fn the_panel_ends_at_the_right_edge_of_the_window(world: &mut WebWorld) {
    let found = box_of(&panel(world), "The panel").await;
    let width = world
        .page()
        .evaluate::<(), f64>("window.innerWidth", None)
        .await
        .expect("the window's width read");
    assert!(
        near(found.x + found.width, width),
        "The panel ends {} pixels short.",
        width - found.x - found.width
    );
}

#[then("the panel does not start at the left edge of the window")]
async fn the_panel_does_not_start_at_the_left_edge_of_the_window(world: &mut WebWorld) {
    let found = box_of(&panel(world), "The panel").await;
    assert!(found.x > 2.0, "The panel starts at the left edge.");
}

#[then(expr = "the panel's text starts no more than {int} pixels in")]
async fn the_panels_text_starts_no_more_than_pixels_in(world: &mut WebWorld, most: u32) {
    let found = box_of(&panel(world), "The panel").await;
    let held = text_inset_of(&panel(world)).await;
    assert!(
        found.x + held <= f64::from(most),
        "The text starts {} in.",
        found.x + held
    );
}

// Its text is where its padding and border end, which is not the box's own edge.
#[then("the panel's text starts where the site name starts")]
async fn the_panels_text_starts_where_the_site_name_starts(world: &mut WebWorld) {
    let found = box_of(&panel(world), "The panel").await;
    let held = text_inset_of(&panel(world)).await;
    let name = box_of(&site_name_in_header(world), "The site name").await;
    assert!(
        near(found.x + held, name.x),
        "The text starts at {}, the site name at {}.",
        found.x + held,
        name.x
    );
}
