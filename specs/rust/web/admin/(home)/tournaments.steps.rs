//! The admin's list of tournaments (`tournaments.feature`), and what more than one of the admin's
//! pages says with it: opening the admin at a year, pressing what a page offers, and how big and
//! where what it offers is. The TypeScript is `specs/web/admin/(home)/tournaments.steps.ts`.
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, GetByRoleOptions, Viewport};
use playwright_rs::{AriaRole, BoundingBox, Locator, Page, Request};
use regex::Regex;
use serde_json::{Map, Value, json};
use tokio::sync::oneshot;
use url::Url;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::attached;
use crate::support::control::{Method, call};
use crate::support::evaluate_with::evaluate_with;
use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::ordinals::ordinal;
use crate::support::pages::wait_for_address;
use crate::support::tournaments::change_tournament;
use crate::support::world::WebWorld;
use crate::support::years::years_offered;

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
pub async fn eventually<F, Fut>(world: &WebWorld, mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    settled(world).await;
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

/// A reading of the page, as what was found wrong where it cannot be read.
///
/// # Errors
///
/// Where it could not be read, with `what` could not be.
pub fn read<T>(result: playwright_rs::Result<T>, what: &str) -> Result<T, String> {
    result.map_err(|failure| format!("{what}: {failure}"))
}

/// That `found` is `expected`, or what was found instead as the error.
///
/// # Errors
///
/// Where they differ, with both.
// Taken as they are, since every caller hands over what it has just read and has no more use for.
#[allow(clippy::needless_pass_by_value)]
pub fn equal<T: PartialEq + std::fmt::Debug>(found: T, expected: T) -> Result<(), String> {
    if found == expected {
        Ok(())
    } else {
        Err(format!("Found {found:?}, and {expected:?} was expected."))
    }
}

/// `words` escaped, so that a pattern made of them matches them and nothing else.
pub fn escaped(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    escaped
}

/// The words exactly, rather than anything whose words hold them: "Open" is in every tournament's
/// name in some of these scenarios. Written as a selector to narrow a locator by, since
/// playwright-rs's `filter` takes text and not a pattern.
pub fn exactly(words: &str) -> String {
    format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{}$", escaped(words)))
    )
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

fn exact_role(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name).exact(true)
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

// The browser's clock rather than the site's: this year is the reader's year. At noon, so that
// the day is the day named wherever the browser thinks it is: the moment is worked out by the
// browser, as the browser's own clock reads the day, rather than here.
#[given(expr = "the reader's clock says {string}")]
async fn the_readers_clock_says(world: &mut WebWorld, day: String) {
    let page = world.page();
    let moment: f64 =
        evaluate_with(page, "(day) => new Date(`${day}T12:00:00`).getTime()", &day).await;
    assert!(moment.is_finite(), "{day} is not a day.");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let moment = moment as u64;
    page.clock()
        .expect("the browser's clock")
        .set_fixed_time(moment)
        .await
        .unwrap_or_else(|failure| panic!("The browser's clock could not be set: {failure}"));
}

// Opening the admin at a year ------------------------------------------------------------------

#[given(expr = "the admin for {int} is open")]
#[when(expr = "the admin for {int} is opened")]
async fn the_admin_for_is_open(world: &mut WebWorld, year: i32) {
    world
        .page()
        .goto(&format!("{}/admin/{year}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The admin for {year} would not open: {failure}"));
}

// The tournaments there are --------------------------------------------------------------------

// Before anything is added to it, since a tournament's teams and tests, or its players and
// competitions, fix whether it is played by teams.
#[given(expr = "the tournament {string} is played in the format {string}")]
async fn the_tournament_is_played_in_the_format(
    world: &mut WebWorld,
    name: String,
    format: String,
) {
    let mut changed = Map::new();
    changed.insert("format".to_owned(), Value::String(format));
    change_tournament(world, &name, &changed).await;
}

// What the reader does -------------------------------------------------------------------------

// Whichever way the year is offered, as a tab or in the drop-down list, since what the scenario
// is saying is that the reader chose it.
#[given(expr = "the year {int} is chosen")]
#[when(expr = "the year {int} is chosen")]
async fn the_year_is_chosen(world: &mut WebWorld, year: i32) {
    settled(world).await;
    let offered = tab_years(world)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    if offered.contains(&f64::from(year)) {
        tabs(world)
            .locator(exactly(&year.to_string()))
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The tab {year} could not be pressed: {failure}"));
    } else {
        chosen_from_the_drop_down(world, year).await;
    }
}

async fn chosen_from_the_drop_down(world: &WebWorld, year: i32) {
    drop_down(world)
        .select_option(year.to_string(), None)
        .await
        .unwrap_or_else(|failure| panic!("{year} could not be chosen: {failure}"));
}

#[when(expr = "{int} is chosen from the drop-down list")]
async fn is_chosen_from_the_drop_down_list(world: &mut WebWorld, year: i32) {
    settled(world).await;
    chosen_from_the_drop_down(world, year).await;
}

#[when(regex = r"^the window is (?:narrowed|widened) to (\d+) pixels$")]
async fn the_window_is_narrowed_to(world: &mut WebWorld, width: u32) {
    settled(world).await;
    world
        .page()
        .set_viewport_size(Viewport { width, height: 800 })
        .await
        .unwrap_or_else(|failure| panic!("The window could not be resized: {failure}"));
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page never loaded: {failure}"));
}

#[when(expr = "the name {string} is pressed")]
async fn the_name_is_pressed(world: &mut WebWorld, name: String) {
    settled(world).await;
    name_of(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The name {name} could not be pressed: {failure}"));
    loaded(world).await;
}

// Pressed, and then waited on until the list has been asked for again, so that the next step
// reads what pressing it did.
#[given(expr = "{string} is pressed for the tournament {string}")]
#[when(expr = "{string} is pressed for the tournament {string}")]
async fn is_pressed_for_the_tournament(world: &mut WebWorld, option: String, name: String) {
    settled(world).await;
    option_of(world, &name, &option)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed for {name}: {failure}"));
    loaded(world).await;
    // Still on the list, where what was pressed changed the tournament rather than leading away
    // from it, so the list is waited on to be asked again.
    if on_the_list(world.page()) {
        settled(world).await;
    }
}

// The list -------------------------------------------------------------------------------------

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "It could not be counted")
}

