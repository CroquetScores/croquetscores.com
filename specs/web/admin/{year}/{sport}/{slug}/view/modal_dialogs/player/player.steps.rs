//! The player dialog (`player.feature`), open over a tournament's page. What finds a field, presses
//! a button and reads a modal dialog is shared with the admin's other forms and dialogs; these are
//! what the player dialog adds.
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::protocol::{
    ClickOptions, Request, ResponseObject, SelectOption, WaitForOptions, WaitForState,
};
use playwright_rs::{BoundingBox, Locator};
use regex::Regex;
use tokio::sync::oneshot;
use url::Url;

use crate::support::kept::{KeptPlayer, kept_of};
use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::{dialog_of, opened, pattern_in_selector, status};
use crate::support::page_reads::{attached, attached_within, read, trimmed};
use crate::support::tournament_page::{eventually, retried, settled, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;
use crate::support::world_ranking_players::world_ranking_player_id;

// The open dialog as a selector rather than a locator, for the page to be asked about and for the
// marks to be looked for within: the one `dialog_of` finds.
const OPEN: &str = "dialog[open]";

/// What a scenario is waiting to be answered: the next answer the page is given that `wanted`
/// takes, by its address and the method it was asked with. Listened for before what makes the
/// request is done, as Playwright's `waitForResponse` is begun, so that an answer that comes
/// quickly is not missed.
///
/// Playwright for Rust has a listener that cannot be taken away and no wait with a test of the
/// answer, so each listener is left in place, and does nothing once it has told of its answer.
/// An answer there does not say what it was asked with, so the requests `wanted` takes are noted
/// as they are sent, and the first answer to an address among them is the one told of. Not the
/// request's being finished, which is told of for some answers and not for others.
///
/// # Panics
///
/// Where the page cannot be listened to.
pub async fn next_answer(
    world: &WebWorld,
    wanted: impl Fn(&Url, &str) -> bool + Send + Sync + 'static,
) -> oneshot::Receiver<()> {
    let (tell, told) = oneshot::channel();
    let tell = Arc::new(Mutex::new(Some(tell)));
    let asked = Arc::new(Mutex::new(HashSet::<String>::new()));
    let noting = asked.clone();
    world
        .page()
        .on_request(move |request: Request| {
            let address = request.url();
            if Url::parse(&address).is_ok_and(|url| wanted(&url, &request.method())) {
                noting.lock().expect("what was asked").insert(address);
            }
            async { Ok(()) }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    world
        .page()
        .on_response(move |response: ResponseObject| {
            let taken = asked
                .lock()
                .expect("what was asked")
                .contains(response.url());
            let tell = tell.clone();
            async move {
                if taken && let Some(tell) = tell.lock().expect("who to tell").take() {
                    let _ = tell.send(());
                }
                Ok(())
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    told
}

/// Waits for the answer [`next_answer`] listens for, as long as Playwright waits for one.
///
/// # Panics
///
/// Where no such answer comes in thirty seconds.
pub async fn answered(told: oneshot::Receiver<()>) {
    tokio::time::timeout(Duration::from_secs(30), told)
        .await
        .expect("The site never answered.")
        .expect("The page stopped being listened to.");
}

// Opened ------------------------------------------------------------------------

#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is open$"
)]
async fn the_dialog_is_open(world: &mut WebWorld) {
    opened(world).await;
}

async fn is_modal(found: &Locator) -> bool {
    attached(found).await;
    found
        .evaluate("(element) => element.matches(':modal')", None::<()>)
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be asked: {failure}"))
}

// A <dialog> shown by showModal() is modal: the browser says so to a screen reader, and makes
// everything outside it unreachable.
#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is announced as a modal dialog$"
)]
async fn the_dialog_is_announced_as_a_modal_dialog(world: &mut WebWorld) {
    opened(world).await;
    assert!(
        is_modal(&dialog_of(world)).await,
        "The dialog is not announced as a modal dialog."
    );
}

#[then(
    regex = r#"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is named "([^"]*)"$"#
)]
async fn the_dialog_is_named(world: &mut WebWorld, name: String) {
    opened(world).await;
    let labelled_by = dialog_of(world)
        .get_attribute("aria-labelledby")
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"))
        .expect("The dialog is named by nothing.");
    let named = world
        .page()
        .locator(format!("#{labelled_by}"))
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("What names the dialog could not be read: {failure}"));
    assert_eq!(named.trim(), name);
}

