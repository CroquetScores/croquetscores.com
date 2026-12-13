//! A tournament's Tests tab (`tests_tab.feature`). Its rows are drawn as the Competitions tab's
//! are, so the steps that read a row's name and options are that tab's
//! (`competitions_tab.steps.rs`); these are what a test says of itself (its days, how it is
//! played, its group) and what the tab says when it has no teams to add a test between. A test's
//! page says the same of it, and is read by the same steps (`view.steps.rs` beneath the test). The
//! TypeScript is `specs/web/admin/{year}/{sport}/{slug}/view/tabs/tests/tests-tab.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::admin_home_tournaments::exactly;
use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attribute_soon, read, there_soon,
};
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{Tab, eventually, open_tab, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

#[given(regex = r#"^the tests of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the tests of "([^"]*)" are open(?:ed)?$"#)]
async fn the_tests_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Tests).await;
}

fn row_of(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(name))),
            ),
        )
}

/// The days a row says the test is played, as each `<time>` says it.
async fn days_of(within: &Locator) -> Result<Vec<String>, String> {
    let mut days = Vec::new();
    for time in read(
        within.locator(".test-days time").all().await,
        "The days could not be read",
    )? {
        days.push(
            read(
                time.get_attribute("datetime").await,
                "A day could not be read",
            )?
            .unwrap_or_default(),
        );
    }
    Ok(days)
}

#[then(expr = "the test {string} is shown played on {string}")]
async fn the_test_is_shown_played_on(world: &mut WebWorld, name: String, day: String) {
    let world = &*world;
    eventually(world, || async {
        let days = days_of(&row_of(world, &name)).await?;
        if days == [day.as_str()] {
            Ok(())
        } else {
            Err(format!("It shows {days:?}."))
        }
    })
    .await;
}

// The first of the two days a test is shown played on is the day it starts, and the last the day
// it finishes.
#[then(regex = r#"^the test "([^"]*)" is shown (starting|finishing) on "([^"]*)"$"#)]
async fn the_test_is_shown_starting_or_finishing_on(
    world: &mut WebWorld,
    name: String,
    said: String,
    day: String,
) {
    let world = &*world;
    eventually(world, || async {
        let days = days_of(&row_of(world, &name)).await?;
        if days.len() != 2 {
            return Err(format!("It shows {days:?}."));
        }
        let shown = if said == "starting" {
            days.first()
        } else {
            days.last()
        };
        if shown == Some(&day) {
            Ok(())
        } else {
            Err(format!("It shows {said} on {shown:?}."))
        }
    })
    .await;
}

// Each day as Spanish writes it, its month named by the browser in Spanish: the day of the month,
// and the month's short name. The month is named by asking the browser, where the TypeScript asks
// Node, since Rust has no names of months of its own to ask; both take them from the same
// Unicode data.
#[then(expr = "the days of the test {string} are written as Spanish writes a day")]
async fn the_days_of_the_test_are_written_as_spanish_writes_a_day(
    world: &mut WebWorld,
    name: String,
) {
    let world = &*world;
    eventually(world, || async {
        let first = row_of(world, &name).locator(".test-days time").first();
        let day = read(
            first.get_attribute("datetime").await,
            "The day could not be read",
        )?
        .unwrap_or_default();
        let month: String = read(
            world
                .page()
                .evaluate(
                    r#"(day) => new Intl.DateTimeFormat("es", { month: "short", timeZone: "UTC" })
                        .format(new Date(`${day}T00:00:00Z`))"#,
                    Some(&day),
                )
                .await,
            "The browser could not name the month",
        )?;
        let written = read(first.inner_text().await, "The day could not be read")?;
        let expected = format!("{} {month}", day.get(8..10).unwrap_or_default());
        if written.trim() == expected {
            Ok(())
        } else {
            Err(format!("The day is written {written:?}, not {expected:?}."))
        }
    })
    .await;
}

