//! The years bar a year's page and the home page share, the filter beside their lists, and how
//! the page is laid out. Said of what a reader sees: the tabs and the drop-down list of years,
//! which one is marked as the year being read, the choices of the filter, and whether the names
//! fit. The TypeScript harness's is `specs/web/support/years.ts`.
//!
//! A year is read off the page as JavaScript's `Number` reads it, so that what is not a number is
//! one no year equals, as it is there, and nothing is dropped from the order the years are in.
use std::collections::HashSet;
use std::future::Future;
use std::time::{Duration, Instant};

use cucumber::{then, when};
use playwright_rs::{FilterOptions, Locator};
use serde_json::json;

use super::evaluate_with::evaluate_with;
use super::marks::{announced_as, is_marked};
use super::tournament_lists::settled;
use super::world::WebWorld;

// Read again for a while before being taken as failing, since a page redrawn once something is
// pressed is redrawn a moment after the press. `check` says what it found wrong as its error.
async fn eventually<F, Fut>(world: &WebWorld, mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    settled(world).await;
    // Three seconds, which leaves the step time to fail with what it found rather than with the
    // runner's word that it took too long.
    let until = Instant::now() + Duration::from_secs(3);
    loop {
        match check().await {
            Ok(()) => return,
            Err(failure) => {
                assert!(Instant::now() <= until, "{failure}");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }
}

// A reading of the page, as what was found wrong where it cannot be read.
fn read<T>(result: playwright_rs::Result<T>, what: &str) -> Result<T, String> {
    result.map_err(|failure| format!("{what}: {failure}"))
}

// What `Number` makes of the text: nothing, or only spaces, is 0, and what is not a number is
// none, as NaN equals no number.
fn number(text: Option<&str>) -> f64 {
    match text.map(str::trim) {
        None | Some("") => 0.0,
        Some(text) => text.parse().unwrap_or(f64::NAN),
    }
}

// The years bar, the one seen rather than the copy it measures with. The home page and a year's
// fit the years to the window with no scripting, drawing every year both as a tab and in the
// drop-down list and showing each in one of them, and the drop-down list is a disclosure of
// links. So a tab or a drop-down list is only one the reader can see.
const SHOWN_YEARS: &str = "nav.years .years-row > ul:not(.years-measuring)";

fn tabs(world: &WebWorld) -> Locator {
    world
        .page()
        .locator(format!("{SHOWN_YEARS} > li > a"))
        .filter(FilterOptions::default().visible(true))
}

fn drop_down(world: &WebWorld) -> Locator {
    world
        .page()
        .locator(format!("{SHOWN_YEARS} :is(select, details)"))
        .filter(FilterOptions::default().visible(true))
}

async fn tab_years(world: &WebWorld) -> Result<Vec<f64>, String> {
    Ok(read(
        tabs(world).all_text_contents().await,
        "The tabs could not be read",
    )?
    .iter()
    .map(|text| number(Some(text)))
    .collect())
}

// A disclosure's years are those it would show opened, which is every one not left out of it,
// open or not.
async fn drop_down_years(world: &WebWorld) -> Result<Vec<f64>, String> {
    if read(
        drop_down(world).count().await,
        "The drop-down list could not be looked for",
    )? == 0
    {
        return Ok(Vec::new());
    }
    let values: Vec<Option<String>> = read(
        drop_down(world)
            .evaluate(
                r#"(list) => list.localName === "select"
                  ? Array.from(list.querySelectorAll("option"), (option) => option.getAttribute("value"))
                  : Array.from(list.querySelectorAll("li"))
                      .filter((item) => getComputedStyle(item).display !== "none")
                      .map((item) => (item.textContent ?? "").trim())"#,
                None::<()>,
            )
            .await,
        "The drop-down list could not be read",
    )?;
    Ok(values
        .into_iter()
        .flatten()
        .filter(|value| !value.is_empty())
        .map(|value| number(Some(&value)))
        .collect())
}

/// The years the bar offers, its tabs' and then its drop-down list's, as `Number` reads each.
///
/// # Panics
///
/// Where the scenario has no browser.
///
/// # Errors
///
/// Where the bar cannot be read, with what could not be.
pub async fn years_offered(world: &WebWorld) -> Result<Vec<f64>, String> {
    let mut years = tab_years(world).await?;
    years.extend(drop_down_years(world).await?);
    Ok(years)
}

#[then(expr = "the year {int} is offered")]
async fn the_year_is_offered(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        if years_offered(world).await?.contains(&f64::from(year)) {
            Ok(())
        } else {
            Err(format!("{year} is not offered."))
        }
    })
    .await;
}