#[then(expr = "the tournament {string} is listed")]
async fn the_tournament_is_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&row_of(world, &name)).await?, 1)
    })
    .await;
}

// Counted as the list draws them, a page of them at a time.
#[then(regex = r"^(\d+) tournaments? (?:is|are) listed$")]
async fn tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&rows(world)).await?, count)
    })
    .await;
}

// The weight of what the reader reads of the row, which is its dates and its name, as the browser
// works it out. Bold is 700 or more, which the weight of an ordinary row never reaches.
async fn weights_of(world: &WebWorld, name: &str, within: &str) -> Result<Vec<f64>, String> {
    let names = read(
        world
            .page()
            .locator(".tournaments > .tournament .tournament-name")
            .all_text_contents()
            .await,
        "The names could not be read",
    )?;
    let at = names
        .iter()
        .position(|each| each == name)
        .ok_or_else(|| format!("{name} is not listed."))?;
    // The position and the selector reach the page as data and are never spliced into code.
    Ok(evaluate_with(
        world.page(),
        r#"({ at, within }) => [...document.querySelectorAll(".tournaments > .tournament")[at].querySelectorAll(within)].map((element) => Number(getComputedStyle(element).fontWeight))"#,
        &json!({ "at": at, "within": within }),
    )
    .await)
}

const READ_BY_THE_READER: &str = ".tournament-dates, .tournament-name";

#[then(expr = "the tournament {string} is listed in bold")]
async fn the_tournament_is_listed_in_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, READ_BY_THE_READER).await?;
        equal(weights.len(), 2)?;
        match weights.iter().find(|&&weight| weight < 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is not listed in bold")]
async fn the_tournament_is_not_listed_in_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, READ_BY_THE_READER).await?;
        equal(weights.len(), 2)?;
        match weights.iter().find(|&&weight| weight >= 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

// Their own weight, which is not the row's: a button is a button whatever the tournament beside
// it is.
#[then(expr = "the buttons of the tournament {string} are not bold")]
async fn the_buttons_of_the_tournament_are_not_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, ".tournament-options .button").await?;
        if weights.is_empty() {
            return Err("There are no buttons.".to_owned());
        }
        match weights.iter().find(|&&weight| weight >= 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is not listed")]
async fn the_tournament_is_not_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&row_of(world, &name)).await?, 0)
    })
    .await;
}

