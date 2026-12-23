//! What the player dialogs show of the world ranking players as a name is typed
//! (`modal_dialogs/player/`, `team_player.feature`): the players offered beneath a field, and the
//! mark beside the world ranking name. Here rather than beside either dialog's steps, since both
//! are held to the same words.
use std::future::Future;
use std::time::Duration;

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use serde::Deserialize;
use serde_json::json;

use super::super::browsing::page_reads::said;
use super::super::locales::marks::is_marked;
use super::super::running::control::{Method, ask, call};
use super::super::world::WebWorld;
use super::tournament_page::retried_for;

// Retried for three seconds, since what is offered and what is marked are asked of the site as
// the name is typed, and arrive after it.
async fn eventually<F, Fut>(check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    retried_for(Duration::from_secs(3), check).await;
}

// What a field offers, each with the country it is offered with, where it is: the list of options
// the field controls, drawn by the page, for the world ranking players, and the list the field
// names, which the browser draws itself, for what players represent. The page's list is drawn only
// while the field has the focus, so a field without it is refused rather than read as offering
// nothing, which would let a scenario that nothing is offered pass without looking.
async fn offered_by(field: &Locator) -> Result<Vec<(String, Option<String>)>, String> {
    let offered = field
        .evaluate::<Option<Vec<(String, Option<String>)>>>(
            "(field) => {
              if (field.getAttribute('role') === 'combobox') {
                if (document.activeElement !== field) return null;
                const controlled = field.getAttribute('aria-controls');
                const list = controlled === null ? null : document.getElementById(controlled);
                return list === null ? [] : Array.from(
                  list.querySelectorAll('[role=\"option\"]'),
                  (o) => [o.dataset.name, o.dataset.country ?? null],
                );
              }
              const list = field.list;
              return list === null ? [] : Array.from(list.options, (o) => [o.value, null]);
            }",
            (),
        )
        .await;
    said(offered)?.ok_or_else(|| "The field does not have the focus, so offers nothing.".to_owned())
}

fn field_labelled(world: &WebWorld, label: &str) -> Locator {
    world
        .page()
        .locator("dialog[open]")
        .get_by_label(label, true)
}