#[then(
    regex = r#"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog asks for "([^"]*)"$"#
)]
async fn the_dialog_asks_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let world = &*world;
    // A field may arrive once the dialog has learned what it is for, as a test's group does once
    // the tournament has said what its format has.
    retried(|| async {
        let count = read(
            dialog_of(world).get_by_label(&label, true).count().await,
            "The dialog could not be read",
        )?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The dialog asks for {label} {count} times."))
        }
    })
    .await;
}

// The page beneath is inert while the dialog is open, so the name is pressed where it lies whether
// or not anything there will take it, and not waited on to become pressable, which it never will.
#[when("the site's name in the header is pressed")]
async fn the_sites_name_in_the_header_is_pressed(world: &mut WebWorld) {
    let _ = world
        .page()
        .locator("header .site-name")
        .click(Some(
            ClickOptions::builder().force(true).timeout(2000.0).build(),
        ))
        .await;
}

async fn active_element(world: &WebWorld) -> String {
    world
        .page()
        .evaluate::<(), String>("document.activeElement?.outerHTML ?? ''", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

async fn focus_in_dialog(world: &WebWorld) -> bool {
    world
        .page()
        .evaluate::<(), bool>(
            &format!(
                "document.querySelector({})?.contains(document.activeElement) ?? false",
                serde_json::to_string(OPEN).expect("the selector written as JSON")
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
}

// Pressed until the focus is back where it started, and never more than the dialog has things to
// press twice over: a focus that leaves the dialog would otherwise go round the whole page first.
async fn go_round(world: &mut WebWorld, key: &str) {
    opened(world).await;
    let started_at = active_element(world).await;
    world.focus_never_left = Some(focus_in_dialog(world).await);
    for _ in 0..20 {
        world
            .page()
            .keyboard()
            .press(key, None)
            .await
            .unwrap_or_else(|failure| panic!("{key} could not be pressed: {failure}"));
        if !focus_in_dialog(world).await {
            world.focus_never_left = Some(false);
        }
        if active_element(world).await == started_at {
            return;
        }
    }
}

#[when("Tab is pressed until the focus comes round again")]
async fn tab_is_pressed_until_the_focus_comes_round_again(world: &mut WebWorld) {
    go_round(world, "Tab").await;
}

#[when("Shift and Tab are pressed until the focus comes round again")]
async fn shift_and_tab_are_pressed_until_the_focus_comes_round_again(world: &mut WebWorld) {
    go_round(world, "Shift+Tab").await;
}

#[then(
    regex = r"^the focus never left the (?:players|player|score|competition|team player|team|test|carry forward) dialog$"
)]
async fn the_focus_never_left_the_dialog(world: &mut WebWorld) {
    assert_eq!(
        world.focus_never_left,
        Some(true),
        "The focus left the dialog."
    );
}

// Its flag -------------------------------------------------------------------------

fn flag_list(world: &WebWorld) -> Locator {
    dialog_of(world).locator("#field-flag")
}

// The flags are asked for once the dialog is open, so they are waited on: every flag there is,
// which takes a moment to arrive.
async fn flags_offered(world: &WebWorld) -> Vec<String> {
    flag_list(world)
        .locator("option")
        .nth(1)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(10_000.0)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("No flags arrived: {failure}"));
    trimmed(
        flag_list(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The flags could not be read: {failure}")),
    )
}

#[given(expr = "the flag {string} is chosen")]
#[when(expr = "the flag {string} is chosen")]
async fn the_flag_is_chosen(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    flag_list(world)
        .select_option(SelectOption::Label(flag.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("The flag {flag} could not be chosen: {failure}"));
}

#[given("none is chosen for the flag")]
#[when("none is chosen for the flag")]
async fn none_is_chosen_for_the_flag(world: &mut WebWorld) {
    flags_offered(world).await;
    flag_list(world)
        .select_option(SelectOption::Value(String::new()), None)
        .await
        .unwrap_or_else(|failure| panic!("No flag could be chosen: {failure}"));
}

#[then("no flag is chosen")]
async fn no_flag_is_chosen(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            flag_list(world).input_value(None).await,
            "The flag could not be read",
        )?;
        if chosen.is_empty() {
            Ok(())
        } else {
            Err(format!("The flag {chosen} is chosen."))
        }
    })
    .await;
}

#[then(expr = "the flag chosen is {string}")]
async fn the_flag_chosen_is(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            flag_list(world)
                .locator("option:checked")
                .inner_text()
                .await,
            "The flag could not be read",
        )?;
        if chosen.trim() == flag {
            Ok(())
        } else {
            Err(format!("The flag chosen is {chosen:?}."))
        }
    })
    .await;
}