#[then(expr = "the year {int} is not offered")]
async fn the_year_is_not_offered(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        if years_offered(world).await?.contains(&f64::from(year)) {
            Err(format!("{year} is offered."))
        } else {
            Ok(())
        }
    })
    .await;
}

// Marked as a tab is, or chosen in the drop-down list, whichever it is in: in a list to choose
// from, the year it selects, and in a disclosure of links, the one it marks as a tab is marked
// among those it holds.
async fn chosen_in_drop_down(world: &WebWorld) -> Result<Option<String>, String> {
    read(
        drop_down(world)
            .evaluate(
                r#"(list) => list.localName === "select"
                  ? list.value
                  : (list.querySelector('a[aria-current="page"]')?.textContent ?? null)"#,
                None::<()>,
            )
            .await,
        "The drop-down list could not be read",
    )
}

#[then(expr = "the year chosen is {int}")]
async fn the_year_chosen_is(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        let marked = tabs(world).and_(&world.page().locator(r#"[aria-current="page"]"#));
        let chosen = if read(marked.count().await, "The tabs could not be read")? == 1 {
            number(read(marked.text_content().await, "The tab could not be read")?.as_deref())
        } else {
            number(chosen_in_drop_down(world).await?.as_deref())
        };
        #[allow(clippy::float_cmp, reason = "a year is a whole number, read exactly")]
        if chosen == f64::from(year) {
            Ok(())
        } else {
            Err(format!("The year chosen is {chosen}, not {year}."))
        }
    })
    .await;
}

#[then(expr = "the year {int} is not in the drop-down list")]
async fn the_year_is_not_in_the_drop_down_list(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        let lists = read(
            drop_down(world).count().await,
            "The drop-down list could not be looked for",
        )?;
        if lists != 1 {
            return Err(format!(
                "There are {lists} drop-down lists of years, not 1."
            ));
        }
        if drop_down_years(world).await?.contains(&f64::from(year)) {
            Err(format!("{year} is in the drop-down list."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then("the years take one row of the bar")]
async fn the_years_take_one_row_of_the_bar(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let mut tops: Vec<i64> = Vec::new();
        for item in read(
            world
                .page()
                .locator(format!("{SHOWN_YEARS} > li"))
                .filter(FilterOptions::default().visible(true))
                .all()
                .await,
            "The years in the bar could not be read",
        )? {
            let place = read(item.bounding_box().await, "A year could not be measured")?
                .ok_or("A year in the bar is not on the page.")?;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a place on the page, rounded to the pixel, is well within an i64"
            )]
            tops.push(place.y.round() as i64);
        }
        if tops.len() <= 1 {
            return Err("There is nothing in the bar to be in a row.".to_owned());
        }
        if tops.iter().collect::<HashSet<_>>().len() == 1 {
            Ok(())
        } else {
            Err(format!(
                "The years start at {}.",
                tops.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    })
    .await;
}

// The words exactly, rather than any tab whose text holds them, as Playwright reads a pattern in
// a selector.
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

// Marked as the bar marks the section being read, which the stylesheet draws on black. Narrowed
// by its words as Playwright's own filter narrows by a pattern, which playwright-rs's takes only
// as text to look for anywhere in it: a selector's next part that is a filter narrows what the
// part before it found.
fn marked_tab(world: &WebWorld, year: i32) -> Locator {
    tabs(world)
        .locator(format!("internal:has-text={}", exactly(&year.to_string())))
        .and_(&world.page().locator(r#"[aria-current="page"]"#))
}

#[then(expr = "the tab for {int} is marked as the year chosen")]
async fn the_tab_is_marked_as_the_year_chosen(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            marked_tab(world, year).count().await,
            "The tabs could not be read",
        )?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("{count} tabs for {year} are marked as chosen."))
        }
    })
    .await;
}

