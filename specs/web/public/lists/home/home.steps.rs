//! What is the home page's own. What its lists share with a year's is said in
//! `specs/web/support/on_pages/tournament_lists.rs`.
use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, Cookie, Locator};
use serde_json::json;

use crate::support::browsing::evaluate_with::evaluate_with;
use crate::support::on_pages::modal_dialog::pattern_in_selector;
use crate::support::on_pages::tournament_lists::{box_of, list, rows};
use crate::support::world::WebWorld;

/// `pairs` written as a query, as `URLSearchParams` writes one.
fn query_of(pairs: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}

async fn opened(world: &WebWorld, query: &str) {
    world
        .page()
        .goto(&format!("{}/?{query}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The home page would not open: {failure}"));
}

#[given(regex = r#"^the home page is opened for the (country|sport) "(.*)"$"#)]
#[when(regex = r#"^the home page is opened for the (country|sport) "(.*)"$"#)]
async fn the_home_page_is_opened_for_the(world: &mut WebWorld, chosen: String, code: String) {
    opened(world, &query_of(&[(&chosen, &code)])).await;
}

#[given(regex = r#"^the home page is opened asking to remember the (country|sport) "(.*)"$"#)]
#[when(regex = r#"^the home page is opened asking to remember the (country|sport) "(.*)"$"#)]
async fn the_home_page_is_opened_asking_to_remember_the(
    world: &mut WebWorld,
    chosen: String,
    code: String,
) {
    opened(world, &query_of(&[(&chosen, &code), ("keep", "filter")])).await;
}

#[then(expr = "{string} comes before {string}")]
async fn comes_before(world: &mut WebWorld, first: String, second: String) {
    let said = world
        .page()
        .locator("main")
        .get_by_role(AriaRole::Heading, None::<GetByRoleOptions>)
        .all_text_contents()
        .await
        .unwrap_or_else(|failure| panic!("The headings could not be read: {failure}"));
    let at = said
        .iter()
        .position(|each| *each == first)
        .unwrap_or_else(|| panic!("There is no heading {first}."));
    let later = said.iter().position(|each| *each == second);
    assert!(
        later.is_some_and(|later| later > at),
        "{second} does not come after it."
    );
}

#[then(regex = r"^(\d+) upcoming tournaments? (?:is|are) listed$")]
async fn upcoming_tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let found = rows(world, "upcoming tournaments")
        .count()
        .await
        .expect("the rows counted");
    assert_eq!(found, count);
}

#[then(expr = "the upcoming tournaments are followed by {string}")]
async fn the_upcoming_tournaments_are_followed_by(world: &mut WebWorld, words: String) {
    let last = list(world, "upcoming tournaments").locator(":scope > :last-child");
    let said = last
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("What follows could not be read: {failure}"));
    assert_eq!(said, Some(words));
    let links = last.locator("a").count().await.expect("the links counted");
    assert_eq!(links, 1);
}

// The ways to a year's tournaments, and not the way back to the usual order, which is also a link
// beneath the table, but only where the reader sorted it.
fn ways_beneath_the_upcoming_tournaments(world: &WebWorld) -> Locator {
    list(world, "upcoming tournaments").locator(":scope > .home-every")
}

#[then(regex = r#"^the (first|second) way beneath the upcoming tournaments is "(.*)"$"#)]
async fn the_way_beneath_the_upcoming_tournaments_is(
    world: &mut WebWorld,
    ordinal: String,
    words: String,
) {
    let way = ways_beneath_the_upcoming_tournaments(world).nth(i32::from(ordinal != "first"));
    let said = way
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The {ordinal} way could not be read: {failure}"));
    assert_eq!(said, Some(words));
    let links = way.locator("a").count().await.expect("the links counted");
    assert_eq!(links, 1);
}

#[then(regex = r"^(\d+) ways? (?:is|are) beneath the upcoming tournaments$")]
async fn ways_are_beneath_the_upcoming_tournaments(world: &mut WebWorld, count: usize) {
    let found = ways_beneath_the_upcoming_tournaments(world)
        .count()
        .await
        .expect("the ways counted");
    assert_eq!(found, count);
}

#[then("the upcoming tournaments are below the recent results")]
async fn the_upcoming_tournaments_are_below_the_recent_results(world: &mut WebWorld) {
    let recent = box_of(&list(world, "recent results")).await;
    let upcoming = box_of(&list(world, "upcoming tournaments")).await;
    assert!(
        upcoming.y >= recent.y + recent.height,
        "They start {} pixels down.",
        upcoming.y
    );
}

// The pop-up cannot be drawn without a screen, so what is read is the height the stylesheet gives
// it, which is what Chrome draws it at.
#[when("the country list is opened")]
async fn the_country_list_is_opened(world: &mut WebWorld) {
    world
        .page()
        .locator("#filter-country")
        .focus()
        .await
        .unwrap_or_else(|failure| panic!("The country list could not be opened: {failure}"));
}

