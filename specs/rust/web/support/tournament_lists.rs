//! What the pages that list a website's tournaments share, as their scenarios say it: the home
//! page's two lists (`home.feature`) and a year's (`year.feature`), each a table, narrowed together
//! by a filter, with the years there are tournaments in as the secondary navigation. Here rather
//! than beside either feature's steps because both say the same words, and two definitions of the
//! same words leave cucumber unable to choose between them. The TypeScript harness's is
//! `specs/web/support/tournamentLists.ts`.
//!
//! A list is named as a scenario names it, "recent results" or "year's tournaments", and every
//! step that names one names it from the same alternatives, written out in each step's pattern
//! since a pattern is a literal here and cannot be put together from parts.
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::{
    AriaRole, BoundingBox, FilterOptions, GetByRoleOptions, Locator, SelectOption, WaitForOptions,
    WaitForState,
};
use serde_json::{Value, json};

use super::evaluate_with::evaluate_with;
use super::marks::unmarked_within;
use super::ordinals::ordinal;
use super::world::WebWorld;

// The pages are drawn by the server, with no scripting, so what is read is there once the page
// has loaded: nothing here waits for it to be drawn again.

// Each list by the words a scenario names it by, and the name the page gives it.
fn list_named(name: &str) -> &'static str {
    match name {
        "recent results" => "recent",
        "upcoming tournaments" => "upcoming",
        "year's tournaments"
        | "days' tournaments"
        | "sport's tournaments"
        | "found tournaments" => "tournaments",
        "found competitions" => "competitions",
        // The tournaments a device has visited, which the home page lists
        // (visited_tournaments.feature).
        "visited tournaments" => "visited",
        _ => panic!("There is no list called the {name}."),
    }
}

/// The list a scenario names, as "recent results" or "year's tournaments", as the page draws it.
///
/// # Panics
///
/// Where there is no list called that, or the scenario has no browser.
pub fn list(world: &WebWorld, name: &str) -> Locator {
    world.page().locator(format!(
        r#"main section.tournament-list[data-list="{}"]"#,
        list_named(name)
    ))
}

/// The rows of the list a scenario names.
///
/// # Panics
///
/// Where there is no list called that, or the scenario has no browser.
pub fn rows(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator("tbody tr")
}

// A step's reading of the page, which fails with what could not be read.
fn read<T>(result: playwright_rs::Result<T>, what: &str) -> T {
    result.unwrap_or_else(|failure| panic!("{what}: {failure}"))
}

// The place a step counts from, as Playwright counts.
fn nth(found: &Locator, at: usize) -> Locator {
    found.nth(i32::try_from(at).expect("a place on the page"))
}

// The words exactly, rather than any row whose name holds them: "Open" is in every tournament's
// name in these scenarios. Written as Playwright reads a pattern in a selector, with the
// characters a pattern gives a meaning to escaped as the TypeScript harness escapes them.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for character in words.chars() {
        if ".*+?^${}()|[]\\".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    format!("/^{escaped}$/")
}

fn row_of(world: &WebWorld, name: &str, tournament: &str) -> Locator {
    rows(world, name).filter(FilterOptions::default().has(world.page().locator(format!(
        ".tournament-name >> internal:has-text={}",
        exactly(tournament)
    ))))
}

// Every cell of the heading row, the flags' among them, which has no heading.
fn headings(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator("thead tr > *")
}

// A column's heading by its words, which follow the arrow where it has one. The words are a
// pattern, as the TypeScript harness writes them into one.
fn heading_of(world: &WebWorld, name: &str, column: &str) -> Locator {
    headings(world, name).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!("a >> internal:has-text=/{column}$/")),
        ),
    )
}

async fn words(heading: &Locator) -> String {
    let said = read(
        heading.text_content().await,
        "The heading could not be read",
    )
    .unwrap_or_default();
    said.strip_prefix(['↑', '↓'])
        .unwrap_or(&said)
        .trim()
        .to_owned()
}

// Followed, and waited on until the page it leads to has loaded, so that the next step reads
// that page.
async fn follow(world: &WebWorld, link: &Locator) {
    read(link.click(None).await, "It would not be pressed");
    read(
        world.page().wait_for_load_state(None).await,
        "The page never loaded",
    );
    settled(world).await;
}