#[then(expr = "the tab for {int} is not marked as the year chosen")]
async fn the_tab_is_not_marked_as_the_year_chosen(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        if !tab_years(world).await?.contains(&f64::from(year)) {
            return Err(format!("{year} is not a tab."));
        }
        let count = read(
            marked_tab(world, year).count().await,
            "The tabs could not be read",
        )?;
        if count == 0 {
            Ok(())
        } else {
            Err(format!("The tab for {year} is marked as chosen."))
        }
    })
    .await;
}

// How the page is laid out -------------------------------------------------------------------

#[then("the page is no wider than the window")]
async fn the_page_is_no_wider_than_the_window(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let (page, window): (f64, f64) = read(
            world
                .page()
                .evaluate::<(), _>(
                    "[document.documentElement.scrollWidth, window.innerWidth]",
                    None,
                )
                .await,
            "The page could not be measured",
        )?;
        if page <= window {
            Ok(())
        } else {
            Err(format!("The page is {page} pixels wide."))
        }
    })
    .await;
}

// What `expression` makes of the name of the tournament `name`, called element there. Written as
// an expression, as the other steps write what they run in the page. The public lists' among
// them, the home page's and a year's, which are tables.
const NAMES: &str = ":is(.tournaments > .tournament, .tournament-list tbody tr) .tournament-name";

async fn in_name_of<T: serde::de::DeserializeOwned>(
    world: &WebWorld,
    name: &str,
    expression: &str,
) -> Result<T, String> {
    let at = read(
        world.page().locator(NAMES).all_text_contents().await,
        "The names could not be read",
    )?
    .iter()
    .position(|each| each == name)
    .ok_or_else(|| format!("{name} is not listed."))?;
    // The selector and the position reach the page as data and are never spliced into code. Only
    // `expression`, which every caller writes out in full, is part of it.
    Ok(evaluate_with(
        world.page(),
        &format!(
            "({{ selector, at }}) => {{ const element = document.querySelectorAll(selector)[at]; return {expression}; }}"
        ),
        &json!({ "selector": NAMES, "at": at }),
    )
    .await)
}

/// A name as it is laid out: its words, and whether any of it is cut off.
#[derive(serde::Deserialize)]
struct Shown {
    words: String,
    cut: bool,
}

// The whole of it laid out and none of it hidden: nothing cut off at the edge, and no ellipsis
// standing in for the rest.
#[then(expr = "the name {string} is shown whole")]
async fn the_name_is_shown_whole(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let shown: Shown = in_name_of(
            world,
            &name,
            "({ words: element.innerText, cut: element.scrollWidth > element.clientWidth })",
        )
        .await?;
        if shown.words != name {
            Err(format!("It is shown as {:?}.", shown.words))
        } else if shown.cut {
            Err(format!("{name} is cut off."))
        } else {
            Ok(())
        }
    })
    .await;
}

// The filter ---------------------------------------------------------------------------------

// The way to another page, which is a link in the list's own page and not one to another, so it
// is waited on until the list has drawn the page.
#[when(regex = r"^the way to turn to the (previous|next) page is pressed$")]
async fn the_way_to_turn_the_page_is_pressed(world: &mut WebWorld, which: String) {
    let rel = if which == "previous" { "prev" } else { "next" };
    world
        .page()
        .locator(format!(r#".tournament-pages a[rel="{rel}"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to the {which} page would not be pressed: {failure}")
        });
}