#[then("the list says there are no tournaments")]
async fn the_list_says_there_are_no_tournaments(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            count_of(&world.page().locator(".tournaments-none")).await?,
            1,
        )
    })
    .await;
}

#[then(regex = r#"^the (first|second) tournament is "([^"]*)"$"#)]
async fn the_first_tournament_is(world: &mut WebWorld, which: String, name: String) {
    let world = &*world;
    let at = i32::from(which != "first");
    eventually(world, || async {
        let found = read(
            rows(world)
                .nth(at)
                .locator(".tournament-name")
                .text_content()
                .await,
            "The name could not be read",
        )?;
        equal(found.as_deref(), Some(name.as_str()))
    })
    .await;
}

#[then(expr = "the tournament {string} is dated {string}")]
async fn the_tournament_is_dated(world: &mut WebWorld, name: String, dated: String) {
    let world = &*world;
    eventually(world, || async {
        let found = read(
            row_of(world, &name)
                .locator(".tournament-dates")
                .text_content()
                .await,
            "The dates could not be read",
        )?;
        equal(found.as_deref(), Some(dated.as_str()))
    })
    .await;
}

#[then(expr = "the tournament {string} offers {string}")]
async fn the_tournament_offers(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&option_of(world, &name, &option)).await?, 1)
    })
    .await;
}

#[then(expr = "the tournament {string} does not offer {string}")]
async fn the_tournament_does_not_offer(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&row_of(world, &name)).await?, 1)?;
        equal(count_of(&option_of(world, &name, &option)).await?, 0)
    })
    .await;
}

// Read off what is drawn, rather than off whether the row says it is archived, since the line
// through it is what the reader sees.
async fn struck_through(world: &WebWorld, name: &str) -> Result<bool, String> {
    in_name_of(
        world,
        name,
        r#"getComputedStyle(element).textDecorationLine.includes("line-through")"#,
    )
    .await
}

#[then(expr = "the tournament {string} is struck through")]
async fn the_tournament_is_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(struck_through(world, &name).await?, true)
    })
    .await;
}

#[then(expr = "the tournament {string} is not struck through")]
async fn the_tournament_is_not_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(struck_through(world, &name).await?, false)
    })
    .await;
}

// What a screen reader is given of the row, which is not what is drawn.
async fn announced_as_archived(world: &WebWorld, name: &str) -> Result<bool, String> {
    let snapshot = read(
        row_of(world, name).aria_snapshot(None).await,
        "The row could not be read",
    )?;
    Ok(Regex::new(r"\bArchived\b")
        .expect("the pattern")
        .is_match(&snapshot))
}

#[then(expr = "the tournament {string} is announced as archived")]
async fn the_tournament_is_announced_as_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(announced_as_archived(world, &name).await?, true)
    })
    .await;
}

#[then(expr = "the tournament {string} is not announced as archived")]
async fn the_tournament_is_not_announced_as_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(announced_as_archived(world, &name).await?, false)
    })
    .await;
}

// The years ------------------------------------------------------------------------------------

#[then(regex = r"^(\d+) years? (?:is|are) offered$")]
async fn years_are_offered(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(years_offered(world).await?.len(), count)
    })
    .await;
}

#[then(expr = "the year selected in the drop-down list is {int}")]
async fn the_year_selected_in_the_drop_down_list_is(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                drop_down(world).input_value(None).await,
                "The drop-down list could not be read",
            )?,
            year.to_string(),
        )
    })
    .await;
}

// Sizes ----------------------------------------------------------------------------------------

#[then(regex = r#"^"([^"]*)" for the tournament "([^"]*)" is at least (\d+) pixels (tall|wide)$"#)]
async fn for_the_tournament_is_at_least_pixels(
    world: &mut WebWorld,
    option: String,
    name: String,
    least: f64,
    which: String,
) {
    let world = &*world;
    eventually(world, || async {
        let size = size_of(&option_of(world, &name, &option)).await?;
        let measured = if which == "tall" {
            size.height
        } else {
            size.width
        };
        if measured >= least {
            Ok(())
        } else {
            Err(format!("It is {measured} pixels {which}."))
        }
    })
    .await;
}

#[then(expr = "the name {string} is at least {int} pixels tall")]
async fn the_name_is_at_least_pixels_tall(world: &mut WebWorld, name: String, least: i32) {
    let world = &*world;
    eventually(world, || async {
        let height = size_of(&name_of(world, &name)).await?.height;
        if height >= f64::from(least) {
            Ok(())
        } else {
            Err(format!("It is {height} pixels tall."))
        }
    })
    .await;
}