async fn evaluated(world: &WebWorld, expression: &str) -> String {
    world
        .page()
        .evaluate::<String>(expression, ())
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

/// The number a length such as "16px" begins with, read as `parseFloat` reads it.
fn length(written: &str) -> f64 {
    written
        .trim_end_matches(|each: char| each.is_ascii_alphabetic())
        .parse()
        .unwrap_or(f64::NAN)
}

#[then(regex = r"^the country list is no taller than (\d+) rem$")]
async fn the_country_list_is_no_taller_than_rem(world: &mut WebWorld, rems: f64) {
    let tallest = evaluated(
        world,
        r##"getComputedStyle(document.querySelector("#filter-country"), "::picker(select)").maxHeight"##,
    )
    .await;
    let root = evaluated(world, "getComputedStyle(document.documentElement).fontSize").await;
    assert!(
        tallest.ends_with("px"),
        "The list has no height of its own: {tallest}."
    );
    assert!(
        length(&tallest) <= rems * length(&root),
        "The list may be {tallest} tall."
    );
}

#[then("the country is chosen from a drop-down list")]
async fn the_country_is_chosen_from_a_drop_down_list(world: &mut WebWorld) {
    let select = world.page().locator("#filter-country");
    assert_eq!(
        evaluated(
            world,
            r##"document.querySelector("#filter-country").tagName"##
        )
        .await,
        "SELECT"
    );
    let attribute = async |name: &str| {
        select
            .get_attribute(name)
            .await
            .unwrap_or_else(|failure| panic!("The list's {name} could not be read: {failure}"))
    };
    assert_eq!(attribute("size").await, None);
    assert_eq!(attribute("multiple").await, None);
    let options = select
        .locator("option")
        .count()
        .await
        .expect("the choices counted");
    assert!(options > 1, "There are {options} choices.");
}

// What a device might hold from before the website changed what it offers, or from a reader's own
// tampering, which a page is not to be refused for.
#[given(regex = r#"^the device remembers "(.*)" as the (country|region|sport)$"#)]
async fn the_device_remembers_as_the(world: &mut WebWorld, code: String, chosen: String) {
    let cookie = Cookie::new("filter", query_of(&[(&chosen, &code)])).url(world.base_url.clone());
    world
        .context()
        .add_cookies(&[cookie])
        .await
        .expect("the device given what it remembers");
}

// The widths of the two lists' columns are compared as they are drawn, to a pixel, since a column
// is as wide as the cells' padding and the browser's rounding make it and not as the stylesheet
// says.
fn heading_of(world: &WebWorld, name: &str, column: &str) -> Locator {
    list(world, name).locator(format!(
        "thead th >> internal:has-text={}",
        pattern_in_selector(&format!("{column}$"))
    ))
}

#[then(
    regex = r#"^the column "(.*)" of the (recent results|upcoming tournaments) is as wide as that of the (recent results|upcoming tournaments)$"#
)]
async fn the_column_is_as_wide_as_that_of(
    world: &mut WebWorld,
    column: String,
    one: String,
    other: String,
) {
    let first = box_of(&heading_of(world, &one, &column)).await.width;
    let second = box_of(&heading_of(world, &other, &column)).await.width;
    assert!(
        (first - second).abs() <= 1.0,
        "They are {first} and {second} pixels wide."
    );
}

#[then(
    regex = r"^the names of the (recent results|upcoming tournaments) begin where those of the (recent results|upcoming tournaments) do$"
)]
async fn the_names_begin_where_those_of_the_other_do(
    world: &mut WebWorld,
    one: String,
    other: String,
) {
    let first = box_of(&heading_of(world, &one, "Name")).await.x;
    let second = box_of(&heading_of(world, &other, "Name")).await.x;
    assert!(
        (first - second).abs() <= 1.0,
        "They begin {first} and {second} pixels across."
    );
}

#[then(
    regex = r"^the dates of the (recent results|upcoming tournaments|visited tournaments) fit their column$"
)]
async fn the_dates_fit_their_column(world: &mut WebWorld, name: String) {
    let cell = list(world, &name).locator(".tournament-dates").first();
    let (needed, given): (f64, f64) = cell
        .evaluate(
            "(element) => [element.scrollWidth, element.clientWidth]",
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The dates could not be measured: {failure}"));
    assert!(needed <= given, "They need {needed} of {given}.");
}

// How the dates are broken into lines is read as the browser lays them out: each character's own
// box says which line it is on, since the page is drawn with no markup for a line. Written as text
// to run in the page, as the other scenarios that measure do (`evaluate_with`).
fn data_list_of(name: &str) -> &'static str {
    match name {
        "recent results" => "recent",
        "visited tournaments" => "visited",
        _ => "upcoming",
    }
}