#[then("the first flag offered is none")]
async fn the_first_flag_offered_is_none(world: &mut WebWorld) {
    flags_offered(world).await;
    let value = flag_list(world)
        .locator("option")
        .first()
        .get_attribute("value")
        .await
        .unwrap_or_else(|failure| panic!("The first flag could not be read: {failure}"));
    assert_eq!(
        value.as_deref(),
        Some(""),
        "The first flag offered is not none."
    );
}

#[then(expr = "the flag {string} is offered")]
async fn the_flag_is_offered(world: &mut WebWorld, flag: String) {
    assert!(
        flags_offered(world).await.contains(&flag),
        "{flag} is not offered."
    );
}

#[then(expr = "the flag {string} is offered before the flag {string}")]
async fn the_flag_is_offered_before_the_flag(world: &mut WebWorld, one: String, other: String) {
    let flags = flags_offered(world).await;
    let one_at = flags
        .iter()
        .position(|each| *each == one)
        .unwrap_or_else(|| panic!("{one} is not offered."));
    let other_at = flags
        .iter()
        .position(|each| *each == other)
        .unwrap_or_else(|| panic!("{other} is not offered."));
    assert!(one_at < other_at, "{one} is offered after {other}.");
}

#[then(expr = "the list of flags has {int} lines drawn in it")]
async fn the_list_of_flags_has_lines_drawn_in_it(world: &mut WebWorld, count: usize) {
    flags_offered(world).await;
    let drawn = flag_list(world)
        .locator("hr")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The flags could not be read: {failure}"));
    assert_eq!(
        drawn, count,
        "The list of flags has {drawn} lines drawn in it."
    );
}

// A line is drawn after a flag when the next thing in the list is one. The flag is read as a
// pattern, and not escaped.
#[then(expr = "a line is drawn in the list of flags after {string}")]
async fn a_line_is_drawn_in_the_list_of_flags_after(world: &mut WebWorld, flag: String) {
    flags_offered(world).await;
    let option = flag_list(world).locator("option").locator(format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{flag}$"))
    ));
    attached(&option).await;
    let next: Option<String> = option
        .evaluate(
            "(option) => option.nextElementSibling?.tagName ?? null",
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("The flag {flag} could not be asked: {failure}"));
    assert_eq!(
        next.as_deref(),
        Some("HR"),
        "No line is drawn after {flag}."
    );
}

// What it says -----------------------------------------------------------------------

async fn status_says(world: &WebWorld) -> Result<String, String> {
    read(
        status(world).inner_text().await,
        "What the dialog says could not be read",
    )
}

/// That what the dialog says has `name` in it, once it does.
///
/// # Panics
///
/// Where it never does.
pub async fn says_was_added(world: &WebWorld, name: &str) {
    eventually(world, || async {
        let said = status_says(world).await?;
        if said.contains(name) {
            Ok(())
        } else {
            Err(format!("The dialog says {said}."))
        }
    })
    .await;
}

/// That the dialog says nothing of what was added, once it does.
///
/// # Panics
///
/// Where it never does.
pub async fn says_nothing_was_added(world: &WebWorld) {
    eventually(world, || async {
        let said = status_says(world).await?;
        if said.trim().is_empty() {
            Ok(())
        } else {
            Err(format!("The dialog says {said}."))
        }
    })
    .await;
}

/// That the dialog says something of what was added, once it does: a status is read out when
/// what it says changes, without the reader being taken to it.
///
/// # Panics
///
/// Where it never does.
pub async fn says_something(world: &WebWorld) {
    eventually(world, || async {
        let said = status_says(world).await?;
        if said.trim().is_empty() {
            Err("The dialog says nothing.".to_owned())
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(
    regex = r#"^the (?:player|team player|team|test|carry forward) dialog says "([^"]*)" was added$"#
)]
async fn the_dialog_says_was_added(world: &mut WebWorld, name: String) {
    says_was_added(world, &name).await;
}

#[then(
    regex = r"^the (?:player dialog says nobody|team dialog says no team|test dialog says no test) was added$"
)]
async fn the_dialog_says_nobody_was_added(world: &mut WebWorld) {
    says_nothing_was_added(world).await;
}

#[then(
    regex = r"^what the (?:player dialog says about who|team dialog says about which team|test dialog says about which test) was added is announced$"
)]
async fn what_the_dialog_says_is_announced(world: &mut WebWorld) {
    says_something(world).await;
}

