//! The accounts page (`accounts.feature`), in a real browser. Each step names the section it is
//! about by its heading, since the two sections are laid out the same way and a field or a button
//! alone could be either's. The TypeScript is
//! `specs/web/admin/administrator/accounts/accounts.steps.ts`.
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, WaitForOptions, WaitForState};
use playwright_rs::{Locator, Page, Request};
use regex::Regex;

use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::people::option_of;
use crate::support::server_error::{A_SERVER_ERROR, answer_next_get};
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

/// `selector`, narrowed to what reads `words` and nothing else, as the TypeScript's `hasText`
/// with a pattern of the words escaped narrows it.
fn exactly(selector: &str, words: &str) -> String {
    format!(
        "{selector} >> internal:has-text={}",
        pattern_in_selector(&format!("^{}$", regex::escape(words)))
    )
}

/// What Playwright said went wrong, as what a check found wrong.
fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

fn sections(world: &WebWorld) -> Locator {
    world.page().locator("section.people")
}

fn section_called(world: &WebWorld, heading: &str) -> Locator {
    sections(world).filter(
        FilterOptions::default().has(world.page().locator(exactly(".people-heading", heading))),
    )
}

/// Waits until both sections say their lists are the answer to what was last asked: until then
/// each is busy, and what it shows is what it showed before. Then asks `check` again and again
/// until it is satisfied ([`retried`]), which leaves a step time to fail with what it found rather
/// than with the runner's word that it took too long.
///
/// # Panics
///
/// Where the sections never settle, or `check` is never satisfied.
async fn eventually<F, Fut>(world: &WebWorld, check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    world
        .page()
        .locator(r#"section.people[aria-busy="false"]"#)
        .nth(1)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The sections never settled: {failure}"));
    retried(check).await;
}

async fn open_the_accounts(world: &WebWorld) {
    world
        .page()
        .goto(
            &format!("{}/admin/administrator/accounts", world.base_url),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The accounts page did not open: {failure}"));
}

#[given("the accounts page is open")]
async fn the_accounts_page_is_open(world: &mut WebWorld) {
    open_the_accounts(world).await;
}

#[when("the accounts page is opened")]
async fn the_accounts_page_is_opened(world: &mut WebWorld) {
    open_the_accounts(world).await;
}

// The next time the page asks who holds the role, answered as a failure of the site's is: a server
// error, and a page rather than a code.
#[given(expr = "the accounts holding the role {string} are answered with a server error")]
async fn the_accounts_holding_the_role_are_answered_with_a_server_error(
    world: &mut WebWorld,
    role: String,
) {
    let at = format!(
        "/api/site/roles/{}/accounts",
        role.to_lowercase().replace(' ', "-")
    );
    let asks = Regex::new(&format!("^{}$", regex::escape(&at))).expect("the pattern");
    answer_next_get(world, asks, A_SERVER_ERROR, None).await;
}

async fn headings(world: &WebWorld) -> Result<Vec<String>, String> {
    Ok(said(
        sections(world)
            .locator(".people-heading")
            .all_inner_texts()
            .await,
    )?
    .iter()
    .map(|heading| heading.trim().to_owned())
    .collect())
}

#[then(expr = "the section {string} is on the page")]
async fn the_section_is_on_the_page(world: &mut WebWorld, heading: String) {
    eventually(world, || async {
        let found = headings(world).await?;
        if found.contains(&heading) {
            Ok(())
        } else {
            Err(format!("The sections are {found:?}."))
        }
    })
    .await;
}

#[then(expr = "the first section on the page is {string}")]
async fn the_first_section_on_the_page_is(world: &mut WebWorld, heading: String) {
    eventually(world, || async {
        let found = headings(world).await?;
        if found.first() == Some(&heading) {
            Ok(())
        } else {
            Err(format!("The sections are {found:?}."))
        }
    })
    .await;
}

/// The colours `found` is drawn in: its background, then its words.
async fn colours(found: &Locator) -> Result<Vec<String>, String> {
    said(
        found
            .evaluate::<Vec<String>, ()>(
                "(element) => {
                  const style = getComputedStyle(element);
                  return [style.backgroundColor, style.color];
                }",
                None,
            )
            .await,
    )
}

// The colours the section bar is drawn in, read from the page's own stylesheet rather than
// written here, so that the step holds whichever theme the page is in.
#[then(expr = "the heading of {string} is on the section bar's colour")]
async fn the_heading_of_is_on_the_section_bars_colour(world: &mut WebWorld, heading: String) {
    eventually(world, || async {
        let of_the_heading =
            colours(&section_called(world, &heading).locator(".people-heading")).await?;
        let of_the_bar = colours(&world.page().locator("nav.site-sections")).await?;
        if of_the_heading == of_the_bar {
            Ok(())
        } else {
            Err(format!(
                "The heading is drawn in {of_the_heading:?}, and the bar in {of_the_bar:?}."
            ))
        }
    })
    .await;
}

fn rows(world: &WebWorld, heading: &str) -> Locator {
    section_called(world, heading).locator("ul.listed > .listed-item")
}

async fn names_in(world: &WebWorld, heading: &str) -> Result<Vec<String>, String> {
    Ok(said(
        rows(world, heading)
            .locator(".listed-name")
            .all_inner_texts()
            .await,
    )?
    .iter()
    .map(|name| name.trim().to_owned())
    .collect())
}

fn row_of(world: &WebWorld, heading: &str, name: &str) -> Locator {
    rows(world, heading)
        .filter(FilterOptions::default().has(world.page().locator(exactly(".listed-name", name))))
}

#[then(expr = "{string} is listed in {string}")]
async fn is_listed_in(world: &mut WebWorld, name: String, heading: String) {
    eventually(world, || async {
        let names = names_in(world, &heading).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("Listed {names:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is not listed in {string}")]
async fn is_not_listed_in(world: &mut WebWorld, name: String, heading: String) {
    eventually(world, || async {
        let names = names_in(world, &heading).await?;
        if names.contains(&name) {
            Err(format!("Listed {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "{string} is listed once in {string}")]
async fn is_listed_once_in(world: &mut WebWorld, name: String, heading: String) {
    eventually(world, || async {
        let names = names_in(world, &heading).await?;
        let times = names.iter().filter(|each| **each == name).count();
        if times == 1 {
            Ok(())
        } else {
            Err(format!("{name} is listed {times} times: {names:?}."))
        }
    })
    .await;
}

#[then(expr = "the first listed in {string} is {string}")]
async fn the_first_listed_in_is(world: &mut WebWorld, heading: String, name: String) {
    eventually(world, || async {
        let names = names_in(world, &heading).await?;
        if names.first() == Some(&name) {
            Ok(())
        } else {
            Err(format!("Listed {names:?}."))
        }
    })
    .await;
}

/// That `found` matches exactly one thing on the page.
async fn one_of(found: &Locator) -> Result<(), String> {
    let count = said(found.count().await)?;
    if count == 1 {
        Ok(())
    } else {
        Err(format!("{count} match {}.", found.selector()))
    }
}

#[then(expr = "{string} in {string} offers {string}")]
async fn in_offers(world: &mut WebWorld, name: String, heading: String, option: String) {
    eventually(world, || async {
        one_of(&option_of(&row_of(world, &heading, &name), &option)).await
    })
    .await;
}

#[given(expr = "{string} is pressed on {string} in {string}")]
#[when(expr = "{string} is pressed on {string} in {string}")]
async fn is_pressed_on_in(world: &mut WebWorld, option: String, name: String, heading: String) {
    let button = option_of(&row_of(world, &heading, &name), &option);
    eventually(world, || one_of(&button)).await;
    button
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} on {name} could not be pressed: {failure}"));
}

// By its place rather than its words, which are in whatever language the page is in.
#[when(expr = "the way to remove the first {string} world ranking officer is pressed")]
async fn the_way_to_remove_the_first_world_ranking_officer_is_pressed(
    world: &mut WebWorld,
    sport: String,
) {
    let row = world
        .page()
        .locator(format!(
            r#"ul.listed[data-listed="{sport}-world-ranking-officer"] > .listed-item"#
        ))
        .first();
    let button = row.locator(".listed-options button");
    eventually(world, || one_of(&button)).await;
    button
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to remove could not be pressed: {failure}"));
}

fn field_in(world: &WebWorld, label: &str, heading: &str) -> Locator {
    section_called(world, heading).get_by_label(label, true)
}

#[then(expr = "{string} asks for {string}")]
async fn asks_for(world: &mut WebWorld, heading: String, label: String) {
    eventually(world, || async {
        one_of(&field_in(world, &label, &heading)).await
    })
    .await;
}

#[given(expr = "{string} is typed as the {string} in {string}")]
#[when(expr = "{string} is typed as the {string} in {string}")]
async fn is_typed_as_the_in(world: &mut WebWorld, words: String, label: String, heading: String) {
    eventually(world, || async {
        one_of(&field_in(world, &label, &heading)).await
    })
    .await;
    field_in(world, &label, &heading)
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be typed in: {failure}"));
}

/// What the page has asked and not yet been answered, and when it last sent or was answered.
struct Traffic {
    waiting: usize,
    last: Instant,
}

/// Watches every request the page sends from now on, until it is answered or fails.
///
/// # Panics
///
/// Where the page cannot be watched.
async fn watch_traffic(page: &Page) -> Arc<Mutex<Traffic>> {
    let traffic = Arc::new(Mutex::new(Traffic {
        waiting: 0,
        last: Instant::now(),
    }));
    let watched = traffic.clone();
    page.on_request(move |request: Request| {
        let traffic = watched.clone();
        async move {
            {
                let mut now = traffic.lock().expect("the traffic");
                now.waiting += 1;
                now.last = Instant::now();
            }
            // Asked after apart from the watching, which every request the page sends waits on.
            tokio::spawn(async move {
                while request.existing_response().is_none() && request.failure().is_none() {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                let mut now = traffic.lock().expect("the traffic");
                now.waiting -= 1;
                now.last = Instant::now();
            });
            Ok(())
        }
    })
    .await
    .expect("the page watched");
    traffic
}

/// Waits until the page has asked nothing for half a second, as Playwright's `networkidle` does,
/// which Playwright for Rust only guesses at by the page having loaded.
///
/// # Panics
///
/// Where the page is still asking after half a minute.
async fn quiet(traffic: &Mutex<Traffic>) {
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        {
            let now = traffic.lock().expect("the traffic");
            if now.waiting == 0 && now.last.elapsed() >= Duration::from_millis(500) {
                return;
            }
        }
        assert!(Instant::now() < until, "The page never stopped asking.");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[given(expr = "{string} is pressed in {string}")]
#[when(expr = "{string} is pressed in {string}")]
async fn is_pressed_in(world: &mut WebWorld, words: String, heading: String) {
    let traffic = watch_traffic(world.page()).await;
    section_called(world, &heading)
        .locator(exactly("form button", &words))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be pressed: {failure}"));
    // Until what pressing it sent has been answered, which a page opened again straight after
    // would otherwise not have waited for.
    quiet(&traffic).await;
}

async fn value_comes_to_be(world: &WebWorld, label: &str, heading: &str, expected: &str) {
    eventually(world, || async {
        let value = said(field_in(world, label, heading).input_value(None).await)?;
        if value == expected {
            Ok(())
        } else {
            Err(format!("{label} in {heading} says {value:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} in {string} is empty")]
async fn in_is_empty(world: &mut WebWorld, label: String, heading: String) {
    value_comes_to_be(world, &label, &heading, "").await;
}

#[then(expr = "{string} in {string} says {string}")]
async fn in_says(world: &mut WebWorld, label: String, heading: String, words: String) {
    value_comes_to_be(world, &label, &heading, &words).await;
}

#[then(expr = "{string} in {string} has the focus")]
async fn in_has_the_focus(world: &mut WebWorld, label: String, heading: String) {
    eventually(world, || async {
        let focused = said(
            field_in(world, &label, &heading)
                .evaluate::<bool, ()>("(element) => element === document.activeElement", None)
                .await,
        )?;
        if focused {
            Ok(())
        } else {
            Err(format!("{label} in {heading} does not have the focus."))
        }
    })
    .await;
}

// Read by its code, which is the contract, from what is said beneath the field, which is tied to
// it so that it is read out with it.
#[given(expr = "{string} in {string} is refused with {string}")]
#[then(expr = "{string} in {string} is refused with {string}")]
async fn in_is_refused_with(world: &mut WebWorld, label: String, heading: String, code: String) {
    eventually(world, || async {
        let message = section_called(world, &heading).locator(".field-message");
        let count = said(message.count().await)?;
        if count != 1 {
            return Err(format!("Nothing is said beneath {label}."));
        }
        let refused = said(message.get_attribute("data-refused").await)?;
        if refused.as_deref() != Some(code.as_str()) {
            return Err(format!("{label} is refused with {refused:?}."));
        }
        let id = said(message.get_attribute("id").await)?;
        let described = said(
            field_in(world, &label, &heading)
                .get_attribute("aria-describedby")
                .await,
        )?
        .unwrap_or_default();
        match id {
            Some(id) if described.split(' ').any(|each| each == id) => Ok(()),
            _ => Err(format!("What is said is not tied to {label}.")),
        }
    })
    .await;
}

// Said in the section rather than beneath its field, since it is about the section as a whole:
// read by its code, which is the contract. Each read waits only half a second for it to be there,
// as the TypeScript's does, so that one not drawn yet is asked about again rather than waited out.
#[then(expr = "the section {string} says it was refused with {string}")]
async fn the_section_says_it_was_refused_with(world: &mut WebWorld, heading: String, code: String) {
    eventually(world, || async {
        let refusal = section_called(world, &heading).locator(".people-refused");
        said(
            refusal
                .wait_for(
                    WaitForOptions::builder()
                        .state(WaitForState::Attached)
                        .timeout(500.0)
                        .build(),
                )
                .await,
        )?;
        let refused = said(refusal.get_attribute("data-refused").await)?;
        if refused.as_deref() == Some(code.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "The section {heading} was refused with {refused:?}."
            ))
        }
    })
    .await;
}

#[then(expr = "nothing is said beneath {string} in {string}")]
async fn nothing_is_said_beneath_in(world: &mut WebWorld, label: String, heading: String) {
    eventually(world, || async {
        let described = said(
            field_in(world, &label, &heading)
                .get_attribute("aria-describedby")
                .await,
        )?;
        if described.is_none() {
            Ok(())
        } else {
            Err(format!("Something is said beneath {label}."))
        }
    })
    .await;
}

// An account's name is theirs, and nobody's language. Read once the lists have come, so that the
// words of an empty list are not all that is read.
#[then("every word in the admin's content but the accounts' names is in the test locale")]
async fn every_word_in_the_admins_content_but_the_accounts_names_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let listed = world.page().locator("ul.listed > .listed-item");
    eventually(world, || async {
        if said(listed.count().await)? > 0 {
            Ok(())
        } else {
            Err("Nobody is listed yet.".to_owned())
        }
    })
    .await;
    let stray = unmarked_within(world, "main", &[".listed-name"]).await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}."
    );
}

/// That `thing` is laid out at least `pixels` tall.
async fn tall_enough(thing: &Locator, pixels: u32) -> Result<(), String> {
    let Some(laid_out) = said(thing.bounding_box().await)? else {
        return Err("It is not laid out.".to_owned());
    };
    if laid_out.height >= f64::from(pixels) {
        Ok(())
    } else {
        Err(format!("It is {} pixels tall.", laid_out.height))
    }
}

#[then(expr = "{string} in {string} is at least {int} pixels tall")]
async fn in_is_at_least_pixels_tall(
    world: &mut WebWorld,
    words: String,
    heading: String,
    pixels: u32,
) {
    eventually(world, || async {
        tall_enough(
            &section_called(world, &heading).locator(exactly("form button", &words)),
            pixels,
        )
        .await
    })
    .await;
}

#[then(expr = "{string} on {string} in {string} is at least {int} pixels tall")]
async fn on_in_is_at_least_pixels_tall(
    world: &mut WebWorld,
    option: String,
    name: String,
    heading: String,
    pixels: u32,
) {
    eventually(world, || async {
        tall_enough(&option_of(&row_of(world, &heading, &name), &option), pixels).await
    })
    .await;
}
