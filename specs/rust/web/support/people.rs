//! The steps the Managers and Scorers tabs share (`managers_tab.feature`, `scorers_tab.feature`),
//! which are one tab for two parts a reader can have in a tournament. Each is said of the part it
//! is about, "the scorer" or "the manager", and read from that tab's list. The TypeScript
//! harness's is `specs/web/support/people.ts`.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cucumber::{given, then, when};
use playwright_rs::protocol::{
    FilterOptions, FulfillOptions, GetByRoleOptions, WaitForOptions, WaitForState,
};
use playwright_rs::{AriaRole, Locator};
use url::Url;

use super::icons::assert_drawn_as_trash_can;
use super::marks::unmarked_within;
use super::modal_dialog::pattern_in_selector;
use super::tournament_page::{Tab, eventually, open_tab, tab_panel};
use super::world::WebWorld;

// "scorer" and "scorers" alike name the part.
fn part_of(said: &str) -> Tab {
    if said.starts_with("manager") {
        Tab::Managers
    } else {
        Tab::Scorers
    }
}

/// A pattern matching `words` as they are, the whole of them and nothing more, written as
/// Playwright reads a pattern in a selector.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    pattern_in_selector(&format!("^{escaped}$"))
}

/// What Playwright said went wrong, as what a check found wrong.
fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

/// Nothing wrong where `holds`, and otherwise what is wrong.
fn holds(holds: bool, wrong: impl FnOnce() -> String) -> Result<(), String> {
    if holds { Ok(()) } else { Err(wrong()) }
}

fn rows(world: &WebWorld, part: Tab) -> Locator {
    tab_panel(world).locator(format!(
        r#"ul[data-listed="{}"] > .listed-item"#,
        part.name()
    ))
}

fn row_of(world: &WebWorld, part: Tab, name: &str) -> Locator {
    rows(world, part).filter(FilterOptions::default().has(world.page().locator(format!(
        ".listed-name >> internal:has-text={}",
        exactly(name)
    ))))
}

async fn names_of(world: &WebWorld, part: Tab) -> Result<Vec<String>, String> {
    Ok(said(
        rows(world, part)
            .locator(".listed-name")
            .all_inner_texts()
            .await,
    )?
    .iter()
    .map(|name| name.trim().to_owned())
    .collect())
}

/// The option `option` of `row`, by the name it is read out by, which for Remove is not what is
/// shown: it is drawn as a trash can.
pub fn option_of(row: &Locator, option: &str) -> Locator {
    row.locator(".listed-options").get_by_role(
        AriaRole::Button,
        Some(GetByRoleOptions::default().name(option).exact(true)),
    )
}

#[given(regex = r#"^the (scorers|managers) of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the (scorers|managers) of "([^"]*)" are open(?:ed)?$"#)]
async fn the_people_of_are_opened(world: &mut WebWorld, part: String, name: String) {
    open_tab(world, &name, part_of(&part)).await;
}

#[then(regex = r#"^the (scorer|manager) "([^"]*)" is listed$"#)]
async fn the_person_is_listed(world: &mut WebWorld, part: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_of(world, part_of(&part)).await?;
        holds(names.contains(&name), || format!("The list is {names:?}."))
    })
    .await;
}

#[then(regex = r#"^the (scorer|manager) "([^"]*)" is listed once$"#)]
async fn the_person_is_listed_once(world: &mut WebWorld, part: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_of(world, part_of(&part)).await?;
        let times = names.iter().filter(|each| **each == name).count();
        holds(times == 1, || {
            format!("{name} is listed {times} times in {names:?}.")
        })
    })
    .await;
}

#[then(regex = r#"^the (scorer|manager) "([^"]*)" is not listed$"#)]
async fn the_person_is_not_listed(world: &mut WebWorld, part: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_of(world, part_of(&part)).await?;
        holds(!names.contains(&name), || format!("The list is {names:?}."))
    })
    .await;
}

#[then(regex = r#"^the first (scorer|manager) listed is "([^"]*)"$"#)]
async fn the_first_person_listed_is(world: &mut WebWorld, part: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let names = names_of(world, part_of(&part)).await?;
        holds(names.first() == Some(&name), || {
            format!("The list is {names:?}.")
        })
    })
    .await;
}

#[then(regex = r"^(\d+) (?:scorers?|managers?) (?:is|are) listed$")]
async fn so_many_are_listed(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        let listed = said(
            tab_panel(world)
                .locator("ul[data-listed] > .listed-item")
                .count()
                .await,
        )?;
        holds(listed == count, || format!("{listed} are listed."))
    })
    .await;
}