/// Waits until nothing on the page is busy. A month's table on a year's page is loaded or sorted
/// in place, without the page being loaded again, and is busy until its answer is in; more than
/// one can be at once, which is why this counts and does not wait for one element to go.
///
/// # Panics
///
/// Where the page cannot be asked, or the scenario has no browser.
pub async fn settled(world: &WebWorld) {
    let busy = world.page().locator(r#"[aria-busy="true"]"#);
    while read(
        busy.count().await,
        "The page could not be asked what is busy",
    ) > 0
    {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

// Pressed where the reader would press it, in the middle of what they can see, rather than on
// whatever element is there: a row's link reaches over the whole of it, so it is the link that is
// pressed wherever on the row that is, but for its flag's, which is above it. Waited on until the
// browser has left the page, since a press made with the mouse is not waited on as a link clicked
// is.
async fn press_at(world: &WebWorld, found: &Locator) {
    // Brought to the middle of the window first, where the pinned bar is not over it: where the
    // page was left depends on how long it is, and a press made at coordinates goes to whatever is
    // there, the bar included. Jumped to rather than scrolled to, so that it has stopped moving
    // when it is measured.
    read(
        found
            .evaluate::<Value, ()>(
                r#"(element) => { element.scrollIntoView({ block: "center", behavior: "instant" }); }"#,
                None,
            )
            .await,
        "It could not be brought into view",
    );
    let place = box_of(found).await;
    let x = place.x + place.width / 2.0;
    let y = place.y + place.height / 2.0;
    // Something laid over it would take the press, so that is said, rather than left to show as a
    // page that never changed.
    let reached: bool = read(
        found
            .evaluate(
                "(element, at) => { const top = document.elementFromPoint(at.x, at.y); \
                 return top !== null && element.contains(top); }",
                Some(json!({ "x": x, "y": y })),
            )
            .await,
        "The page could not be asked what is over it",
    );
    assert!(reached, "Something is over it, where it would be pressed.");
    let from = world.page().url();
    read(
        world.page().mouse().click(x, y, None).await,
        "It would not be pressed",
    );
    // As long as Playwright waits for a page by default, before saying the browser never left.
    let until = Instant::now() + Duration::from_secs(30);
    while world.page().url() == from {
        assert!(
            Instant::now() <= until,
            "The browser never left {from} when it was pressed."
        );
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    read(
        world.page().wait_for_load_state(None).await,
        "The page never loaded",
    );
}

// The tournaments there are ------------------------------------------------------------------

// Opening it ---------------------------------------------------------------------------------

#[when("the page is opened again at its address")]
async fn the_page_is_opened_again_at_its_address(world: &mut WebWorld) {
    let address = world.page().url();
    read(
        world.page().goto(&address, None).await,
        "The page would not open again",
    );
}

// What the reader does -----------------------------------------------------------------------

#[given(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
#[when(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
async fn the_column_is_pressed(world: &mut WebWorld, column: String, name: String) {
    follow(world, &heading_of(world, &name, &column).locator("a")).await;
}

#[when(
    regex = r"^the (first|second|third|fourth) column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"
)]
async fn the_nth_column_is_pressed(world: &mut WebWorld, which: String, name: String) {
    follow(
        world,
        &nth(&headings(world, &name), ordinal(&which)).locator("a"),
    )
    .await;
}

// The parts of a row a reader can press, by what a scenario calls them.
fn part(name: &str) -> &'static str {
    match name {
        "date" => ".tournament-dates",
        "name" => ".tournament-name",
        "flag" => ".tournament-flag img",
        _ => panic!("A row has no part called its {name}."),
    }
}

#[given(
    regex = r#"^the (date|name|flag) of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
#[when(
    regex = r#"^the (date|name|flag) of "(.*)" in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is pressed$"#
)]
async fn the_part_of_is_pressed(
    world: &mut WebWorld,
    which: String,
    tournament: String,
    name: String,
) {
    press_at(
        world,
        &row_of(world, &name, &tournament).locator(part(&which)),
    )
    .await;
}

