//! The lists of tournaments as a reader finds them, in `support/on_pages/tournament_lists.rs`: its
//! rows.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::browsing::page_reads::nth;
use super::super::super::world::WebWorld;
use cucumber::then;
use playwright_rs::Locator;

use super::{headings, list, read, row_of, words};

#[then(
    regex = r#"^the (first|second|third|fourth) column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is "(.*)"$"#
)]
async fn the_nth_column_is(world: &mut WebWorld, which: String, name: String, column: String) {
    assert_eq!(
        words(&nth(&headings(world, &name), ordinal(&which))).await,
        column
    );
}

#[then(
    regex = r"^the (first|second|third|fourth) column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) has no heading$"
)]
async fn the_nth_column_has_no_heading(world: &mut WebWorld, which: String, name: String) {
    assert_eq!(
        words(&nth(&headings(world, &name), ordinal(&which))).await,
        ""
    );
}

// Asked of the heading and of the first row, since a column left out is left out of both, and a
// heading kept over cells that are gone, or the reverse, would leave the others under the wrong
// words.
#[then(
    regex = r"^the country's column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is (not )?shown$"
)]
async fn the_countrys_column_is_shown(world: &mut WebWorld, name: String, not: String) {
    let flags = list(world, &name).locator(".tournament-flag");
    assert!(
        read(flags.count().await, "The flags could not be counted") >= 2,
        "The {name} have no flags' column to ask after."
    );
    assert_eq!(
        read(
            flags.first().is_visible().await,
            "The flags could not be seen"
        ),
        not.is_empty()
    );
    assert_eq!(
        read(
            flags.nth(1).is_visible().await,
            "The flags could not be seen"
        ),
        not.is_empty()
    );
}

#[then(
    regex = r"^the (first|second|third|fourth) column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) cannot be pressed$"
)]
async fn the_nth_column_cannot_be_pressed(world: &mut WebWorld, which: String, name: String) {
    let count = read(
        nth(&headings(world, &name), ordinal(&which))
            .locator("a")
            .count()
            .await,
        "The heading could not be read",
    );
    assert_eq!(count, 0);
}

#[then(
    regex = r#"^"(.*)" is dated "(.*)" in the (recent results|upcoming tournaments|visited tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn is_dated(world: &mut WebWorld, tournament: String, dated: String, name: String) {
    let found = read(
        row_of(world, &name, &tournament)
            .locator(".tournament-dates")
            .text_content()
            .await,
        "The dates could not be read",
    );
    assert_eq!(found.as_deref(), Some(dated.as_str()));
}

fn flag_of(world: &WebWorld, name: &str, tournament: &str) -> Locator {
    row_of(world, name, tournament).locator(".tournament-flag img")
}

// The picture the flag is, as the site serves it, under whatever name it is given to be kept by.
#[then(
    regex = r#"^"(.*)" shows the flag of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn shows_the_flag_of(world: &mut WebWorld, tournament: String, code: String, name: String) {
    let shown = read(
        flag_of(world, &name, &tournament)
            .get_attribute("src")
            .await,
        "The flag could not be read",
    )
    .unwrap_or_default();
    assert!(
        shown.contains(&format!("/images/famfamfam/flags/{code}.")),
        "The flag shown is {shown}."
    );
}

fn sport_of(world: &WebWorld, name: &str, tournament: &str) -> Locator {
    row_of(world, name, tournament).locator(".tournament-sport")
}

// Read as the reader sees it, so that a column the stylesheet hides counts as not shown.
#[then(
    regex = r#"^"(.*)" shows the sport "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn shows_the_sport(world: &mut WebWorld, tournament: String, code: String, name: String) {
    let shown = sport_of(world, &name, &tournament);
    assert!(
        read(shown.is_visible().await, "The sport could not be seen"),
        "The sport is not shown."
    );
    assert_eq!(
        read(shown.inner_text().await, "The sport could not be read"),
        code
    );
}