#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog says what it refused$"
)]
async fn the_dialog_says_what_it_refused(world: &mut WebWorld) {
    dialog_of(world)
        .locator(".field-message, .dialog-problems")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog says nothing was refused: {failure}"));
}

// Sent by its first button, found by what it is rather than by its words, which are in whatever
// language the page is in, and waited on until it is answered, so that the next step reads what
// the dialog made of the answer rather than racing a server slowed by every other scenario
// running.
#[when(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is sent as it is$"
)]
async fn the_dialog_is_sent_as_it_is(world: &mut WebWorld) {
    let tournaments = Regex::new(r"^/api/(?:site|v1)/tournaments/").expect("the pattern");
    let told = next_answer(world, move |url, method| {
        ["POST", "PUT"].contains(&method) && tournaments.is_match(url.path())
    })
    .await;
    dialog_of(world)
        .locator(r#"button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be sent: {failure}"));
    answered(told).await;
}

#[given(regex = r"^the way to add a (?:player|team|test|note) is pressed$")]
#[when(regex = r"^the way to add a (?:player|team|test|note) is pressed$")]
async fn the_way_to_add_is_pressed(world: &mut WebWorld) {
    tab_panel(world)
        .locator("section > p button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to add could not be pressed: {failure}"));
}

#[given(expr = "{string} is typed into the player's name")]
#[when(expr = "{string} is typed into the player's name")]
async fn is_typed_into_the_players_name(world: &mut WebWorld, words: String) {
    dialog_of(world)
        .locator("#field-name")
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

/// That every word within `selector` but those of `names` came from a catalogue.
///
/// # Panics
///
/// Where one did not.
pub async fn all_marked(world: &WebWorld, selector: &str, names: &[&str]) {
    let stray = unmarked_within(world, selector, names).await;
    assert!(
        stray.is_empty(),
        "Words in the dialog came from elsewhere: {stray:?}"
    );
}

#[then(
    regex = r"^every word in the (?:players|player|team player|team) dialog is in the test locale$"
)]
async fn every_word_in_the_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    opened(world).await;
    all_marked(world, OPEN, &[]).await;
}

// The teams are offered by their names, which are what the manager typed, and nobody's language.
#[then("every word in the test dialog but the teams' names is in the test locale")]
async fn every_word_in_the_test_dialog_but_the_teams_names(world: &mut WebWorld) {
    opened(world).await;
    all_marked(world, OPEN, &["select option"]).await;
}

// The player's name is filled into what the dialog says, and read inside its marks with it.
#[then("every word in the player dialog but the player's name is in the test locale")]
async fn every_word_in_the_player_dialog_but_the_players_name(world: &mut WebWorld) {
    says_something(world).await;
    all_marked(world, OPEN, &[]).await;
}

// Laid out ----------------------------------------------------------------------

// Measured once it is on the page, since Playwright for Rust does not wait for it before it
// measures, as Playwright for JavaScript does.
async fn box_of(found: &Locator, what: &str) -> Option<BoundingBox> {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
}

#[then(
    regex = r"^the (?:players|player|score|competition|team player|team|test|carry forward) dialog is no wider than the window$"
)]
async fn the_dialog_is_no_wider_than_the_window(world: &mut WebWorld) {
    opened(world).await;
    let drawn = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not laid out.");
    let width = world
        .page()
        .viewport_size()
        .map_or(0.0, |viewport| f64::from(viewport.width));
    assert!(
        drawn.x >= 0.0 && drawn.x + drawn.width <= width,
        "The dialog runs from {} to {} in a window {width} wide.",
        drawn.x,
        drawn.x + drawn.width
    );
}

#[then(expr = "{string} is above {string}")]
async fn is_above(world: &mut WebWorld, one: String, other: String) {
    opened(world).await;
    // A field by its label, or otherwise a button by its words.
    let box_of_words = async |words: &str| {
        let field = dialog_of(world).get_by_label(words, true);
        let fields = field
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
        if fields > 0 {
            box_of(&field, words).await
        } else {
            box_of(
                &dialog_of(world)
                    .locator(".dialog-buttons button")
                    .locator(format!(
                        "internal:has-text={}",
                        pattern_in_selector(&format!("^{words}$"))
                    )),
                words,
            )
            .await
        }
    };
    let first = box_of_words(&one).await;
    let second = box_of_words(&other).await;
    let (Some(first), Some(second)) = (first, second) else {
        panic!("One is not laid out.");
    };
    assert!(first.y + first.height <= second.y, "{one} is not above.");
}