// Starting a new tournament --------------------------------------------------------------------

/// What the list offers above its tournaments, rather than what any one of them offers, and what
/// a tab's form offers above what it lists. What a modal dialog offers where one is open, since
/// nothing beneath it can be pressed.
pub fn list_offers(world: &WebWorld, option: &str) -> Locator {
    world.page().locator(format!(
        "dialog[open] :is(a, button), body:not(:has(dialog[open])) main :is(a, button):not(.tournaments *):not(.listed *) >> {}",
        exactly(option)
    ))
}

#[then(expr = "the list offers {string}")]
async fn the_list_offers(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&list_offers(world, &option)).await?, 1)
    })
    .await;
}

#[then(expr = "{string} is above the tournaments")]
async fn is_above_the_tournaments(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offer = size_of(&list_offers(world, &option)).await?;
        let list = size_of(&world.page().locator(".tournaments")).await?;
        if offer.y + offer.height <= list.y {
            Ok(())
        } else {
            Err(format!(
                "It ends {} pixels down, and the tournaments start {} down.",
                offer.y + offer.height,
                list.y
            ))
        }
    })
    .await;
}

// Where a row's parts are ----------------------------------------------------------------------

// On the same row where each is level with the other, the top of each within the height of the
// other: a name that wraps onto two lines is still beside the dates it starts level with.
#[then(expr = "the dates of {string} are on the same row as its name")]
async fn the_dates_of_are_on_the_same_row_as_its_name(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let dates = size_of(&row_of(world, &name).locator(".tournament-dates")).await?;
        let called = size_of(&name_of(world, &name)).await?;
        if dates.y < called.y + called.height && called.y < dates.y + dates.height {
            Ok(())
        } else {
            Err(format!(
                "The dates are {} pixels down and the name {}.",
                dates.y.round(),
                called.y.round()
            ))
        }
    })
    .await;
}

#[then(expr = "the dates of {string} are to the left of its name")]
async fn the_dates_of_are_to_the_left_of_its_name(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let dates = size_of(&row_of(world, &name).locator(".tournament-dates")).await?;
        let called = size_of(&name_of(world, &name)).await?;
        if dates.x < called.x {
            Ok(())
        } else {
            Err(format!(
                "The dates start {} pixels across and the name {}.",
                dates.x.round(),
                called.x.round()
            ))
        }
    })
    .await;
}

// The list in the reader's language ------------------------------------------------------------

/// That nothing was found unmarked, or what was as the error.
fn none_stray(stray: &[String], what: &str) -> Result<(), String> {
    if stray.is_empty() {
        Ok(())
    } else {
        Err(format!("Words in {what} came from elsewhere: {stray:?}"))
    }
}

// A tournament's name is what its manager called it, and its dates are numbers and the months the
// browser names, so neither is in a catalogue to be marked.
#[then("every word in the list but the tournaments' own is in the test locale")]
async fn every_word_in_the_list_but_the_tournaments_own_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let world = &*world;
    eventually(world, || async {
        let stray =
            unmarked_within(world, "main", &[".tournament-name", ".tournament-dates"]).await;
        none_stray(&stray, "the list")
    })
    .await;
}

// Each year is a number, whether it is a tab or a choice in the drop-down list, so the years are
// left out; what is left is what the list says while it selects none of them. Looked for in the
// list shown, which is only there once there are more years than fit, so that a bar with no list
// in it fails rather than passing on the copy it measures with.
#[then("every word in the years but the years themselves is in the test locale")]
async fn every_word_in_the_years_but_the_years_themselves_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&drop_down(world)).await? != 1 {
            return Err("No drop-down list of years is offered.".to_owned());
        }
        let stray = unmarked_within(world, "nav.years", &["a", r#"option:not([value=""])"#]).await;
        none_stray(&stray, "the years")
    })
    .await;
}

// The filter -----------------------------------------------------------------------------------

#[given(expr = "the admin is opened at {string}")]
#[when(expr = "the admin is opened at {string}")]
async fn the_admin_is_opened_at(world: &mut WebWorld, path: String) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