// The filter's lists by what each narrows by, whatever language its label is in.
fn filter_field(world: &WebWorld, field: &str) -> Locator {
    world
        .page()
        .locator(format!(r#"form.tournament-filter select[name="{field}"]"#))
}

#[given(regex = r#"^"(.*)" is chosen as the (country|region|sport)$"#)]
#[when(regex = r#"^"(.*)" is chosen as the (country|region|sport)$"#)]
async fn is_chosen_as_the(world: &mut WebWorld, choice: String, field: String) {
    read(
        filter_field(world, &field)
            .select_option(SelectOption::Label(choice.clone()), None)
            .await,
        &format!("{choice} could not be chosen as the {field}"),
    );
}

const YEARS_SHOWN: &str = "nav.years .years-row > ul";

#[given("the drop-down list of years is pressed")]
#[when("the drop-down list of years is pressed")]
async fn the_drop_down_list_of_years_is_pressed(world: &mut WebWorld) {
    read(
        world
            .page()
            .locator(format!("{YEARS_SHOWN} details > summary"))
            .filter(FilterOptions::default().visible(true))
            .click(None)
            .await,
        "The drop-down list of years would not be pressed",
    );
}

// Wherever the reader can see it: a tab, or in the drop-down list once it is open.
fn year_link(world: &WebWorld, year: i32) -> Locator {
    world
        .page()
        .locator(format!(
            "{YEARS_SHOWN} a >> internal:has-text={}",
            exactly(&year.to_string())
        ))
        .filter(FilterOptions::default().visible(true))
}

#[when(expr = "the year {int} is pressed")]
async fn the_year_is_pressed(world: &mut WebWorld, year: i32) {
    follow(world, &year_link(world, year)).await;
}

// What the page says -------------------------------------------------------------------------

#[then(regex = r#"^the content has (the|no) heading "(.*)"$"#)]
async fn the_content_has_the_heading(world: &mut WebWorld, which: String, heading: String) {
    let count = read(
        world
            .page()
            .locator("main")
            .get_by_role(
                AriaRole::Heading,
                Some(
                    GetByRoleOptions::default()
                        .name(heading.clone())
                        .exact(true),
                ),
            )
            .count()
            .await,
        "The headings could not be counted",
    );
    assert_eq!(count, usize::from(which == "the"), "{heading}");
}

#[then(
    regex = r#"^"(.*)" is (not )?in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn is_in_the(world: &mut WebWorld, tournament: String, not: String, name: String) {
    let count = read(
        row_of(world, &name, &tournament).count().await,
        "The rows could not be counted",
    );
    assert_eq!(count, usize::from(not.is_empty()), "{tournament}");
}

#[then(
    regex = r#"^the (first|second|third) of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is "(.*)"$"#
)]
async fn the_nth_of_is(world: &mut WebWorld, which: String, name: String, tournament: String) {
    let found = read(
        nth(&rows(world, &name), ordinal(&which))
            .locator(".tournament-name")
            .text_content()
            .await,
        "The row could not be read",
    );
    assert_eq!(found.as_deref(), Some(tournament.as_str()));
}

fn say_none(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator(".tournament-list-none")
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) say there are none$"
)]
async fn say_there_are_none(world: &mut WebWorld, name: String) {
    let count = read(
        say_none(world, &name).count().await,
        "The list could not be read",
    );
    assert_eq!(count, 1);
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) do not say there are none$"
)]
async fn do_not_say_there_are_none(world: &mut WebWorld, name: String) {
    let count = read(
        say_none(world, &name).count().await,
        "The list could not be read",
    );
    assert_eq!(count, 0);
}

// Its rows -----------------------------------------------------------------------------------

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
    #[allow(
        clippy::float_cmp,
        reason = "the same channel read twice is the same number"
    )]
    if high == low {
        return 0.0;
    }
    let spread = high - low;
    #[allow(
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
            .evaluate(
                "(badge) => getComputedStyle(badge).backgroundColor",
                None::<()>,
            )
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
        name.evaluate("(element) => element.localName", None::<()>)
            .await,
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

// Sorting ------------------------------------------------------------------------------------

fn announced(how: &str) -> &'static str {
    match how {
        "ascending" | "smallest" => "ascending",
        "descending" | "largest" => "descending",
        _ => panic!("A column is not sorted {how}."),
    }
}

#[then(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is (?:marked|announced) as sorted (?:from the )?(smallest|largest|ascending|descending)$"#
)]
async fn the_column_is_marked_as_sorted(
    world: &mut WebWorld,
    column: String,
    name: String,
    how: String,
) {
    let sorted = read(
        heading_of(world, &name, &column)
            .get_attribute("aria-sort")
            .await,
        "The heading could not be read",
    );
    assert_eq!(sorted.as_deref(), Some(announced(&how)));
}