#[then(expr = "the name of the player {string} has the focus")]
async fn the_name_of_the_player_has_the_focus(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let focused = read(
            world
                .page()
                .evaluate::<(), String>("document.activeElement?.textContent ?? ''", None)
                .await,
            "The page could not be asked",
        )?;
        if focused.trim() == name {
            Ok(())
        } else {
            Err(format!("{:?} has the focus.", focused.trim()))
        }
    })
    .await;
}

// What was kept ------------------------------------------------------------------

async fn players_of(world: &WebWorld, tournament: &str) -> Vec<KeptPlayer> {
    kept_of(world, tournament).await.players
}

/// The player of `tournament` called `name`, as it is kept now.
///
/// # Errors
///
/// Where `tournament` has no such player.
pub async fn player_called(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptPlayer, String> {
    players_of(world, tournament)
        .await
        .into_iter()
        .find(|player| player.name == name)
        .ok_or_else(|| format!("{tournament} has no player {name}."))
}

// What is kept of a player, once it is as the scenario says: the tab settled, where there is one,
// then asked again until it is. The API's scenarios ask it too, and they have no browser.
async fn kept_as<T: PartialEq + std::fmt::Debug>(
    world: &WebWorld,
    tournament: &str,
    name: &str,
    part: impl Fn(&KeptPlayer) -> T,
    wanted: T,
) {
    if world.page.is_some() {
        settled(world).await;
    }
    retried(|| async {
        let player = player_called(world, tournament, name).await?;
        let found = part(&player);
        if found == wanted {
            Ok(())
        } else {
            Err(format!("{name} of {tournament} is kept with {found:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} has the player {string}")]
async fn has_the_player(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        player_called(world, &tournament, &name).await.map(|_| ())
    })
    .await;
}

#[then(expr = "{string} does not have the player {string}")]
async fn does_not_have_the_player(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament).await;
        if players.iter().any(|player| player.name == name) {
            Err(format!("{tournament} has {name}."))
        } else {
            Ok(())
        }
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no players")]
async fn has_no_players(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let players = players_of(world, &tournament).await;
        if players.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} players.", players.len()))
        }
    })
    .await;
}

// What is represented is read as Cucumber reads a string, with a quote escaped inside it taken for
// the quote: cucumber-rs hands the step the words as they are written, backslashes and all.
#[then(expr = "the player {string} of {string} represents {string}")]
async fn the_player_represents(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    representing: String,
) {
    let representing = representing.replace("\\\"", "\"").replace("\\'", "'");
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.representing.clone(),
        Some(representing),
    )
    .await;
}

#[then(expr = "the player {string} of {string} has the handicap {string}")]
async fn the_player_has_the_handicap(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    handicap: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.handicap.clone(),
        Some(handicap),
    )
    .await;
}

#[then(expr = "the player {string} of {string} has the world ranking name {string}")]
async fn the_player_has_the_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_name: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_name.clone(),
        Some(world_ranking_name),
    )
    .await;
}

#[then(expr = "the player {string} of {string} is tied to the world ranking player {string}")]
async fn the_player_is_tied_to(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_player: String,
) {
    let id = world_ranking_player_id(&world_ranking_player, None).await;
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        Some(id),
    )
    .await;
}

#[then(
    expr = "the player {string} of {string} is tied to the world ranking player {string} from {string}"
)]
async fn the_player_is_tied_to_from(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    world_ranking_player: String,
    country: String,
) {
    let id = world_ranking_player_id(&world_ranking_player, Some(&country)).await;
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        Some(id),
    )
    .await;
}

#[then(expr = "the player {string} of {string} is tied to no world ranking player")]
async fn the_player_is_tied_to_nobody(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_player_id.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} has no world ranking name")]
async fn the_player_has_no_world_ranking_name(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.world_ranking_name.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} represents nothing")]
async fn the_player_represents_nothing(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.representing.clone(),
        None,
    )
    .await;
}

#[then(expr = "the player {string} of {string} flies the flag {string}")]
async fn the_player_flies_the_flag(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    flag: String,
) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.flag.clone(),
        Some(flag),
    )
    .await;
}

#[then(expr = "the player {string} of {string} flies no flag")]
async fn the_player_flies_no_flag(world: &mut WebWorld, name: String, tournament: String) {
    kept_as(
        world,
        &tournament,
        &name,
        |player| player.flag.clone(),
        None,
    )
    .await;
}

// The dialog about byes ---------------------------------------------------------