// What the drop-down list is called for a reader who is listening rather than looking: a list to
// choose from by its label, and a disclosure by its summary.
async fn drop_down_named(world: &WebWorld) -> Result<Option<String>, String> {
    read(
        drop_down(world)
            .evaluate(
                r#"(list) => list.localName === "select"
                  ? list.getAttribute("aria-label")
                  : (list.querySelector("summary")?.textContent?.trim() ?? null)"#,
                None::<()>,
            )
            .await,
        "The drop-down list could not be read",
    )
}

#[then(regex = r"^the (first|second|third) year offered is (\d+)$")]
async fn the_nth_year_offered_is(world: &mut WebWorld, which: String, year: i32) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == which)
        .expect("a place the pattern allows");
    let world = &*world;
    eventually(world, || async {
        let offered = years_offered(world).await?;
        if offered.get(at) == Some(&f64::from(year)) {
            Ok(())
        } else {
            Err(format!("The years offered are {offered:?}."))
        }
    })
    .await;
}

#[then("every year offered is a tab")]
async fn every_year_offered_is_a_tab(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let lists = read(
            drop_down(world).count().await,
            "The drop-down list could not be looked for",
        )?;
        if lists != 0 {
            return Err("A drop-down list of years is offered.".to_owned());
        }
        if tab_years(world).await?.is_empty() {
            Err("No year is a tab.".to_owned())
        } else {
            Ok(())
        }
    })
    .await;
}

#[then("no drop-down list of years is offered")]
async fn no_drop_down_list_of_years_is_offered(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let lists = read(
            drop_down(world).count().await,
            "The drop-down list could not be looked for",
        )?;
        if lists == 0 {
            Ok(())
        } else {
            Err("A drop-down list of years is offered.".to_owned())
        }
    })
    .await;
}

#[then(expr = "the year {int} is a tab")]
async fn the_year_is_a_tab(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        if tab_years(world).await?.contains(&f64::from(year)) {
            Ok(())
        } else {
            Err(format!("{year} is not a tab."))
        }
    })
    .await;
}

#[then(expr = "the year {int} is in the drop-down list")]
async fn the_year_is_in_the_drop_down_list(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        if drop_down_years(world).await?.contains(&f64::from(year)) {
            Ok(())
        } else {
            Err(format!("{year} is not in the drop-down list."))
        }
    })
    .await;
}

#[then(expr = "the drop-down list is named {string}")]
async fn the_drop_down_list_is_named(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let named = drop_down_named(world).await?;
        if named.as_deref() == Some(name.as_str()) {
            Ok(())
        } else {
            Err(format!("The drop-down list is named {named:?}."))
        }
    })
    .await;
}

#[then(expr = "the drop-down list is at least {int} pixels tall")]
async fn the_drop_down_list_is_at_least_pixels_tall(world: &mut WebWorld, least: i32) {
    let world = &*world;
    eventually(world, || async {
        let place = read(
            drop_down(world).bounding_box().await,
            "The drop-down list could not be measured",
        )?
        .ok_or("It is not on the page.")?;
        if place.height >= f64::from(least) {
            Ok(())
        } else {
            Err(format!("It is {} pixels tall.", place.height))
        }
    })
    .await;
}

#[then("the years are named in the test locale")]
async fn the_years_are_named_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match announced_as(world, "nav.years").await {
            None => Err("The years are not named.".to_owned()),
            Some(named) if !is_marked(&named) => Err(format!("The years are named {named:?}.")),
            Some(_) => Ok(()),
        }
    })
    .await;
}

#[then("the drop-down list of years is named in the test locale")]
async fn the_drop_down_list_of_years_is_named_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let lists = read(
            drop_down(world).count().await,
            "The drop-down list could not be looked for",
        )?;
        if lists != 1 {
            return Err("No drop-down list of years is offered.".to_owned());
        }
        match drop_down_named(world).await? {
            None => Err("No drop-down list of years is named.".to_owned()),
            Some(named) if !is_marked(&named) => {
                Err(format!("The drop-down list is named {named:?}."))
            }
            Some(_) => Ok(()),
        }
    })
    .await;
}