#[then(regex = r#"^Remove for the (scorer|manager) "([^"]*)" is a trash can$"#)]
async fn remove_for_the_person_is_a_trash_can(world: &mut WebWorld, part: String, name: String) {
    let world = &*world;
    // Asked until it holds, as the TypeScript harness asks it: the trash can's own assertion
    // panics, so it is asked once the row's button is there to be asked about.
    let remove = row_of(world, part_of(&part), &name)
        .locator(r#".listed-options button[data-action="remove"]"#);
    eventually(world, || async {
        let found = said(remove.count().await)?;
        holds(found == 1, || {
            format!("{name} has {found} ways to be removed.")
        })
    })
    .await;
    assert_drawn_as_trash_can(&remove).await;
}

#[then(regex = r#"^the (scorer|manager) "([^"]*)" offers "([^"]*)"$"#)]
async fn the_person_offers(world: &mut WebWorld, part: String, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        let found = said(
            option_of(&row_of(world, part_of(&part), &name), &option)
                .count()
                .await,
        )?;
        holds(found == 1, || {
            format!("{name} offers {option} {found} times.")
        })
    })
    .await;
}

#[then(regex = r#"^the (scorer|manager) "([^"]*)" does not offer "([^"]*)"$"#)]
async fn the_person_does_not_offer(
    world: &mut WebWorld,
    part: String,
    name: String,
    option: String,
) {
    let world = &*world;
    eventually(world, || async {
        let row = row_of(world, part_of(&part), &name);
        let rows_found = said(row.count().await)?;
        holds(rows_found == 1, || {
            format!("{name} is listed {rows_found} times.")
        })?;
        let found = said(option_of(&row, &option).count().await)?;
        holds(found == 0, || format!("{name} offers {option}."))
    })
    .await;
}

#[given(regex = r#"^"([^"]*)" is pressed on the (scorer|manager) "([^"]*)"$"#)]
#[when(regex = r#"^"([^"]*)" is pressed on the (scorer|manager) "([^"]*)"$"#)]
async fn is_pressed_on_the_person(
    world: &mut WebWorld,
    option: String,
    part: String,
    name: String,
) {
    let world = &*world;
    let button = option_of(&row_of(world, part_of(&part), &name), &option);
    eventually(world, || async {
        let found = said(button.count().await)?;
        holds(found == 1, || {
            format!("{name} offers {option} {found} times.")
        })
    })
    .await;
    button
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed: {failure}"));
}

// By its place rather than its words, which are in whatever language the page is in.
const PLACES: [&str; 2] = ["first", "second"];

#[when(
    regex = r#"^(?:"Remove" is pressed on|the way to remove) the (first|second) (scorer|manager)(?: is pressed)?$"#
)]
async fn remove_is_pressed_on_the_nth_person(world: &mut WebWorld, place: String, part: String) {
    let world = &*world;
    let index = PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place the pattern allows");
    let row = rows(world, part_of(&part)).nth(i32::try_from(index).expect("a small place"));
    let buttons = row.locator(".listed-options button");
    eventually(world, || async {
        let found = said(buttons.count().await)?;
        holds(found == 1, || {
            format!("The {place} {part} has {found} buttons.")
        })
    })
    .await;
    buttons
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Remove could not be pressed: {failure}"));
}

#[then(regex = r"^the tab says there are no (scorers|managers)$")]
async fn the_tab_says_there_are_none(world: &mut WebWorld, part: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = said(rows(world, part_of(&part)).count().await)?;
        holds(listed == 0, || format!("{listed} are listed."))?;
        let none = said(tab_panel(world).locator(".listed-none").count().await)?;
        holds(none == 1, || {
            "The tab does not say there are none.".to_owned()
        })
    })
    .await;
}

#[then(regex = r"^the tab does not say there are no (scorers|managers)$")]
async fn the_tab_does_not_say_there_are_none(world: &mut WebWorld, part: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = said(rows(world, part_of(&part)).count().await)?;
        holds(listed > 0, || "Nobody is listed.".to_owned())?;
        let none = said(tab_panel(world).locator(".listed-none").count().await)?;
        holds(none == 0, || "The tab says there are none.".to_owned())
    })
    .await;
}