// Over the player dialog, which stays open beneath it, so found by what it says rather than by
// being the dialog open.
const BYES_DIALOG: &str = "dialog[open]:has(.dialog-byes)";

fn byes_dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(BYES_DIALOG)
}

async fn byes_opened(world: &WebWorld) {
    byes_dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes is not open: {failure}"));
}

#[then("the dialog about byes is open")]
async fn the_dialog_about_byes_is_open(world: &mut WebWorld) {
    byes_opened(world).await;
}

#[then("the dialog about byes is not open")]
async fn the_dialog_about_byes_is_not_open(world: &mut WebWorld) {
    byes_dialog_of(world)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes stayed open: {failure}"));
}

#[then("the dialog about byes is announced as a modal dialog")]
async fn the_dialog_about_byes_is_announced_as_a_modal_dialog(world: &mut WebWorld) {
    byes_opened(world).await;
    assert!(
        is_modal(&byes_dialog_of(world)).await,
        "The dialog about byes is not announced as a modal dialog."
    );
}

#[then(expr = "the dialog about byes says the words for {string}")]
async fn the_dialog_about_byes_says_the_words_for(world: &mut WebWorld, key: String) {
    let words = words_for(&key);
    byes_opened(world).await;
    let said = byes_dialog_of(world)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog about byes could not be read: {failure}"));
    assert!(said.contains(words), "The dialog says {said}.");
}

#[then(expr = "the dialog about byes offers {string} alone")]
async fn the_dialog_about_byes_offers_alone(world: &mut WebWorld, name: String) {
    byes_opened(world).await;
    let buttons = trimmed(
        byes_dialog_of(world)
            .locator("button")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The dialog about byes could not be read: {failure}")),
    );
    assert_eq!(buttons, [name]);
}

#[then("every word in the dialog about byes is in the test locale")]
async fn every_word_in_the_dialog_about_byes_is_in_the_test_locale(world: &mut WebWorld) {
    byes_opened(world).await;
    all_marked(world, BYES_DIALOG, &[]).await;
}

// What a field shows after the typing as the rest of what is offered (player.feature): the lighter
// part of the field, which is nothing the field holds, so that it is read from the page and not
// from the field.
fn rest(world: &WebWorld, label: &str) -> Locator {
    dialog_of(world)
        .get_by_label(label, true)
        .locator("xpath=ancestor::label[1]")
        .locator(".field-ghost-rest")
}

#[given(expr = "{string} is completed with {string}")]
#[then(expr = "{string} is completed with {string}")]
async fn is_completed_with(world: &mut WebWorld, label: String, words: String) {
    let world = &*world;
    eventually(world, || async {
        let found = rest(world, &label);
        attached_within(&found, 500.0).await?;
        let shown = read(found.text_content().await, "The field could not be read")?;
        if shown.as_deref() == Some(words.as_str()) {
            Ok(())
        } else {
            Err(format!("{label} is completed with {shown:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is completed with nothing")]
async fn is_completed_with_nothing(world: &mut WebWorld, label: String) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rest(world, &label).count().await,
            "The field could not be read",
        )?;
        if count == 0 {
            Ok(())
        } else {
            Err(format!("{label} is completed with something."))
        }
    })
    .await;
}

#[when(expr = "the tab key is pressed in {string}")]
async fn the_tab_key_is_pressed_in(world: &mut WebWorld, label: String) {
    dialog_of(world)
        .get_by_label(&label, true)
        .press("Tab", None)
        .await
        .unwrap_or_else(|failure| panic!("Tab could not be pressed in {label}: {failure}"));
}

// The edge that matters is the top, since a dialog taller than the window scrolls within itself
// and its bottom is then the window's.
#[then(regex = r"^the (?:players|player) dialog's top is in the window$")]
async fn the_dialogs_top_is_in_the_window(world: &mut WebWorld) {
    opened(world).await;
    let top = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not drawn.")
        .y;
    assert!(top >= 0.0, "The dialog's top is {top} from the window's.");
}

// Only a little, so that the button the dialog is opened from is still in the window: pressing a
// button that is not scrolls the page back to it, and then the page is not scrolled when the
// dialog opens.
#[when(expr = "the page is scrolled down {int} pixels")]
async fn the_page_is_scrolled_down_pixels(world: &mut WebWorld, distance: u32) {
    world
        .page()
        .evaluate_expression(&format!("window.scrollTo(0, {distance})"))
        .await
        .unwrap_or_else(|failure| panic!("The page could not be scrolled: {failure}"));
}