#[then(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is not marked as sorted$"#
)]
async fn the_column_is_not_marked_as_sorted(world: &mut WebWorld, column: String, name: String) {
    let sorted = read(
        heading_of(world, &name, &column)
            .get_attribute("aria-sort")
            .await,
        "The heading could not be read",
    );
    assert_eq!(sorted, None);
}

#[then(
    regex = r"^no column of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is marked as sorted$"
)]
async fn no_column_is_marked_as_sorted(world: &mut WebWorld, name: String) {
    let count = read(
        headings(world, &name)
            .and_(&world.page().locator("[aria-sort]"))
            .count()
            .await,
        "The headings could not be counted",
    );
    assert_eq!(count, 0);
}

async fn arrow_of(world: &WebWorld, name: &str, column: &str) -> Option<char> {
    let said = read(
        heading_of(world, name, column).text_content().await,
        "The heading could not be read",
    )
    .unwrap_or_default();
    said.trim()
        .chars()
        .next()
        .filter(|first| ['↑', '↓'].contains(first))
}

#[then(
    regex = r#"^the heading "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) begins with an arrow pointing (up|down)$"#
)]
async fn the_heading_begins_with_an_arrow(
    world: &mut WebWorld,
    column: String,
    name: String,
    way: String,
) {
    assert_eq!(
        arrow_of(world, &name, &column).await,
        Some(if way == "up" { '↑' } else { '↓' })
    );
}

#[then(
    regex = r#"^the heading "(.*)" of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) has no arrow$"#
)]
async fn the_heading_has_no_arrow(world: &mut WebWorld, column: String, name: String) {
    assert_eq!(arrow_of(world, &name, &column).await, None);
}

// The filter ---------------------------------------------------------------------------------

async fn offered_in(world: &WebWorld, field: &str) -> Vec<String> {
    let found = filter_field(world, field);
    if read(found.count().await, "The filter could not be read") == 0 {
        return Vec::new();
    }
    read(
        found
            .locator(r#"option:not([value=""])"#)
            .all_text_contents()
            .await,
        "The choices could not be read",
    )
}

#[then(regex = r#"^"(.*)" is (not )?offered as a (country|region|sport)$"#)]
async fn is_offered_as_a(world: &mut WebWorld, choice: String, not: String, field: String) {
    let offered = offered_in(world, &field).await;
    assert_eq!(
        offered.contains(&choice),
        not.is_empty(),
        "The {field}s offered are {offered:?}."
    );
}

// The one place a page is drawn again by a script: the regions follow the country as it is
// chosen, from a list fetched once, so these two wait for it.
#[given(regex = r#"^"(.*)" is soon offered as a region$"#)]
#[then(regex = r#"^"(.*)" is soon offered as a region$"#)]
async fn is_soon_offered_as_a_region(world: &mut WebWorld, choice: String) {
    read(
        filter_field(world, "region")
            .get_by_role(
                AriaRole::Option,
                Some(GetByRoleOptions::default().name(choice.clone()).exact(true)),
            )
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .build(),
            )
            .await,
        &format!("{choice} was never offered as a region"),
    );
}

#[then("no region is soon offered")]
async fn no_region_is_soon_offered(world: &mut WebWorld) {
    read(
        filter_field(world, "region")
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Detached)
                    .build(),
            )
            .await,
        "The regions are still offered",
    );
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) country offered is "(.*)"$"#
)]
async fn the_nth_country_offered_is(world: &mut WebWorld, which: String, country: String) {
    let offered = offered_in(world, "country").await;
    assert_eq!(offered.get(ordinal(&which)), Some(&country));
}

#[then(regex = r"^the country list has (\d+) lines? drawn in it$")]
async fn the_country_list_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    let found = read(
        filter_field(world, "country").locator("hr").count().await,
        "The lines could not be counted",
    );
    assert_eq!(found, count);
}

#[then("no region is offered")]
async fn no_region_is_offered(world: &mut WebWorld) {
    assert_eq!(offered_in(world, "region").await, Vec::<String>::new());
}

#[then(regex = r"^the notice about tournaments before November 2026 is (not )?shown$")]
async fn the_notice_about_tournaments_before_november_2026_is_shown(
    world: &mut WebWorld,
    not: String,
) {
    let count = read(
        world
            .page()
            .locator(".tournament-filter-notice")
            .count()
            .await,
        "The notice could not be looked for",
    );
    assert_eq!(count, usize::from(not.is_empty()));
}

