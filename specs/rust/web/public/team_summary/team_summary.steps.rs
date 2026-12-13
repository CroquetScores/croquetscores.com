//! A teams' summary, in a real browser. The TypeScript steps are
//! `specs/web/public/team-summary/teamSummary.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again.
use cucumber::then;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::support::modal_dialog::pattern_in_selector;
use crate::support::world::WebWorld;

const PLACES: [&str; 9] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];

/// Where `which` is counted from nought.
///
/// # Panics
///
/// Where `which` is not a place.
fn place_of(which: &str) -> usize {
    PLACES
        .iter()
        .position(|place| *place == which)
        .unwrap_or_else(|| panic!("There is no {which} place."))
}

fn nth(found: &Locator, at: usize) -> Locator {
    found.nth(i32::try_from(at).expect("a small number"))
}

fn table_of(world: &WebWorld) -> Locator {
    world.page().locator("main .team-summary")
}

/// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The row of `team`, by its name and nothing more, as the TypeScript steps find it with a
/// pattern that names it whole.
fn row_of(world: &WebWorld, team: &str) -> Locator {
    table_of(world)
        .locator("tbody > tr")
        .filter(FilterOptions::default().has(world.page().locator(format!(
            ".team-summary-team >> internal:has-text={}",
            pattern_in_selector(&format!("^{team}$"))
        ))))
}

async fn all_of(found: &Locator) -> Vec<Locator> {
    found
        .all()
        .await
        .unwrap_or_else(|failure| panic!("They could not be found: {failure}"))
}

/// How many columns a group of columns spans.
async fn span_of(group: &Locator) -> usize {
    group
        .get_attribute("colspan")
        .await
        .unwrap_or_else(|failure| panic!("The group could not be read: {failure}"))
        .map_or(1, |span| {
            span.parse()
                .unwrap_or_else(|_| panic!("A group spans {span} columns."))
        })
}

#[then(regex = r#"^the (first|second|third) team of the summary is "(.*)"$"#)]
async fn the_nth_team_of_the_summary_is(world: &mut WebWorld, which: String, team: String) {
    assert_eq!(
        said(
            &nth(&table_of(world).locator("tbody > tr"), place_of(&which))
                .locator(".team-summary-team")
        )
        .await,
        team
    );
}

// Waited for by the table, which is drawn with the page, so that a row looked for too soon is not
// taken for one that is not there.
#[then(expr = "the team {string} is not in the summary")]
async fn the_team_is_not_in_the_summary(world: &mut WebWorld, team: String) {
    table_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no summary: {failure}"));
    let count = row_of(world, &team)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be counted: {failure}"));
    assert_eq!(count, 0);
}

// A column's group is the one whose span takes it in, counted along the row of groups as the
// columns are along the row beneath it.
#[then(expr = "the teams' summary has no column headed {string} under {string}")]
async fn the_teams_summary_has_no_column_headed_under(
    world: &mut WebWorld,
    heading: String,
    group: String,
) {
    let headings = all_of(&table_of(world).locator(".team-summary-heading")).await;
    let groups = all_of(&table_of(world).locator(".team-summary-group")).await;
    let mut reached = 0;
    let mut at = 0;
    for each in &groups {
        reached += span_of(each).await;
        while at < reached {
            let column = headings
                .get(at)
                .unwrap_or_else(|| panic!("There is no column {at} beneath the groups."));
            assert!(
                said(each).await != group || said(column).await != heading,
                "There is a column headed {heading} under {group}."
            );
            at += 1;
        }
    }
}

#[then(expr = "the teams' summary has no column under {string}")]
async fn the_teams_summary_has_no_column_under(world: &mut WebWorld, group: String) {
    let count = table_of(world)
        .locator(format!(
            ".team-summary-group >> internal:has-text={}",
            pattern_in_selector(&format!("^{group}$"))
        ))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The groups could not be counted: {failure}"));
    assert_eq!(count, 0);
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth) column of the teams' summary is headed "(.*)" under "(.*)"$"#
)]
async fn the_nth_column_of_the_teams_summary_is_headed_under(
    world: &mut WebWorld,
    which: String,
    heading: String,
    group: String,
) {
    let at = place_of(&which);
    assert_eq!(
        said(&nth(&table_of(world).locator(".team-summary-heading"), at)).await,
        heading
    );
    let groups = all_of(&table_of(world).locator(".team-summary-group")).await;
    let mut reached = 0;
    let mut under = None;
    for each in &groups {
        reached += span_of(each).await;
        if at < reached {
            under = Some(said(each).await);
            break;
        }
    }
    assert_eq!(under, Some(group));
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth) number of "(.*)" in the summary is "(.*)"$"#
)]
async fn the_nth_number_of_in_the_summary_is(
    world: &mut WebWorld,
    which: String,
    team: String,
    number: String,
) {
    assert_eq!(
        said(&nth(
            &row_of(world, &team).locator(".team-summary-number"),
            place_of(&which)
        ))
        .await,
        number
    );
}

#[then(expr = "the summary's first heading is {string}")]
async fn the_summarys_first_heading_is(world: &mut WebWorld, name: String) {
    assert_eq!(
        said(&table_of(world).locator("thead .team-summary-corner")).await,
        name
    );
}

// Left for whatever reads the page aloud, but not to be seen.
#[then("the page's heading is not shown")]
async fn the_pages_heading_is_not_shown(world: &mut WebWorld) {
    let drawn = world
        .page()
        .locator("main h1")
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be measured: {failure}"));
    assert!(
        drawn.is_none_or(|drawn| drawn.width <= 1.0 || drawn.height <= 1.0),
        "The page's heading is shown."
    );
}
