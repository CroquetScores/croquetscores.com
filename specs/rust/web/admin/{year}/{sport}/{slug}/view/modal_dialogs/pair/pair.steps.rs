//! The pair dialog (`pair.feature`), open over a tournament's Players tab. What opens the tab and
//! reads its list is the tab's (`players_tab.steps.rs`); these are what this dialog adds. The
//! TypeScript is `specs/web/admin/{year}/{sport}/{slug}/view/modal-dialogs/pair/pair.steps.ts`.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{FetchOptions, FulfillOptions, SelectOption};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attribute_soon, has_the_focus, read,
};
use crate::admin_year_sport_slug_view_modal_dialogs_player_player::{answered, next_answer};
use crate::support::tournament_page::{eventually, settled, tab_panel};
use crate::support::world::WebWorld;

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator("dialog[open]")
}

async fn opened(world: &WebWorld) {
    dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
}

// Whatever the button is called in the reader's language, by what it does.
fn add_pair(world: &WebWorld) -> Locator {
    tab_panel(world).locator(r#"button[data-action="addPair"]"#)
}

#[given("the way to add a pair is pressed")]
#[when("the way to add a pair is pressed")]
async fn the_way_to_add_a_pair_is_pressed(world: &mut WebWorld) {
    settled(world).await;
    add_pair(world)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to add a pair could not be pressed: {failure}"));
}

async fn ways_to_add_a_pair(world: &WebWorld) -> Result<usize, String> {
    read(add_pair(world).count().await, "The tab could not be read")
}

#[then("the way to add a pair is offered")]
async fn the_way_to_add_a_pair_is_offered(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match ways_to_add_a_pair(world).await? {
            1 => Ok(()),
            count => Err(format!("The way to add a pair is offered {count} times.")),
        }
    })
    .await;
}

#[then("the way to add a pair is not offered")]
async fn the_way_to_add_a_pair_is_not_offered(world: &mut WebWorld) {
    settled(world).await;
    let world = &*world;
    eventually(world, || async {
        match ways_to_add_a_pair(world).await? {
            0 => Ok(()),
            _ => Err("The way to add a pair is offered.".to_owned()),
        }
    })
    .await;
}

#[then("the pair dialog is open")]
async fn the_pair_dialog_is_open(world: &mut WebWorld) {
    opened(world).await;
    let first = dialog_of(world)
        .locator("#field-first")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
    assert_eq!(first, 1, "The dialog open is not the pair dialog.");
}

#[then("the pair dialog is closed")]
async fn the_pair_dialog_is_closed(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match read(dialog_of(world).count().await, "The page could not be read")? {
            0 => Ok(()),
            _ => Err("The pair dialog is open.".to_owned()),
        }
    })
    .await;
}

async fn text_of(found: &Locator, what: &str) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be read: {failure}"))
        .trim()
        .to_owned()
}

#[then(expr = "the pair dialog is titled {string}")]
async fn the_pair_dialog_is_titled(world: &mut WebWorld, title: String) {
    opened(world).await;
    assert_eq!(
        text_of(&dialog_of(world).locator(".dialog-title"), "The title").await,
        title
    );
}

#[then(expr = "the pair dialog's first button is {string}")]
async fn the_pair_dialogs_first_button_is(world: &mut WebWorld, words: String) {
    opened(world).await;
    assert_eq!(
        text_of(
            &dialog_of(world).locator(".dialog-buttons button").first(),
            "The first button"
        )
        .await,
        words
    );
}

fn trimmed(texts: Vec<String>) -> Vec<String> {
    texts
        .into_iter()
        .map(|each| each.trim().to_owned())
        .collect()
}

#[then(expr = "the pair dialog asks for {string}")]
async fn the_pair_dialog_asks_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let labels = trimmed(
        dialog_of(world)
            .locator(".field-label")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}")),
    );
    assert!(labels.contains(&label), "It asks for {labels:?}.");
}

