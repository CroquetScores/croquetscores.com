//! What the player dialogs show of the world ranking players as a name is typed (`player.feature`,
//! `team_player.feature`): the players offered beneath a field, and the mark beside the world
//! ranking name. Here rather than beside either dialog's steps, since both are held to the same
//! words. The TypeScript harness's is `specs/web/support/worldRankingPlayers.ts`.
use std::future::Future;
use std::time::{Duration, Instant};

use cucumber::{given, then};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use serde_json::json;

use super::control::{Method, call};
use super::marks::is_marked;
use super::world::WebWorld;

// Retried for three seconds, since what is offered and what is marked are asked of the site as
// the name is typed, and arrive after it. What a check found wrong is its error, so that the
// attempts before one passes are not each reported as a panic.
async fn eventually<F, Fut>(mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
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

// What a field offers is the list it names, read from the page, since the browser draws the list
// itself and nothing in it can be pressed by a script.
async fn offered_by(world: &WebWorld, label: &str) -> Result<Vec<String>, String> {
    world
        .page()
        .locator("dialog[open]")
        .get_by_label(label, true)
        .evaluate::<Vec<String>, ()>(
            "(field) => {
              const list = field.list;
              return list === null ? [] : Array.from(list.options, (o) => o.value);
            }",
            None,
        )
        .await
        .map_err(|failure| failure.to_string())
}

#[then(expr = "{string} offers {string}")]
async fn offers(world: &mut WebWorld, label: String, player: String) {
    let world = &*world;
    eventually(|| async {
        let offered = offered_by(world, &label).await?;
        if offered.contains(&player) {
            Ok(())
        } else {
            Err(format!("Offered {offered:?}."))
        }
    })
    .await;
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
    let offered = offered_by(world, &label)
        .await
        .unwrap_or_else(|failure| panic!("What {label} offers could not be read: {failure}"));
    assert!(!offered.contains(&player), "Offered {offered:?}.");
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
        // Waited for half a second at a time, as the TypeScript harness reads it, so that a mark
        // not yet drawn is asked about again rather than waited out.
        mark.wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(500.0)
                .build(),
        )
        .await
        .map_err(|failure| failure.to_string())?;
        let found = mark
            .get_attribute("data-mark")
            .await
            .map_err(|failure| failure.to_string())?;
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