// By what each narrows by, whatever language its label is in, as the home page's filter is found.
fn filter_field(world: &WebWorld, field: &str) -> Locator {
    world
        .page()
        .locator(format!(r#"form.tournament-filter select[name="{field}"]"#))
}

// The words of what a list offers to choose, without the choice that is no choice at all.
async fn offered_in(world: &WebWorld, field: &str) -> Result<Vec<String>, String> {
    Ok(read(
        filter_field(world, field)
            .locator("option:not([value=''])")
            .all_text_contents()
            .await,
        "The filter could not be read",
    )?
    .iter()
    .map(|words| words.trim().to_owned())
    .collect())
}

#[then(regex = r#"^the filter (offers|does not offer) "(.*)" as a (country|region|sport)$"#)]
async fn the_filter_offers_as_a(world: &mut WebWorld, does: String, choice: String, field: String) {
    let world = &*world;
    eventually(world, || async {
        if offered_in(world, &field).await?.contains(&choice) == (does == "offers") {
            Ok(())
        } else {
            Err(format!("The filter {does} {choice}."))
        }
    })
    .await;
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth|sixth|seventh) country in the filter is "(.*)"$"#
)]
async fn the_country_in_the_filter_is(world: &mut WebWorld, which: String, country: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            offered_in(world, "country").await?.get(ordinal(&which)),
            Some(&country),
        )
    })
    .await;
}

#[then(regex = r"^the filter's country list has (\d+) lines? drawn in it$")]
async fn the_filters_country_list_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(
            count_of(&filter_field(world, "country").locator("hr")).await?,
            count,
        )
    })
    .await;
}

#[then("the filter offers no region")]
async fn the_filter_offers_no_region(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(count_of(&filter_field(world, "region")).await?, 0)
    })
    .await;
}

#[then("no filter is offered")]
async fn no_filter_is_offered(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            count_of(&world.page().locator("form.tournament-filter")).await?,
            0,
        )
    })
    .await;
}

#[then("the list says no tournament matches")]
async fn the_list_says_no_tournament_matches(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            count_of(&world.page().locator(".tournaments-none[data-unmatched]")).await?,
            1,
        )
    })
    .await;
}

// The names of countries and sports are marked, and so are the filter's own words. A region is
// named as it was recorded and is in no catalogue, so none is left chosen for the filter to offer.
#[then("every word in the filter is in the test locale")]
async fn every_word_in_the_filter_is_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "form.tournament-filter", &[]).await;
        none_stray(&stray, "the filter")
    })
    .await;
}

// Its competitions -----------------------------------------------------------------------------

async fn add_block_to(world: &WebWorld, name: &str, world_rankings: bool) {
    let tournament = world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    let answer = call(
        Method::Post,
        "/tournaments/blocks",
        Some(json!({
            "manager": tournament.manager,
            "tournament": tournament.id,
            "name": "Block A",
            "rules": { "worldRankings": world_rankings },
        })),
    )
    .await;
    assert_eq!(answer.status, 201, "{}", answer.body);
}

#[given(expr = "the tournament {string} has a block that counts towards the world rankings")]
async fn the_tournament_has_a_block_that_counts(world: &mut WebWorld, name: String) {
    add_block_to(world, &name, true).await;
}

#[given(
    expr = "the tournament {string} has a block that does not count towards the world rankings"
)]
async fn the_tournament_has_a_block_that_does_not_count(world: &mut WebWorld, name: String) {
    add_block_to(world, &name, false).await;
}

// The world ranking toggles --------------------------------------------------------------------

fn toggle_named(world: &WebWorld, name: &str) -> Locator {
    world
        .page()
        .get_by_role(AriaRole::Button, Some(exact_role(name)))
}