// The dates of one tournament's row, found in the page by its name.
const FIND_CELL: &str = r#"(tournament, list) => {
  const rows = document.querySelectorAll('main section.tournament-list[data-list="' + list + '"] tbody tr');
  for (const row of rows) {
    const name = row.querySelector('.tournament-name');
    if (name && name.textContent.includes(tournament)) return row.querySelector('.tournament-dates');
  }
  throw new Error('There is no row for ' + tournament + '.');
}"#;

async fn lines_of(world: &WebWorld, name: &str, tournament: &str) -> Vec<String> {
    evaluate_with(
        world.page(),
        &format!(
            r"(asked) => {{
      const element = ({FIND_CELL})(asked.tournament, asked.list);
      const lines = new Map();
      const walk = (node) => {{
        if (node.nodeType === 3) {{
          const text = node.textContent;
          for (let at = 0; at < text.length; at++) {{
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + 1);
            const box = range.getBoundingClientRect();
            if (box.width === 0) continue;
            const top = Math.round(box.top);
            lines.set(top, (lines.get(top) || '') + text.charAt(at));
          }}
          return;
        }}
        for (const child of node.childNodes) walk(child);
      }};
      walk(element);
      return [...lines.entries()].sort((a, b) => a[0] - b[0]).map((line) => line[1]);
    }}"
        ),
        &json!({ "tournament": tournament, "list": data_list_of(name) }),
    )
    .await
}

#[then(
    regex = r#"^the dates of "(.*)" in the (recent results|upcoming tournaments|visited tournaments) are on (\d+) lines?$"#
)]
async fn the_dates_of_are_on_lines(
    world: &mut WebWorld,
    tournament: String,
    name: String,
    count: usize,
) {
    let lines = lines_of(world, &name, &tournament).await;
    assert_eq!(lines.len(), count, "They are {}.", lines.join(" / "));
}

#[then(
    regex = r#"^the (first|second) line of the dates of "(.*)" in the (recent results|upcoming tournaments|visited tournaments) is "(.*)"$"#
)]
async fn the_line_of_the_dates_of_is(
    world: &mut WebWorld,
    place: String,
    tournament: String,
    name: String,
    expected: String,
) {
    let lines = lines_of(world, &name, &tournament).await;
    let line = lines.get(usize::from(place != "first"));
    assert_eq!(line, Some(&expected), "They are {}.", lines.join(" / "));
}

// The dates' column as it is drawn is the heading's cell, whose width the table's layout fixes.
// What the dates need on one line is measured by putting them on one line in the page and taking
// the cell's padding as well.
#[then(
    regex = r#"^the dates' column of the (recent results|upcoming tournaments) is narrower than the dates of "(.*)" on one line$"#
)]
async fn the_dates_column_is_narrower_than_the_dates_of_on_one_line(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    let column = box_of(&heading_of(world, &name, "Date")).await.width;
    let needed: f64 = evaluate_with(
        world.page(),
        &format!(
            r"(asked) => {{
        const cell = ({FIND_CELL})(asked.tournament, asked.list);
        const style = getComputedStyle(cell);
        const probe = document.createElement('span');
        probe.style.whiteSpace = 'nowrap';
        probe.style.position = 'absolute';
        probe.textContent = cell.textContent;
        document.body.appendChild(probe);
        const width = probe.getBoundingClientRect().width;
        probe.remove();
        return width + parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
      }}"
        ),
        &json!({ "tournament": tournament, "list": data_list_of(&name) }),
    )
    .await;
    assert!(
        column < needed,
        "The column is {column} pixels and the dates on one line need {needed}."
    );
}

#[then(
    regex = r"^the names' column of the (recent results|upcoming tournaments) begins where the dates' column ends$"
)]
async fn the_names_column_begins_where_the_dates_column_ends(world: &mut WebWorld, name: String) {
    let dates = box_of(&heading_of(world, &name, "Date")).await;
    let names = box_of(&heading_of(world, &name, "Name")).await;
    assert!(
        (names.x - (dates.x + dates.width)).abs() <= 1.0,
        "The dates end {} across and the names begin {}.",
        dates.x + dates.width,
        names.x
    );
}

#[then(
    regex = r"^the names' column of the (recent results|upcoming tournaments) ends where the table does$"
)]
async fn the_names_column_ends_where_the_table_does(world: &mut WebWorld, name: String) {
    let names = box_of(&heading_of(world, &name, "Name")).await;
    let table = box_of(&list(world, &name).locator("table")).await;
    assert!(
        (names.x + names.width - (table.x + table.width)).abs() <= 1.0,
        "The names end {} across and the table {}.",
        names.x + names.width,
        table.x + table.width
    );
}
