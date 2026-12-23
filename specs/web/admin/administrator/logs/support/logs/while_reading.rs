//! The steps of the page where an administrator reads the server's log, in `logs.steps.rs`: while
//! the log is being read.

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{EmulateMediaOptions, ReducedMotion};
use tokio::sync::watch;

use crate::support::browsing::evaluate_with::evaluate_with;
use crate::support::locales::marks::is_marked;
use crate::support::on_pages::tournament_page::retried;
use crate::support::world::WebWorld;

use super::requests::{answered, says_none};
use super::{box_soon, text_soon};

/// Says whether the log may be read, where a scenario has made it slow: the page's requests for it
/// wait until it says so.
pub(super) struct SlowLog(watch::Sender<bool>);

// The page's request is held in the browser, before it reaches the site, for as long as the
// scenario wants, rather than the site being made slow for a time that a busy machine could
// outlast.
#[given("the log is slow to be read")]
async fn the_log_is_slow_to_be_read(world: &mut WebWorld) {
    let (let_through, held) = watch::channel(false);
    world
        .page()
        .route("**/api/site/logs*", move |route| {
            let mut held = held.clone();
            async move {
                // A scenario that ends without letting it through has closed the page that asked.
                if held.wait_for(|through| *through).await.is_err() {
                    return Ok(());
                }
                route.fallback(None).await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The log could not be made slow: {failure}"));
    world.keep(SlowLog(let_through));
}

#[when("the log has been read")]
async fn the_log_has_been_read(world: &mut WebWorld) {
    world
        .kept::<SlowLog>()
        .expect("The log was not slow to be read.")
        .0
        .send_replace(true);
    answered(world).await;
}

#[given("a browser that asks for less motion")]
async fn a_browser_that_asks_for_less_motion(world: &mut WebWorld) {
    world
        .page()
        .emulate_media(
            EmulateMediaOptions::builder()
                .reduced_motion(ReducedMotion::Reduce)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The browser could not ask for less motion: {failure}"));
}

fn reading(world: &WebWorld) -> Locator {
    world.page().locator("main .log-reading")
}

// Waited for, which "the page says" does not do, since the admin draws the page itself after it
// has loaded.
#[then(expr = "the page says it is {string}")]
async fn the_page_says_it_is(world: &mut WebWorld, expected: String) {
    let found = reading(world);
    let (found, expected) = (&found, &expected);
    retried(|| async move {
        let read = text_soon(found).await?;
        if read.trim() == *expected {
            Ok(())
        } else {
            Err(format!("The page says it is {read:?}."))
        }
    })
    .await;
}

#[then("the words shown while the log is being read are in the test locale")]
async fn the_words_shown_while_reading_are_in_the_test_locale(world: &mut WebWorld) {
    let found = reading(world);
    let found = &found;
    retried(|| async move {
        let read = text_soon(found).await?;
        if is_marked(read.trim()) {
            Ok(())
        } else {
            Err(format!("The words are {read:?}."))
        }
    })
    .await;
}

const WHEEL: &str = "main .log-reading-wheel";

/// Checks a wheel is drawn, and that it is turning, or is not, as `turning` says. Asked of what
/// the browser is running rather than of the style, since a style can name an animation that
/// does not exist, or that is over as soon as it begins.
///
/// # Panics
///
/// Where no wheel is drawn, or it never does as `turning` says.
async fn wheel_turns(world: &WebWorld, turning: bool) {
    let wheel = world.page().locator(WHEEL);
    let wheel = &wheel;
    retried(|| async move {
        if box_soon(wheel).await?.is_none_or(|drawn| drawn.width < 1.0) {
            return Err("No wheel is drawn.".to_owned());
        }
        let turns: bool = evaluate_with(
            world.page(),
            r#"(selector) => {
              const wheel = document.querySelector(selector);
              return wheel !== null &&
                wheel.getAnimations().some((each) => each.playState === "running");
            }"#,
            &WHEEL,
        )
        .await;
        if turns == turning {
            Ok(())
        } else {
            Err(format!("Whether the wheel turns is {turns}."))
        }
    })
    .await;
}

#[then("the page shows a spinning wheel")]
async fn the_page_shows_a_spinning_wheel(world: &mut WebWorld) {
    wheel_turns(world, true).await;
}

#[then("the page shows a wheel that is still")]
async fn the_page_shows_a_wheel_that_is_still(world: &mut WebWorld) {
    wheel_turns(world, false).await;
}

// Looked for once the page has answered, which the step before it waits for.
#[then("the page shows no wheel")]
async fn the_page_shows_no_wheel(world: &mut WebWorld) {
    let count = world
        .page()
        .locator(WHEEL)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page shows a wheel.");
}

// Not waited for an answer, as the step without "yet" is, since there is none while the log is
// being read.
#[then("the page does not yet say there are no log entries")]
async fn the_page_does_not_yet_say_there_are_none(world: &mut WebWorld) {
    let count = says_none(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(count, 0, "The page says there are no log entries.");
}