#[given(expr = "the toggle {string} is pressed")]
#[when(expr = "the toggle {string} is pressed")]
async fn the_toggle_is_pressed(world: &mut WebWorld, name: String) {
    settled(world).await;
    toggle_named(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The toggle {name} could not be pressed: {failure}"));
    settled(world).await;
}

#[when("the page is loaded again")]
async fn the_page_is_loaded_again(world: &mut WebWorld) {
    world
        .page()
        .reload(None)
        .await
        .unwrap_or_else(|failure| panic!("The page would not load again: {failure}"));
}

#[then(regex = r#"^the toggle "([^"]*)" is (on|off)$"#)]
async fn the_toggle_is_on(world: &mut WebWorld, name: String, state: String) {
    let world = &*world;
    let expected = if state == "on" { "true" } else { "false" };
    eventually(world, || async {
        let pressed = read(
            toggle_named(world, &name)
                .get_attribute("aria-pressed")
                .await,
            "The toggle could not be read",
        )?;
        equal(pressed.as_deref(), Some(expected))
    })
    .await;
}

// The tick is drawn for a toggle that is off too, and hidden, so that it is whether it can be
// seen that says.
#[then(regex = r#"^the toggle "([^"]*)" shows (a tick|no tick)$"#)]
async fn the_toggle_shows_a_tick(world: &mut WebWorld, name: String, which: String) {
    let world = &*world;
    let tick = toggle_named(world, &name).locator(".tournament-toggle-tick");
    eventually(world, || async {
        equal(
            read(tick.is_visible().await, "The tick could not be looked for")?,
            which == "a tick",
        )
    })
    .await;
}

// What a button looks like, as the browser works it out: the colours, the border, the weight and
// the room inside it, which is what makes two buttons look alike.
async fn look_of(element: &Locator) -> HashMap<String, String> {
    attached(element).await;
    element
        .evaluate(
            r"(found) => {
              const style = getComputedStyle(found);
              return {
                color: style.color,
                backgroundColor: style.backgroundColor,
                borderColor: style.borderTopColor,
                borderWidth: style.borderTopWidth,
                borderRadius: style.borderTopLeftRadius,
                fontWeight: style.fontWeight,
                minHeight: style.minHeight,
                paddingTop: style.paddingTop,
                paddingRight: style.paddingRight,
                paddingBottom: style.paddingBottom,
                paddingLeft: style.paddingLeft,
              };
            }",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("How it looks could not be read: {failure}"))
}

#[then(expr = "the toggle {string} looks as {string} does")]
async fn the_toggle_looks_as_does(world: &mut WebWorld, name: String, link: String) {
    assert_eq!(
        look_of(&toggle_named(world, &name)).await,
        look_of(
            &world
                .page()
                .get_by_role(AriaRole::Link, Some(exact_role(&link)))
        )
        .await
    );
}

// On one row where their middles are within a toggle's own height of each other, which a toggle
// wrapped beneath the button is not, and beside it: after it, and not overlapping it, which one
// drawn before it or across it would not be. Waited for, since the layout settles as the list
// arrives.
#[then(expr = "the toggle {string} is on the row of {string}")]
async fn the_toggle_is_on_the_row_of(world: &mut WebWorld, name: String, link: String) {
    let world = &*world;
    eventually(world, || async {
        let toggle = read(
            toggle_named(world, &name).bounding_box().await,
            "The toggle could not be measured",
        )?
        .ok_or_else(|| format!("The toggle {name} is not drawn."))?;
        let button = read(
            world
                .page()
                .get_by_role(AriaRole::Link, Some(exact_role(&link)))
                .bounding_box()
                .await,
            "The button could not be measured",
        )?
        .ok_or_else(|| format!("{link} is not drawn."))?;
        let middle = |found: &BoundingBox| found.y + found.height / 2.0;
        if (middle(&toggle) - middle(&button)).abs() >= toggle.height / 2.0 {
            return Err(format!(
                "{name} is at {} and {link} at {}.",
                middle(&toggle),
                middle(&button)
            ));
        }
        if toggle.x < button.x + button.width {
            return Err(format!(
                "{name} at {} is not after {link}, which ends at {}.",
                toggle.x,
                button.x + button.width
            ));
        }
        Ok(())
    })
    .await;
}

#[then(regex = r#"^the toggle "([^"]*)" is (offered|not offered)$"#)]
async fn the_toggle_is_offered(world: &mut WebWorld, name: String, offered: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            count_of(&toggle_named(world, &name)).await?,
            usize::from(offered == "offered"),
        )
    })
    .await;
}

// The help icon --------------------------------------------------------------------------------

fn list_help(world: &WebWorld) -> Locator {
    world.page().locator(".tournaments-bar a.dialog-help")
}

async fn list_help_drawn(world: &WebWorld) -> Locator {
    let help = list_help(world);
    help.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The list has no help icon: {failure}"));
    help
}

#[then(expr = "the list's help icon leads to {string}")]
async fn the_lists_help_icon_leads_to(world: &mut WebWorld, address: String) {
    let help = list_help_drawn(world).await;
    assert_eq!(
        help.get_attribute("href")
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be read: {failure}")),
        Some(address)
    );
}