#[then(regex = r#"^"([^"]*)" is above the (scorers|managers)$"#)]
async fn is_above_the_people(world: &mut WebWorld, label: String, part: String) {
    let world = &*world;
    eventually(world, || async {
        let field = said(
            tab_panel(world)
                .locator("form.tab-form")
                .get_by_label(&label, true)
                .bounding_box()
                .await,
        )?;
        let list = said(
            tab_panel(world)
                .locator(format!(r#"ul[data-listed="{}"]"#, part_of(&part).name()))
                .bounding_box()
                .await,
        )?;
        let (Some(field), Some(list)) = (field, list) else {
            return Err("One is not laid out.".to_owned());
        };
        holds(field.y + field.height <= list.y, || {
            "The field is not above.".to_owned()
        })
    })
    .await;
}

async fn tall_enough(thing: &Locator, pixels: f64) -> Result<(), String> {
    let found = said(thing.bounding_box().await)?;
    let found = found.ok_or_else(|| "It is not laid out.".to_owned())?;
    holds(found.height >= pixels, || {
        format!("It is {} pixels tall.", found.height)
    })
}

#[then(expr = "the button {string} is at least {int} pixels tall")]
async fn the_button_is_at_least_pixels_tall(world: &mut WebWorld, words: String, pixels: u32) {
    let world = &*world;
    let button =
        tab_panel(world).locator(format!("button >> internal:has-text={}", exactly(&words)));
    eventually(world, || tall_enough(&button, f64::from(pixels))).await;
}

#[then(regex = r#"^"([^"]*)" on the (scorer|manager) "([^"]*)" is at least (\d+) pixels tall$"#)]
async fn the_option_is_at_least_pixels_tall(
    world: &mut WebWorld,
    option: String,
    part: String,
    name: String,
    pixels: u32,
) {
    let world = &*world;
    let found = option_of(&row_of(world, part_of(&part), &name), &option);
    eventually(world, || tall_enough(&found, f64::from(pixels))).await;
}

// The tab's own field, found by its name rather than its label, which is in whatever language the
// page is in.
fn address_field(world: &WebWorld) -> Locator {
    tab_panel(world).locator(r#"form.tab-form input[name="emailAddress"]"#)
}

#[given(expr = "{string} is typed into the tab's email address")]
#[when(expr = "{string} is typed into the tab's email address")]
async fn is_typed_into_the_tabs_email_address(world: &mut WebWorld, words: String) {
    address_field(world)
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("The email address could not be typed: {failure}"));
}

#[when("the tab's email address is sent")]
async fn the_tabs_email_address_is_sent(world: &mut WebWorld) {
    tab_panel(world)
        .locator(r#"form.tab-form button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The email address could not be sent: {failure}"));
}

#[then("something is said beneath the tab's email address")]
async fn something_is_said_beneath_the_tabs_email_address(world: &mut WebWorld) {
    tab_panel(world)
        .locator("form.tab-form .field-message")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("Nothing is said beneath it: {failure}"));
}

// The tournament's list answered as an error of the site's is, with no code of its own. Once
// only, as the list is asked for once when the tab is opened.
#[given(regex = r#"^the (scorers|managers) of "([^"]*)" are answered with a server error$"#)]
async fn the_people_of_are_answered_with_a_server_error(
    world: &mut WebWorld,
    part: String,
    name: String,
) {
    let tournament = world
        .tournaments
        .get(&name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
        .id
        .clone();
    let after_slash = tournament
        .find('/')
        .map_or(tournament.as_str(), |at| &tournament[at + 1..]);
    let at = format!("/api/site/tournaments/{after_slash}/{part}");
    // Every request is looked at and only the list's answered, as the TypeScript harness's
    // matches by the path alone; playwright-rs matches only by a pattern, and has no number of
    // times, so the once is counted here.
    let answered = Arc::new(AtomicBool::new(false));
    world
        .page()
        .route("**/*", move |route| {
            let at = at.clone();
            let answered = answered.clone();
            async move {
                let request = route.request();
                let ours = Url::parse(&request.url()).is_ok_and(|url| url.path() == at);
                if !ours || request.method() != "GET" || answered.swap(true, Ordering::SeqCst) {
                    return route.fallback(None).await;
                }
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .status(500)
                            .content_type("text/html")
                            .body_string("Something went wrong.")
                            .build(),
                    )
                    .await
            }
        })
        .await
        .expect("the list answered with a server error");
}

#[then(expr = "the tab says it was refused with {string}")]
async fn the_tab_says_it_was_refused_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    let refused = tab_panel(world).locator(".people-refused");
    eventually(world, || async {
        // Waited for half a second at a time, as the TypeScript harness reads it, so that a
        // refusal not yet drawn is asked about again rather than waited out.
        said(
            refused
                .wait_for(
                    WaitForOptions::builder()
                        .state(WaitForState::Attached)
                        .timeout(500.0)
                        .build(),
                )
                .await,
        )?;
        let found = said(refused.get_attribute("data-refused").await)?;
        holds(found.as_deref() == Some(code.as_str()), || {
            format!("The tab was refused with {found:?}.")
        })
    })
    .await;
}

#[then("the tab says nothing was refused")]
async fn the_tab_says_nothing_was_refused(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let found = said(tab_panel(world).locator(".people-refused").count().await)?;
        holds(found == 0, || "The tab says it was refused.".to_owned())
    })
    .await;
}

// Somebody's name is theirs, and nobody's language. What the reader typed is in the field, and
// not among the tab's words.
#[then(
    regex = r"^every word in the tab but the (?:scorers|managers)' names is in the test locale$"
)]
async fn every_word_in_the_tab_but_the_names_is_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    // Asked until it holds, as the TypeScript harness asks it. Reading for marks panics where
    // there is nothing to read, so the tab's words are waited for before they are read.
    eventually(world, || async {
        let found = said(world.page().locator("#tab-panel section").count().await)?;
        holds(found > 0, || "The tab has nothing in it.".to_owned())?;
        let stray = unmarked_within(world, "#tab-panel section", &[".listed-name"]).await;
        holds(stray.is_empty(), || {
            format!("Words in the tab came from elsewhere: {stray:?}")
        })
    })
    .await;
}