// Named by the hue the badge's background works out to, so that the scenario says "blue" and the
// stylesheet stays free to choose which blue, in light or in dark.
fn hue_range(colour: &str) -> (f64, f64) {
    match colour {
        "orange" => (10.0, 45.0),
        "green" => (80.0, 150.0),
        "teal" => (160.0, 200.0),
        "blue" => (205.0, 250.0),
        "purple" => (255.0, 300.0),
        _ => (0.0, 0.0),
    }
}

fn hue_of(rgb: &str) -> f64 {
    let numbers = regex::Regex::new(r"\d+(\.\d+)?").expect("the pattern");
    let mut channels = numbers
        .find_iter(rgb)
        .take(3)
        .map(|found| found.as_str().parse::<f64>().unwrap_or(0.0));
    let r = channels.next().unwrap_or(0.0);
    let g = channels.next().unwrap_or(0.0);
    let b = channels.next().unwrap_or(0.0);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    #[expect(
        clippy::float_cmp,
        reason = "the same channel read twice is the same number"
    )]
    if high == low {
        return 0.0;
    }
    let spread = high - low;
    #[expect(
        clippy::float_cmp,
        reason = "which channel is highest, read as it was found"
    )]
    let hue = if high == r {
        ((g - b) / spread) % 6.0
    } else if high == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    };
    (hue * 60.0 + 360.0) % 360.0
}

#[then(
    regex = r#"^"(.*)" shows its sport on (orange|green|teal|blue|purple) in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn shows_its_sport_on(
    world: &mut WebWorld,
    tournament: String,
    colour: String,
    name: String,
) {
    let background: String = read(
        sport_of(world, &name, &tournament)
            .locator(".sport-code")
            .evaluate("(badge) => getComputedStyle(badge).backgroundColor", ())
            .await,
        "The sport's colour could not be read",
    );
    let hue = hue_of(&background);
    let (from, to) = hue_range(&colour);
    assert!(
        hue >= from && hue <= to,
        "The sport is on {background}, a hue of {}.",
        hue.round()
    );
}

#[then(
    regex = r#"^"(.*)" does not show its sport in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn does_not_show_its_sport(world: &mut WebWorld, tournament: String, name: String) {
    assert!(
        !read(
            sport_of(world, &name, &tournament).is_visible().await,
            "The sport could not be seen"
        ),
        "The sport is shown."
    );
}

#[then(
    regex = r#"^the flag of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is named "(.*)"$"#
)]
async fn the_flag_of_is_named(
    world: &mut WebWorld,
    tournament: String,
    name: String,
    country: String,
) {
    let named = read(
        row_of(world, &name, &tournament)
            .locator(".tournament-flag a")
            .get_attribute("aria-label")
            .await,
        "The flag could not be read",
    );
    assert_eq!(named.as_deref(), Some(country.as_str()));
}

#[then(
    regex = r#"^the name of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is a link$"#
)]
async fn the_name_of_is_a_link(world: &mut WebWorld, tournament: String, listed: String) {
    let name = row_of(world, &listed, &tournament).locator(".tournament-name");
    let element: String = read(
        name.evaluate("(element) => element.localName", ()).await,
        "The name could not be read",
    );
    assert_eq!(element, "a");
    assert!(
        read(
            name.get_attribute("href").await,
            "The name could not be read"
        )
        .is_some(),
        "It leads nowhere."
    );
}

#[then(
    regex = r#"^the row of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) holds (\d+) links?$"#
)]
async fn the_row_of_holds_links(
    world: &mut WebWorld,
    tournament: String,
    name: String,
    count: usize,
) {
    let found = read(
        row_of(world, &name, &tournament).locator("a").count().await,
        "The links could not be counted",
    );
    assert_eq!(found, count);
}

#[then(
    regex = r#"^the row of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is at least (\d+) pixels tall$"#
)]
async fn the_row_of_is_at_least_pixels_tall(
    world: &mut WebWorld,
    tournament: String,
    name: String,
    least: f64,
) {
    let place = read(
        row_of(world, &name, &tournament).bounding_box().await,
        "The row could not be measured",
    )
    .expect("The row is not on the page.");
    assert!(place.height >= least, "It is {} pixels tall.", place.height);
}