async fn offered_in(world: &WebWorld, field: &str) -> Vec<String> {
    trimmed(
        dialog_of(world)
            .locator(format!(r#"{field} option:not([value=""])"#))
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The players offered could not be read: {failure}")),
    )
}

#[then(expr = "the pair dialog offers the player {string}")]
async fn the_pair_dialog_offers_the_player(world: &mut WebWorld, name: String) {
    opened(world).await;
    let offered = offered_in(world, "#field-first").await;
    assert!(offered.contains(&name), "It offers {offered:?}.");
}

#[then(expr = "the pair dialog does not offer the player {string}")]
async fn the_pair_dialog_does_not_offer_the_player(world: &mut WebWorld, name: String) {
    opened(world).await;
    let offered = offered_in(world, "#field-first").await;
    assert!(!offered.contains(&name), "It offers {offered:?}.");
}

#[then(expr = "the pair dialog offers {string} as the second player")]
async fn the_pair_dialog_offers_as_the_second_player(world: &mut WebWorld, name: String) {
    opened(world).await;
    let offered = offered_in(world, "#field-second").await;
    assert!(offered.contains(&name), "It offers {offered:?}.");
}

#[then(expr = "the pair dialog does not offer {string} as the second player")]
async fn the_pair_dialog_does_not_offer_as_the_second_player(world: &mut WebWorld, name: String) {
    opened(world).await;
    let offered = offered_in(world, "#field-second").await;
    assert!(!offered.contains(&name), "It offers {offered:?}.");
}

async fn none_chosen(world: &WebWorld, field: &str, place: &str) {
    eventually(world, || async {
        let chosen = read(
            dialog_of(world).locator(field).input_value(None).await,
            "The choice could not be read",
        )?;
        if chosen.is_empty() {
            Ok(())
        } else {
            Err(format!("A {place} player is chosen: {chosen}."))
        }
    })
    .await;
}

#[then("no second player is chosen")]
async fn no_second_player_is_chosen(world: &mut WebWorld) {
    none_chosen(world, "#field-second", "second").await;
}

#[given(regex = r#"^"([^"]*)" is chosen as the (first|second) player$"#)]
#[when(regex = r#"^"([^"]*)" is chosen as the (first|second) player$"#)]
async fn is_chosen_as_the_player(world: &mut WebWorld, name: String, place: String) {
    dialog_of(world)
        .locator(format!("#field-{place}"))
        .select_option(SelectOption::Label(name.clone()), None)
        .await
        .unwrap_or_else(|failure| {
            panic!("{name} could not be chosen as the {place} player: {failure}")
        });
}

#[then(expr = "{string} is still the first player")]
async fn is_still_the_first_player(world: &mut WebWorld, name: String) {
    let chosen = text_of(
        &dialog_of(world).locator("#field-first option:checked"),
        "The first player",
    )
    .await;
    assert_eq!(chosen, name);
}

// The first button, which does what the dialog is for, whatever it is called. Waited for until the
// site has answered, since the tournament is read straight after and the answer is what says the
// pair was made.
#[given("Add Pair is pressed")]
#[when("Add Pair is pressed")]
async fn add_pair_is_pressed(world: &mut WebWorld) {
    let told = next_answer(world, |url, method| {
        url.path().ends_with("/pairs") && method == "POST"
    })
    .await;
    press_first_button(world).await;
    answered(told).await;
    settled(world).await;
}

async fn press_first_button(world: &WebWorld) {
    dialog_of(world)
        .locator(".dialog-buttons button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Add Pair could not be pressed: {failure}"));
}

/// The methods of the requests for pairs made since the scenario began to listen for them.
#[derive(Default)]
struct Asked(Arc<Mutex<Vec<String>>>);

// Nothing is sent where either player is not chosen, so there is no answer to wait for, and what
// is asked is whether a request was made at all.
#[when("Add Pair is pressed with a player not chosen")]
async fn add_pair_is_pressed_with_a_player_not_chosen(world: &mut WebWorld) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    world.keep(Asked(requests.clone()));
    world
        .page()
        .on_request(move |request| {
            let requests = requests.clone();
            async move {
                if request.url().ends_with("/pairs") {
                    requests
                        .lock()
                        .expect("the requests for pairs")
                        .push(request.method());
                }
                Ok(())
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be listened to: {failure}"));
    press_first_button(world).await;
    settled(world).await;
    // A request a click makes is made before it returns, but the page's own answer to it is not,
    // so a moment is given before saying there was none.
    tokio::time::sleep(Duration::from_millis(300)).await;
}

#[then("no pair was asked for")]
async fn no_pair_was_asked_for(world: &mut WebWorld) {
    let Asked(requests) = world
        .kept::<Asked>()
        .expect("Nobody listened for requests for pairs.");
    let requests = requests.lock().expect("the requests for pairs");
    assert!(requests.is_empty(), "Pairs were asked for: {requests:?}");
}

#[when("the pair dialog is cancelled")]
async fn the_pair_dialog_is_cancelled(world: &mut WebWorld) {
    dialog_of(world)
        .locator(".dialog-buttons button")
        .last()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The pair dialog could not be cancelled: {failure}"));
    settled(world).await;
}

// By the code it carries rather than the words, which are the reader's language's to choose.
#[then(expr = "the pair dialog says above its fields that it was refused with {string}")]
async fn the_pair_dialog_says_above_its_fields_that_it_was_refused_with(
    world: &mut WebWorld,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let refused = attribute_soon(
            &dialog_of(world).locator(".dialog-problems"),
            "data-refused",
        )
        .await?
        .unwrap_or_default();
        if refused.split(' ').any(|each| each == code) {
            Ok(())
        } else {
            Err(format!(
                "It says it was refused with {}.",
                if refused.is_empty() {
                    "nothing"
                } else {
                    &refused
                }
            ))
        }
    })
    .await;
}

// What it says -----------------------------------------------------------------

fn status(world: &WebWorld) -> Locator {
    dialog_of(world).locator(r#"[role="status"]"#)
}

async fn status_says(world: &WebWorld) -> Result<String, String> {
    read(
        status(world).inner_text().await,
        "What the dialog says could not be read",
    )
}

#[then(expr = "the pair dialog says {string} was added")]
async fn the_pair_dialog_says_was_added(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let said = status_says(world).await?;
        if said.contains(&name) {
            Ok(())
        } else {
            Err(format!("The dialog says {said}."))
        }
    })
    .await;
}