#[then("the list's help icon opens another tab")]
async fn the_lists_help_icon_opens_another_tab(world: &mut WebWorld) {
    let help = list_help_drawn(world).await;
    assert_eq!(
        help.get_attribute("target")
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be read: {failure}")),
        Some("_blank".to_owned())
    );
}

#[then(expr = "the list has a help icon called {string}")]
async fn the_list_has_a_help_icon_called(world: &mut WebWorld, name: String) {
    assert_eq!(
        world
            .page()
            .locator(".tournaments-bar")
            .get_by_role(AriaRole::Link, Some(exact_role(&name)))
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The help icon could not be counted: {failure}")),
        1
    );
}

#[then(expr = "the list's help icon is level with {string}")]
async fn the_lists_help_icon_is_level_with(world: &mut WebWorld, label: String) {
    let icon = list_help_drawn(world)
        .await
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The help icon could not be measured: {failure}"));
    let button = world
        .page()
        .locator(".tournaments-bar")
        .get_by_role(AriaRole::Link, Some(exact_role(&label)));
    attached(&button).await;
    let button = button
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be measured: {failure}"));
    let (Some(icon), Some(button)) = (icon, button) else {
        panic!("One of them is not drawn.");
    };
    // On the same row: the icon's middle falls within the button's height.
    let middle = icon.y + icon.height / 2.0;
    assert!(
        middle >= button.y && middle <= button.y + button.height,
        "The icon's middle is {middle} pixels down, and {label} runs from {} to {}.",
        button.y,
        button.y + button.height
    );
}

// Waiting for what was sent to be answered -----------------------------------------------------

/// The status of the first answer to a request the page sends that `sends` picks out, by its path
/// and its method, once it is in.
pub struct Answer(oneshot::Receiver<u16>);

impl Answer {
    /// The status the request was answered with, or 0 where it was answered with nothing.
    ///
    /// # Panics
    ///
    /// Where no such request is answered within half a minute, as long as Playwright waits for
    /// one.
    pub async fn status(self) -> u16 {
        tokio::time::timeout(Duration::from_secs(30), self.0)
            .await
            .expect("The request waited for was never answered.")
            .expect("The page was watched until it was answered.")
    }
}

/// Watches the page for the first request `sends` picks out by its path and its method, and the
/// answer to it, as Playwright's `waitForResponse` does with a function in the TypeScript harness.
/// Watched for before what sends it is done, so that it cannot be missed.
///
/// Playwright for Rust waits for no response by a test of it, and its response event does not say
/// what request it answered, so the request is watched for as it is sent and then asked after
/// until its answer has come. Not as it finishes: a request answered with nothing to read, as an
/// add answered 201 is, was never said to have finished.
///
/// # Panics
///
/// Where the page cannot be watched.
pub async fn answer_to(
    page: &Page,
    sends: impl Fn(&str, &str) -> bool + Send + Sync + 'static,
) -> Answer {
    let (tell, told) = oneshot::channel::<u16>();
    let tell = Arc::new(Mutex::new(Some(tell)));
    let sends = Arc::new(sends);
    page.on_request(move |request: Request| {
        let tell = tell.clone();
        let sends = sends.clone();
        async move {
            if !sends(&path_of(&request.url()), &request.method()) {
                return Ok(());
            }
            let Some(tell) = tell.lock().expect("who to tell").take() else {
                return Ok(());
            };
            // Asked after apart from the watching, which every request the page sends waits on.
            tokio::spawn(async move {
                let status = loop {
                    if let Some(response) = request.existing_response() {
                        break response.status();
                    }
                    if request.failure().is_some() {
                        break 0;
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                };
                let _ = tell.send(status);
            });
            Ok(())
        }
    })
    .await
    .expect("the page watched");
    Answer(told)
}

// A competition's Players tab adds the player chosen in its drop-down with a button of its own
// rather than a form's, and sends nothing when nobody is chosen, as the tab does. Waited on like a
// form's, since a step that opened the page again before the add was answered would find nobody
// added: a scenario lost that race under the whole suite, and not on its own.
async fn adds_what_is_chosen(page: &Page, pressing: &Locator) -> bool {
    pressing
        .and_(&page.locator(".listed-adding button"))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("What is pressed could not be counted: {failure}"))
        == 1
        && !page
            .locator(".listed-adding .listed-choice")
            .input_value(None)
            .await
            .unwrap_or_else(|failure| panic!("The drop-down could not be read: {failure}"))
            .is_empty()
}

