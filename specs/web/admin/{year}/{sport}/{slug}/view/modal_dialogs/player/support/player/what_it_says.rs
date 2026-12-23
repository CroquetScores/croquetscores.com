//! The steps of the features in `modal_dialogs/player/`, in their `player.steps.rs`: what it says.

use crate::support::browsing::page_reads::read;
use crate::support::locales::marks::unmarked_within;
use crate::support::on_pages::modal_dialog::{dialog_of, opened, status};
use crate::support::on_pages::tournament_page::{eventually, tab_panel};
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use regex::Regex;

use super::{OPEN, answered, next_answer};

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