#[then("the pair dialog says nobody was added")]
async fn the_pair_dialog_says_nobody_was_added(world: &mut WebWorld) {
    let world = &*world;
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

// A status is read out when what it says changes, without the reader being taken to it.
#[then("what the pair dialog says about which pair was added is announced")]
async fn what_the_pair_dialog_says_is_announced(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if status_says(world).await?.trim().is_empty() {
            Err("The dialog says nothing.".to_owned())
        } else {
            Ok(())
        }
    })
    .await;
}

#[then("no first player is chosen")]
async fn no_first_player_is_chosen(world: &mut WebWorld) {
    none_chosen(world, "#field-first", "first").await;
}

#[then("the first player has the focus")]
async fn the_first_player_has_the_focus(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if has_the_focus(&dialog_of(world).locator("#field-first")).await? {
            Ok(())
        } else {
            Err("Something other than the first player has the focus.".to_owned())
        }
    })
    .await;
}

// The pair is made, and what the site answers is emptied, as a proxy might empty it: the request
// goes through and the page is given nothing to read.
#[given("the answer to making a pair cannot be read")]
async fn the_answer_to_making_a_pair_cannot_be_read(world: &mut WebWorld) {
    world
        .page()
        .route("**/pairs", |route| async move {
            // Asked as the page asked it, which the browser says is from this site and the
            // request made here would not say.
            let mut headers = route.request().headers();
            headers.insert("sec-fetch-site".to_owned(), "same-origin".to_owned());
            let response = route
                .fetch(FetchOptions::builder().headers(headers).build())
                .await?;
            // Without the length of what was emptied, which is no longer true of it.
            let headers: HashMap<String, String> = response
                .headers()
                .iter()
                .filter(|(name, _)| !name.eq_ignore_ascii_case("content-length"))
                .cloned()
                .collect();
            route
                .fulfill(
                    FulfillOptions::builder()
                        .status(response.status())
                        .headers(headers)
                        .body_string("")
                        .build(),
                )
                .await
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}

#[then("the pair dialog says nothing was refused")]
async fn the_pair_dialog_says_nothing_was_refused(world: &mut WebWorld) {
    settled(world).await;
    let problems = dialog_of(world)
        .locator(".dialog-problems")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
    assert_eq!(problems, 0, "The pair dialog says something was refused.");
}
