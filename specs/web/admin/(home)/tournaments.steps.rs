//! The admin's list of tournaments (`tournaments.feature`), and what more than one of the admin's
//! pages says with it: opening the admin at a year, pressing what a page offers, and how big and
//! where what it offers is.

// The steps, each part of what they say in a module of its own.
#[path = "support/tournaments/filter.rs"]
mod filter;
#[path = "support/tournaments/help_icon.rs"]
mod help_icon;
#[path = "support/tournaments/pressing.rs"]
mod pressing;
#[path = "support/tournaments/the_list.rs"]
mod the_list;
#[path = "support/tournaments/toggles.rs"]
mod toggles;
#[path = "support/tournaments/years_and_sizes.rs"]
mod years_and_sizes;

pub use pressing::answer_to;

use std::future::Future;
use std::time::Duration;

use playwright_rs::protocol::FilterOptions;
use playwright_rs::{AriaRole, BoundingBox, Locator, Page};
use regex::Regex;
use serde_json::json;
use url::Url;

use crate::support::browsing::evaluate_with::evaluate_with;
use crate::support::browsing::matching::{exact_role, exactly};
use crate::support::browsing::page_reads::read;
use crate::support::on_pages::tournament_page::retried_for;
use crate::support::world::WebWorld;

// The admin draws the list itself, after asking the API for it, so nothing here is read until the
// list says it is the answer to what was last asked (Tournaments.tsx). What is read is then asked
// again for a while before it is taken as failing, since a list redrawn once something is pressed
// is redrawn a moment after the press.

// The path of `address`, or nothing where it is not one.
fn path_of(address: &str) -> String {
    Url::parse(address).map_or_else(|_| String::new(), |url| url.path().to_owned())
}

// The list's own pages, /admin/ and /admin/2025, which are the ones that say when they are busy.
fn on_the_list(page: &Page) -> bool {
    let path = path_of(&page.url());
    Regex::new(r"^/admin/(\d{4})?$")
        .expect("the pattern")
        .is_match(&path)
}

/// Returns once the list says it is the answer to what was last asked, on the list's own pages;
/// every other page of the admin is settled once it has loaded.
///
/// # Panics
///
/// Where the list is still busy once Playwright stops waiting.
pub async fn settled(world: &WebWorld) {
    if !on_the_list(world.page()) {
        return;
    }
    world
        .page()
        .locator(r#"main .panel[aria-busy="false"]"#)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The list never settled: {failure}"));
}

/// Waits for the list to settle, then asks `check` until it is satisfied, for three seconds,
/// which leaves the step time to fail with what it found rather than with the runner's word that
/// it took too long. `check` says what it found wrong as its error.
///
/// # Panics
///
/// With what `check` last found wrong, where it is never satisfied.
pub async fn eventually<F, Fut>(world: &WebWorld, check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    settled(world).await;
    retried_for(Duration::from_secs(3), check).await;
}

/// That `found` is `expected`, or what was found instead as the error.
///
/// # Errors
///
/// Where they differ, with both.
#[expect(
    clippy::needless_pass_by_value,
    reason = "every caller hands over what it has just read and has no more use for, so taking \
              it by reference would only add a borrow at each of them"
)]
pub fn equal<T: PartialEq + std::fmt::Debug>(found: T, expected: T) -> Result<(), String> {
    if found == expected {
        Ok(())
    } else {
        Err(format!("Found {found:?}, and {expected:?} was expected."))
    }
}

fn rows(world: &WebWorld) -> Locator {
    world.page().locator(".tournaments > .tournament")
}

fn row_of(world: &WebWorld, name: &str) -> Locator {
    rows(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!(".tournament-name >> {}", exactly(name))),
        ),
    )
}

fn name_of(world: &WebWorld, name: &str) -> Locator {
    row_of(world, name).locator(".tournament-name")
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
    let names = read(
        world.page().locator(NAMES).all_text_contents().await,
        "The names could not be read",
    )?;
    let at = names
        .iter()
        .position(|each| each == name)
        .ok_or_else(|| format!("{name} is not listed."))?;
    // The selector and the position reach the page as data and are never spliced into code.
    // Only `expression`, which every caller writes out in full, is part of it.
    Ok(evaluate_with(
        world.page(),
        &format!(
            "({{ selector, at }}) => {{ const element = document.querySelectorAll(selector)[at]; return {expression}; }}"
        ),
        &json!({ "selector": NAMES, "at": at }),
    )
    .await)
}

// By the name it is given, which is its words or, where it is drawn as a picture, its label.
fn option_of(world: &WebWorld, name: &str, option: &str) -> Locator {
    let options = row_of(world, name).locator(".tournament-options");
    options
        .get_by_role(AriaRole::Button, Some(exact_role(option)))
        .or_(&options.get_by_role(AriaRole::Link, Some(exact_role(option))))
}

// The years bar, the one seen rather than the copy it measures with. The admin's and the home
// page's: the admin fits the years to the window by measuring them, and draws the drop-down list
// as a list to choose from; the home page fits them with no scripting, drawing every year both as
// a tab and in the drop-down list and showing each in one of them, and its drop-down list is a
// disclosure of links. So a tab or a drop-down list is only one the reader can see.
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

// Each as `Number` reads it, so that what is not a number is no year.
async fn tab_years(world: &WebWorld) -> Result<Vec<f64>, String> {
    Ok(read(
        tabs(world).all_text_contents().await,
        "The tabs could not be read",
    )?
    .iter()
    .map(|text| match text.trim() {
        "" => 0.0,
        text => text.parse().unwrap_or(f64::NAN),
    })
    .collect())
}

async fn size_of(found: &Locator) -> Result<BoundingBox, String> {
    read(found.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| "It is not on the page.".to_owned())
}

// The reader and their clock -------------------------------------------------------------------

// Opening the admin at a year ------------------------------------------------------------------

// The tournaments there are --------------------------------------------------------------------

// What the reader does -------------------------------------------------------------------------

// The list -------------------------------------------------------------------------------------

// The years ------------------------------------------------------------------------------------

// Sizes ----------------------------------------------------------------------------------------

// Starting a new tournament --------------------------------------------------------------------

// Where a row's parts are ----------------------------------------------------------------------

// The list in the reader's language ------------------------------------------------------------

// The filter -----------------------------------------------------------------------------------

// Its competitions -----------------------------------------------------------------------------

// The world ranking toggles --------------------------------------------------------------------

// The help icon --------------------------------------------------------------------------------

// Waiting for what was sent to be answered -----------------------------------------------------