/// That the attribute `attribute` of `found` says `expected`, waited for half a second, for a
/// check that is asked again until it is satisfied.
async fn says(found: &Locator, attribute: &str, expected: &str) -> Result<(), String> {
    let said = attribute_soon(found, attribute).await?;
    if said.as_deref() == Some(expected) {
        Ok(())
    } else {
        Err(format!("It says {said:?}."))
    }
}

#[then(expr = "the test {string} is shown expected to have {int} matches")]
async fn the_test_is_shown_expected_to_have_matches(
    world: &mut WebWorld,
    name: String,
    matches: u32,
) {
    let world = &*world;
    eventually(world, || async {
        says(
            &row_of(world, &name).locator(".test-matches"),
            "data-matches",
            &matches.to_string(),
        )
        .await
    })
    .await;
}

#[then(expr = "the test {string} is shown with each match the best of {int}")]
async fn the_test_is_shown_with_each_match_the_best_of(
    world: &mut WebWorld,
    name: String,
    games: u32,
) {
    let world = &*world;
    eventually(world, || async {
        says(
            &row_of(world, &name).locator(".test-best-of"),
            "data-best-of",
            &games.to_string(),
        )
        .await
    })
    .await;
}

#[then(expr = "the test {string} is shown in the group {string}")]
async fn the_test_is_shown_in_the_group(world: &mut WebWorld, name: String, group: String) {
    let world = &*world;
    eventually(world, || async {
        let found = row_of(world, &name).locator(".test-group");
        there_soon(&found).await?;
        let shown = read(found.inner_text().await, "The group could not be read")?;
        if shown.trim() == group {
            Ok(())
        } else {
            Err(format!("It is shown in the group {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "the test {string} is shown in no group")]
async fn the_test_is_shown_in_no_group(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let rows = read(
            row_of(world, &name).count().await,
            "The tab could not be read",
        )?;
        if rows != 1 {
            return Err(format!("{name} is listed {rows} times."));
        }
        let groups = read(
            row_of(world, &name).locator(".test-group").count().await,
            "The tab could not be read",
        )?;
        if groups == 0 {
            Ok(())
        } else {
            Err(format!("{name} is shown in a group."))
        }
    })
    .await;
}

// What the tab says where Add Test would be, by the English words it says.
#[then(expr = "the tab says the words for {string}")]
async fn the_tab_says_the_words_for(world: &mut WebWorld, key: String) {
    let words = words_for(&key);
    let world = &*world;
    eventually(world, || async {
        let said = read(
            tab_panel(world).locator("section").inner_text().await,
            "The tab could not be read",
        )?;
        if said.contains(words) {
            Ok(())
        } else {
            Err(format!("The tab says {said}."))
        }
    })
    .await;
}

// By what it does rather than its words, which are the reader's language's.
#[given("the way to the teams is pressed")]
#[when("the way to the teams is pressed")]
async fn the_way_to_the_teams_is_pressed(world: &mut WebWorld) {
    let to_teams = tab_panel(world).locator(r#"button[data-action="teams"]"#);
    to_teams
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to the teams is not offered: {failure}"));
    to_teams
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to the teams could not be pressed: {failure}"));
}

// Above the list, by the refusal's code: the words beside it are only its words.
#[given(regex = r#"^the (?:tab is refused|page is refused above the list) with "([^"]*)"$"#)]
#[then(regex = r#"^the (?:tab is refused|page is refused above the list) with "([^"]*)"$"#)]
async fn the_tab_is_refused_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        says(
            &tab_panel(world).locator(".listed-refused"),
            "data-refused",
            &code,
        )
        .await
    })
    .await;
}

// A test's name is its teams' short names and its group what the manager typed, and a day's month
// is named by the browser, so none is anybody's language.
#[then(
    regex = r"^every word in the tab but the tests' names(?: and groups)? is in the test locale$"
)]
async fn every_word_in_the_tab_but_the_tests_names(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(
            world,
            "#tab-panel section",
            &[".listed-name", ".test-group", "time"],
        )
        .await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the tab came from elsewhere: {stray:?}"))
        }
    })
    .await;
}