// Not even the list to choose one from, as on a sport's own page.
#[then("no sport is offered")]
async fn no_sport_is_offered(world: &mut WebWorld) {
    let count = read(
        filter_field(world, "sport").count().await,
        "The filter could not be read",
    );
    assert_eq!(count, 0);
}

// The years ----------------------------------------------------------------------------------

#[then(expr = "the year {int} is visible")]
async fn the_year_is_visible(world: &mut WebWorld, year: i32) {
    let count = read(
        year_link(world, year).count().await,
        "The years could not be read",
    );
    assert_eq!(count, 1);
}

#[then("no year is marked as chosen")]
async fn no_year_is_marked_as_chosen(world: &mut WebWorld) {
    assert!(
        read(
            world
                .page()
                .locator(format!("{YEARS_SHOWN} a"))
                .count()
                .await,
            "The years could not be read"
        ) > 0,
        "No year is offered."
    );
    let count = read(
        world
            .page()
            .locator("nav.years [aria-current]")
            .count()
            .await,
        "The years could not be read",
    );
    assert_eq!(count, 0);
}

#[then("no section bar is shown")]
async fn no_section_bar_is_shown(world: &mut WebWorld) {
    let count = read(
        world.page().locator(".site-sections").count().await,
        "The section bar could not be looked for",
    );
    assert_eq!(count, 0);
}

// How it is laid out -------------------------------------------------------------------------

/// Where `found` is drawn, and how big it is.
///
/// # Panics
///
/// Where it is not on the page, or cannot be measured.
pub async fn box_of(found: &Locator) -> BoundingBox {
    read(found.bounding_box().await, "It could not be measured").expect("It is not on the page.")
}

async fn drawn_as(found: &Locator, property: &str) -> String {
    read(
        found
            .evaluate(
                "(element, name) => getComputedStyle(element).getPropertyValue(name)",
                Some(property),
            )
            .await,
        &format!("Its {property} could not be read"),
    )
}

fn secondary(world: &WebWorld) -> Locator {
    world.page().locator("nav.site-sections")
}

#[then(
    regex = r"^the column headings of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) are on the colour the secondary navigation is on$"
)]
async fn the_column_headings_are_on_the_colour_of_the_secondary_navigation(
    world: &mut WebWorld,
    name: String,
) {
    let bar = drawn_as(&secondary(world), "background-color").await;
    for heading in read(
        headings(world, &name).all().await,
        "The headings could not be read",
    ) {
        assert_eq!(drawn_as(&heading, "background-color").await, bar);
    }
}

#[then(
    regex = r"^the column headings of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) are in the colour the secondary navigation's words are in$"
)]
async fn the_column_headings_are_in_the_colour_of_the_secondary_navigations_words(
    world: &mut WebWorld,
    name: String,
) {
    let words = drawn_as(&secondary(world).locator("a").first(), "color").await;
    for heading in read(
        headings(world, &name).locator("a").all().await,
        "The headings could not be read",
    ) {
        assert_eq!(drawn_as(&heading, "color").await, words);
    }
}

async fn row_colour(world: &WebWorld, name: &str, which: &str) -> String {
    drawn_as(&nth(&rows(world, name), ordinal(which)), "background-color").await
}

#[then(
    regex = r"^the (second|third) of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) is (not )?on the colour the first is on$"
)]
async fn the_nth_is_on_the_colour_the_first_is_on(
    world: &mut WebWorld,
    which: String,
    name: String,
    not: String,
) {
    let first = row_colour(world, &name, "first").await;
    let other = row_colour(world, &name, &which).await;
    assert_eq!(other == first, not.is_empty(), "Both are on {first}.");
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions) have no lines between their cells$"
)]
async fn have_no_lines_between_their_cells(world: &mut WebWorld, name: String) {
    // Every side of every cell read at once, since one question of the page for each would take
    // longer than a step is given on a busy machine.
    let cells = list(world, &name).locator("th, td");
    assert!(
        read(cells.count().await, "The cells could not be counted") > 0,
        "There are no cells."
    );
    let lined: Vec<String> = read(
        cells
            .evaluate_all(
                r#"(cells) => cells.flatMap((cell) =>
                  ["top", "right", "bottom", "left"].filter(
                    (side) => getComputedStyle(cell).getPropertyValue(`border-${side}-width`) !== "0px",
                  ),
                )"#,
                None::<()>,
            )
            .await,
        "The cells could not be read",
    );
    assert!(
        lined.is_empty(),
        "Cells have lines on their {}.",
        lined.join(", ")
    );
}

