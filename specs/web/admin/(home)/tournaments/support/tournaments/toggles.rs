//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: a tournament's
//! competitions, and the world ranking toggles.

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::{attached, read};
use crate::support::running::control::{Method, call};
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::{AriaRole, BoundingBox, Locator};
use serde_json::json;
use std::collections::HashMap;

use super::{equal, eventually, settled};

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
            (),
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
            read(
                toggle_named(world, &name).count().await,
                "It could not be counted",
            )?,
            usize::from(offered == "offered"),
        )
    })
    .await;
}