async fn waited_for(found: Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what}: {failure}"));
}

// Pressed, and waited on until what it does is done: a link followed, or a form's answer come back
// and acted on, so that the next step reads what pressing it did rather than the page as it was
// before.
#[given(expr = "{string} is pressed")]
#[when(expr = "{string} is pressed")]
async fn is_pressed(world: &mut WebWorld, option: String) {
    settled(world).await;
    let page = world.page();
    let from = path_of(&page.url());
    // What a form's button sends, where the page is one: creating a tournament from the new
    // tournament page, and changing one from its edit page.
    let answered = if from == "/admin/tournaments/new" {
        Some(
            answer_to(page, |to, method| {
                to == "/api/v1/tournaments" && method == "POST"
            })
            .await,
        )
    } else if from.ends_with("/edit") {
        Some(
            answer_to(page, |to, method| {
                to.starts_with("/api/site/tournaments/at/") && method == "PUT"
            })
            .await,
        )
    } else {
        None
    };
    // What a tab's form sends, on a tournament's page, which stays where it is and says what it
    // made of the answer: waited on until it has, so that the next step does not type into a form
    // still waiting to be told.
    let pressing = list_offers(world, &option);
    // A tab's form, or a modal dialog's form, which each stay where they are.
    let sends_a_tabs_form = pressing
        .and_(&page.locator(
            r#"form.tab-form button[type="submit"], dialog[open] form button[type="submit"]"#,
        ))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("What is pressed could not be counted: {failure}"))
        == 1
        || adds_what_is_chosen(page, &pressing).await;
    let sent_from_a_tab = if sends_a_tabs_form {
        // Where a tab's or dialog's form sends, which is /api/v1 for the routes that have moved
        // there and /api/site for those that have not.
        let sent_to = Regex::new(r"^/api/(?:site|v1)/tournaments/").expect("the pattern");
        Some(
            answer_to(page, move |to, method| {
                ["POST", "PUT"].contains(&method) && sent_to.is_match(to)
            })
            .await,
        )
    } else {
        None
    };
    pressing
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed: {failure}"));
    if let Some(sent) = sent_from_a_tab {
        sent.status().await;
        // Once the form has made what it will of the answer: a dialog says it is no longer busy,
        // or has closed.
        waited_for(
            page.locator(r#"dialog[open] form[aria-busy="false"], body:not(:has(dialog[open]))"#)
                .first(),
            "The dialog never settled",
        )
        .await;
        waited_for(
            page.locator(r#":is(#tab-panel, #page-list) section[aria-busy="false"]"#),
            "The tab never settled",
        )
        .await;
    }
    if let Some(answered) = answered {
        if (200..300).contains(&answered.status().await) {
            wait_for_address(page, |url| url.path() != from).await;
        } else {
            waited_for(
                page.locator(r#"form[aria-busy="false"]"#),
                "The form never settled",
            )
            .await;
        }
    }
    loaded(world).await;
}

#[then(expr = "{string} is at least {int} pixels tall")]
async fn is_at_least_pixels_tall(world: &mut WebWorld, option: String, least: i32) {
    let world = &*world;
    eventually(world, || async {
        // A button or a link by its words, or a field of an open dialog by its label, which is
        // drawn as the box around it and pressed anywhere in it.
        let field = world
            .page()
            .locator("dialog[open] label.field-box")
            .filter(FilterOptions::default().has(world.page().get_by_label(&option, true)));
        let found = if count_of(&field).await? > 0 {
            field
        } else {
            list_offers(world, &option)
        };
        let height = size_of(&found).await?.height;
        if height >= f64::from(least) {
            Ok(())
        } else {
            Err(format!("It is {height} pixels tall."))
        }
    })
    .await;
}

#[then("no tab is marked as the year chosen")]
async fn no_tab_is_marked_as_the_year_chosen(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if tab_years(world).await?.is_empty() {
            return Err("No year is a tab.".to_owned());
        }
        equal(
            count_of(&tabs(world).and_(&world.page().locator("[aria-current]"))).await?,
            0,
        )
    })
    .await;
}

#[then("the drop-down list selects no year")]
async fn the_drop_down_list_selects_no_year(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                drop_down(world).input_value(None).await,
                "The drop-down list could not be read",
            )?,
            String::new(),
        )
    })
    .await;
}