// Its words ----------------------------------------------------------------------------------

// A tournament's name is what its manager called it, and its dates are numbers and the months the
// browser names, so neither is in a catalogue to be marked. Nor is a region's name, which is kept
// as it was recorded.
#[then("every word in the page's content but the tournaments' own is in the test locale")]
async fn every_word_but_the_tournaments_own_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(
        world,
        "main",
        &[
            ".tournament-name",
            ".tournament-dates",
            r#"select[name="region"] option:not([value=""])"#,
            // The months of a year's page and the heading over a month's table are named by the
            // browser's own calendar, as the dates' months are.
            ".year-month-toggle",
            ".year-month-body h2",
            // A sport's code, as AC is, is a code and no word of any language.
            ".tournament-sport",
            // The script that follows a row's link is code, which is not read.
            "script",
            // What is said where scripting is off is in the page as text and not as markup, so a
            // page with scripting on holds it unread.
            "noscript",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}"
    );
}

// How heavy the row is set -------------------------------------------------------------------

// The weight of what the reader reads of the row, which is its dates and its name, as the browser
// works it out. Bold is 700 or more, which the weight of an ordinary row never reaches, so that a
// row is one or the other.
async fn weights_of(world: &WebWorld, tournament: &str, name: &str) -> Vec<f64> {
    let listed = list_named(name);
    let at = read(
        rows(world, name)
            .locator(".tournament-name")
            .all_text_contents()
            .await,
        "The names could not be read",
    )
    .iter()
    .position(|each| each == tournament)
    .unwrap_or_else(|| panic!("{tournament} is not in the {name}."));
    let selector = format!(r#"main section.tournament-list[data-list="{listed}"] tbody tr"#);
    // The selector and the position reach the page as data and are never spliced into code.
    evaluate_with(
        world.page(),
        r#"({ selector, at }) => [...document.querySelectorAll(selector)[at].querySelectorAll(".tournament-dates, .tournament-name")].map((element) => Number(getComputedStyle(element).fontWeight))"#,
        &json!({ "selector": selector, "at": at }),
    )
    .await
}

#[then(
    regex = r#"^"(.*)" is bold in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments)$"#
)]
async fn is_bold_in_the(world: &mut WebWorld, tournament: String, name: String) {
    let weights = weights_of(world, &tournament, &name).await;
    assert_eq!(weights.len(), 2);
    for weight in weights {
        assert!(weight >= 700.0, "{weight}");
    }
}

#[then(
    regex = r#"^"(.*)" is not bold in the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|days' tournaments|found tournaments|found competitions)$"#
)]
async fn is_not_bold_in_the(world: &mut WebWorld, tournament: String, name: String) {
    let weights = weights_of(world, &tournament, &name).await;
    assert_eq!(weights.len(), 2);
    for weight in weights {
        assert!(weight < 700.0, "{weight}");
    }
}

// The filter's fields by what each is chosen by, as tall as the browser draws them. A field is a
// list or a day, whichever its name is for. Waited for first, as Playwright for JavaScript's
// boundingBox waits for its element, where playwright-rs's answers at once that there is none.
async fn filter_field_height(world: &WebWorld, field: &str) -> f64 {
    let found = world.page().locator(format!(
        r#".tournament-filter select[name="{field}"], .tournament-filter input[name="{field}"]"#
    ));
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The filter has no {field}: {failure}"));
    read(
        found.bounding_box().await,
        &format!("The filter's {field} could not be measured"),
    )
    .unwrap_or_else(|| panic!("The filter has no {field}."))
    .height
}

#[then(regex = r"^the filter's (country|region|sport|From|To) is at least (\d+) pixels tall$")]
async fn the_filters_field_is_at_least_pixels_tall(
    world: &mut WebWorld,
    field: String,
    least: f64,
) {
    let height = filter_field_height(world, &field.to_lowercase()).await;
    assert!(height >= least, "{height} is shorter.");
}

#[then(regex = r"^the filter's (From|To|sport|region) is as tall as its country$")]
async fn the_filters_field_is_as_tall_as_its_country(world: &mut WebWorld, field: String) {
    let one = filter_field_height(world, &field.to_lowercase()).await;
    let other = filter_field_height(world, "country").await;
    assert!(
        (one - other).abs() < 1.0,
        "{one} is not as tall as {other}."
    );
}