// Asked until `offered` is among what the field offers.
async fn offers_with(field: &Locator, offered: (String, Option<String>), any_country: bool) {
    eventually(|| async {
        let found = offered_by(field).await?;
        let there = found
            .iter()
            .any(|(name, country)| *name == offered.0 && (any_country || *country == offered.1));
        if there {
            Ok(())
        } else {
            Err(format!("Offered {found:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} offers {string}")]
async fn offers(world: &mut WebWorld, label: String, player: String) {
    let field = field_labelled(world, &label);
    offers_with(&field, (player, None), true).await;
}

#[then(expr = "{string} offers {string} from {string}")]
async fn offers_from(world: &mut WebWorld, label: String, player: String, country: String) {
    let field = field_labelled(world, &label);
    offers_with(&field, (player, Some(country)), false).await;
}

#[then(expr = "{string} offers {string} with no country")]
async fn offers_with_no_country(world: &mut WebWorld, label: String, player: String) {
    let field = field_labelled(world, &label);
    offers_with(&field, (player, None), false).await;
}

// The name found by where it is rather than by its label, which is in the reader's language.
#[then(expr = "the player's name offers {string} from {string}")]
async fn the_players_name_offers_from(world: &mut WebWorld, player: String, country: String) {
    let field = world.page().locator("dialog[open] #field-name");
    offers_with(&field, (player, Some(country)), false).await;
}

// Pressed as a reader presses it, once it is offered, since it is offered only once what was typed
// has been answered.
#[given(expr = "{string} from {string} is chosen as the {string}")]
#[when(expr = "{string} from {string} is chosen as the {string}")]
async fn is_chosen_from(world: &mut WebWorld, player: String, country: String, label: String) {
    let field = field_labelled(world, &label);
    offers_with(&field, (player.clone(), Some(country.clone())), false).await;
    let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
    world
        .page()
        .locator(format!(
            r#"dialog[open] [role="listbox"] [role="option"][data-name="{}"][data-country="{}"]"#,
            quoted(&player),
            quoted(&country)
        ))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{player} from {country} could not be chosen: {failure}"));
}

// Once what was typed has been answered, which is when the world ranking name is marked, so that
// nothing offered is still on its way.
#[then(expr = "{string} does not offer {string}")]
async fn does_not_offer(world: &mut WebWorld, label: String, player: String) {
    // What is represented is marked by nothing, so there is nothing to wait for: it is given as
    // long again as the site pauses over typing before it asks, and as long as an answer takes,
    // which is more than it needs.
    if label == "Representing" {
        tokio::time::sleep(Duration::from_secs(1)).await;
    } else {
        mark(world)
            .wait_for(None)
            .await
            .unwrap_or_else(|failure| panic!("The world ranking name was never marked: {failure}"));
    }
    let offered = offered_by(&field_labelled(world, &label))
        .await
        .unwrap_or_else(|failure| panic!("What {label} offers could not be read: {failure}"));
    assert!(
        !offered.iter().any(|(name, _)| *name == player),
        "Offered {offered:?}."
    );
}

fn mark(world: &WebWorld) -> Locator {
    world.page().locator("dialog[open] .world-ranking-mark")
}

#[then("the world ranking name is not marked")]
async fn the_world_ranking_name_is_not_marked(world: &mut WebWorld) {
    world
        .page()
        .locator("dialog[open]")
        .get_by_label("World Ranking Player Name", true)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no world ranking name: {failure}"));
    assert_eq!(mark(world).count().await.expect("the marks counted"), 0);
}

/// That the world ranking name is marked `marked`, asked until it is.
async fn marked_as(world: &WebWorld, marked: &str) {
    let mark = mark(world);
    eventually(|| async {
        // Waited for half a second at a time, so that a mark not yet drawn is asked about again
        // rather than waited out.
        said(
            mark.wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(500.0)
                    .build(),
            )
            .await,
        )?;
        let found = said(mark.get_attribute("data-mark").await)?;
        if found.as_deref() == Some(marked) {
            Ok(())
        } else {
            Err(format!("The world ranking name is marked {found:?}."))
        }
    })
    .await;
}

#[given("the world ranking name is ticked")]
#[then("the world ranking name is ticked")]
async fn the_world_ranking_name_is_ticked(world: &mut WebWorld) {
    marked_as(world, "ticked").await;
}

#[given("the world ranking name is questioned")]
#[then("the world ranking name is questioned")]
async fn the_world_ranking_name_is_questioned(world: &mut WebWorld) {
    marked_as(world, "questioned").await;
}

// What hovering shows is the mark's title, which the browser draws itself; it is the same words a
// screen reader is given.
async fn why_of(world: &WebWorld) -> String {
    let questioned = world
        .page()
        .locator(r#"dialog[open] .world-ranking-mark[data-mark="questioned"]"#);
    questioned
        .hover(None)
        .await
        .unwrap_or_else(|failure| panic!("The question mark could not be hovered over: {failure}"));
    let title = questioned
        .get_attribute("title")
        .await
        .expect("the question mark's title read")
        .unwrap_or_default();
    assert_eq!(
        questioned
            .get_attribute("aria-label")
            .await
            .expect("the question mark's label read"),
        Some(title.clone())
    );
    title
}

#[then("the question mark says why on hovering over it")]
async fn the_question_mark_says_why_on_hovering_over_it(world: &mut WebWorld) {
    assert_ne!(why_of(world).await.trim(), "", "It says nothing.");
}

#[then("what the question mark says is in the test locale")]
async fn what_the_question_mark_says_is_in_the_test_locale(world: &mut WebWorld) {
    let why = why_of(world).await;
    assert!(is_marked(&why), r#"It says "{why}"."#);
}

// From the country a scenario says, as the site writes it, which is how two golf croquet players
// of one name are told apart, and what an association croquet player has once the rankings' list
// has been read since they were added.
#[given(
    regex = r#"^the (association croquet|golf croquet) players include "([^"]*)" from "([^"]*)"$"#
)]
async fn the_players_include_from(
    _world: &mut WebWorld,
    sport: String,
    name: String,
    country: String,
) {
    let answer = call(
        Method::Post,
        "/world-ranking-players",
        Some(json!({
            "sport": if sport == "golf croquet" { "gc" } else { "ac" },
            "name": name,
            "country": country,
        })),
    )
    .await;
    assert_eq!(answer.status, 201, "{}", answer.body);
}

// Given the way an import would have left them, so that what is found among them is the
// scenario's subject, not how they came to be there.
#[given(regex = r#"^the (association croquet|golf croquet) players include "([^"]*)"$"#)]
async fn the_players_include(_world: &mut WebWorld, sport: String, name: String) {
    let answer = call(
        Method::Post,
        "/world-ranking-players",
        Some(json!({
            "sport": if sport == "golf croquet" { "gc" } else { "ac" },
            "name": name,
        })),
    )
    .await;
    assert_eq!(answer.status, 201, "{}", answer.body);
}

// Tying ------------------------------------------------------------------------------------------

#[derive(Deserialize)]
struct Held {
    players: Vec<HeldPlayer>,
}

#[derive(Deserialize)]
struct HeldPlayer {
    name: String,
    id: String,
    country: Option<String>,
}

/// The site's id for the world ranking player called `name`, of either sport, and from `country`
/// where it is said, as the site writes a country: read from the site as the test control tells
/// what it holds, since the id is the site's to give.
///
/// # Panics
///
/// Where the site holds no such player, or holds two and nothing says which.
pub async fn world_ranking_player_id(name: &str, country: Option<&str>) -> String {
    let mut found = Vec::new();
    for sport in ["ac", "gc"] {
        let held: Held = ask(&format!("/world-ranking-players?sport={sport}"))
            .await
            .json();
        found.extend(held.players.into_iter().filter(|player| {
            player.name == name
                && country.is_none_or(|from| player.country.as_deref() == Some(from))
        }));
    }
    match found.as_slice() {
        [player] => player.id.clone(),
        [] => panic!("No world ranking player is called {name} from {country:?}."),
        _ => panic!("Nothing says which of the world ranking players called {name} is meant."),
    }
}

/// The world ranking player a world ranking name is to be changed alone tied to, kept beside the
/// world as what is written is, so that whichever player's name is changed sends it.
pub struct TieToSet(pub String);

#[given(expr = "the player is to be tied to the world ranking player {string}")]
async fn the_player_is_to_be_tied_to(world: &mut WebWorld, name: String) {
    let id = world_ranking_player_id(&name, None).await;
    world
        .of_the_next_player
        .insert("worldRankingPlayerId".to_owned(), json!(id));
}

#[given(expr = "the world ranking player to tie it to is {string}")]
async fn the_world_ranking_player_to_tie_it_to_is(world: &mut WebWorld, name: String) {
    let id = world_ranking_player_id(&name, None).await;
    world.keep(TieToSet(id));
}

// Pressed as a reader presses it, once it is offered, as one from a country is.
#[given(expr = "{string} with no country is chosen as the {string}")]
#[when(expr = "{string} with no country is chosen as the {string}")]
async fn is_chosen_with_no_country(world: &mut WebWorld, player: String, label: String) {
    let field = field_labelled(world, &label);
    offers_with(&field, (player.clone(), None), false).await;
    let quoted = player.replace('\\', "\\\\").replace('"', "\\\"");
    world
        .page()
        .locator(format!(
            r#"dialog[open] [role="listbox"] [role="option"][data-name="{quoted}"]:not([data-country])"#
        ))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{player} with no country could not be chosen: {failure}"));
}
