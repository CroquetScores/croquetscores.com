//! The page where an administrator reads the events kept of a tournament (`events.feature`), in a
//! real browser. The page draws once the API has answered, so every step waits for what it looks
//! at. The TypeScript is `specs/web/admin/{year}/{sport}/{slug}/events/events.steps.ts`.
use std::fmt::Display;
use std::future::Future;
use std::time::{Duration, Instant};

use cucumber::{then, when};
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use playwright_rs::{BoundingBox, Locator};
use serde::Deserialize;

use crate::support::kept::kept_of;
use crate::support::pages::wait_for_address;
use crate::support::world::WebWorld;

// Retried for three seconds, which leaves a step time to fail with what it found rather than with
// the runner's word that it took too long.
async fn eventually<F, Fut, E>(mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), E>>,
    E: Display,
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

fn events(world: &WebWorld) -> Locator {
    world.page().locator("main ul.events > li > details.event")
}

fn which(world: &WebWorld, place: &str) -> Locator {
    if place == "first" {
        events(world).first()
    } else {
        events(world).last()
    }
}

// Waited for a tenth of a second, as the TypeScript steps read with `{ timeout: 100 }`, so that
// what is not drawn yet is asked about again rather than waited out.
async fn soon(found: &Locator) -> Result<(), String> {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(100.0)
                .build(),
        )
        .await
        .map_err(|failure| format!("It is not on the page: {failure}"))
}

async fn text_soon(found: &Locator) -> Result<String, String> {
    soon(found).await?;
    found
        .inner_text()
        .await
        .map_err(|failure| format!("It could not be read: {failure}"))
}

async fn attribute_soon(found: &Locator, name: &str) -> Result<Option<String>, String> {
    soon(found).await?;
    found
        .get_attribute(name)
        .await
        .map_err(|failure| format!("It could not be read: {failure}"))
}

#[when(expr = "the events of {string} are opened")]
async fn the_events_of_are_opened(world: &mut WebWorld, name: String) {
    let tournament = kept_of(world, &name).await;
    let page = world.page();
    page.goto(
        &format!("{}/admin/{}/events", world.base_url, tournament.address),
        None,
    )
    .await
    .unwrap_or_else(|failure| panic!("The events of {name} would not open: {failure}"));
    // The heading is drawn with the events, or with what is said in their place.
    page.locator("main h1")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page drew no heading: {failure}"));
    page.locator("main ul.events, main [data-none]")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page drew no events: {failure}"));
}

#[then(expr = "the page is the events of {string}")]
async fn the_page_is_the_events_of(world: &mut WebWorld, name: String) {
    let tournament = kept_of(world, &name).await;
    let path = format!("/admin/{}/events", tournament.address);
    wait_for_address(world.page(), |url| url.path() == path).await;
    events(world)
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No event is listed: {failure}"));
}

#[then(regex = r#"^the (first|last) event says "([^"]*)"$"#)]
async fn the_event_says(world: &mut WebWorld, place: String, kind: String) {
    let world = &*world;
    eventually(|| async {
        let said = text_soon(&which(world, &place).locator(".event-kind")).await?;
        if said == kind {
            Ok(())
        } else {
            Err(format!("The {place} event says {said:?}."))
        }
    })
    .await;
}

#[then(expr = "an event says {string}")]
async fn an_event_says(world: &mut WebWorld, kind: String) {
    let world = &*world;
    eventually(|| async {
        let kinds = events(world)
            .locator(".event-kind")
            .all_inner_texts()
            .await
            .map_err(|failure| format!("The events could not be read: {failure}"))?;
        if kinds.contains(&kind) {
            Ok(())
        } else {
            Err(format!("The events say {kinds:?}."))
        }
    })
    .await;
}

// As JavaScript writes a moment, to the thousandth of a second, which is how the page says it.
fn as_written(moment: &str) -> String {
    let at: jiff::Timestamp = moment
        .parse()
        .unwrap_or_else(|failure| panic!("{moment} is not a moment: {failure}"));
    format!("{at:.3}")
}

#[then(expr = "the first event happened at {string}")]
async fn the_first_event_happened_at(world: &mut WebWorld, moment: String) {
    let world = &*world;
    let wanted = as_written(&moment);
    eventually(|| async {
        let happened = attribute_soon(
            &events(world).first().locator("time.event-happened"),
            "datetime",
        )
        .await?;
        if happened.as_deref() == Some(wanted.as_str()) {
            Ok(())
        } else {
            Err(format!("The first event happened at {happened:?}."))
        }
    })
    .await;
}

#[then(expr = "the first event was kept in the stream of the tournament {string}")]
async fn the_first_event_was_kept_in_the_stream_of(world: &mut WebWorld, name: String) {
    let tournament = kept_of(world, &name).await;
    let world = &*world;
    eventually(|| async {
        let stream = text_soon(&events(world).first().locator(".event-stream")).await?;
        if stream == tournament.id {
            Ok(())
        } else {
            Err(format!("The first event was kept in {stream:?}."))
        }
    })
    .await;
}

#[when("the first event is pressed")]
async fn the_first_event_is_pressed(world: &mut WebWorld) {
    events(world)
        .first()
        .locator("summary")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The first event could not be pressed: {failure}"));
}

// What an event carried is in the details beneath its line, which is shown only once the line has
// been pressed: a closed one is not visible.
#[then("the first event does not show what it carried")]
async fn the_first_event_does_not_show_what_it_carried(world: &mut WebWorld) {
    events(world)
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No event is listed: {failure}"));
    let world = &*world;
    eventually(|| async {
        let shown = events(world)
            .first()
            .locator(".event-carried")
            .is_visible()
            .await
            .map_err(|failure| format!("The event could not be read: {failure}"))?;
        if shown {
            Err("The first event shows what it carried.".to_owned())
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the first event shows the name {string}")]
async fn the_first_event_shows_the_name(world: &mut WebWorld, name: String) {
    #[derive(Deserialize)]
    struct Carried {
        name: Option<String>,
    }
    let world = &*world;
    eventually(|| async {
        let shown = text_soon(&events(world).first().locator(".event-carried")).await?;
        let carried: Carried = serde_json::from_str(&shown)
            .map_err(|failure| format!("What it carried is not JSON: {failure}"))?;
        if carried.name.as_deref() == Some(name.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "The first event shows the name {:?}.",
                carried.name
            ))
        }
    })
    .await;
}

#[then("the page links back to the tournaments")]
async fn the_page_links_back_to_the_tournaments(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let href = attribute_soon(&world.page().locator("main a.events-back"), "href").await?;
        if href.as_deref() == Some("/admin/") {
            Ok(())
        } else {
            Err(format!("The page links back to {href:?}."))
        }
    })
    .await;
}

/// Where the moment, the kind and the stream of the first event are drawn.
struct Drawn {
    moment: BoundingBox,
    kind: BoundingBox,
    stream: BoundingBox,
}

// Where each is drawn and not where it comes in the page's source, which is what a reader's eye
// follows only as far as the layout lets it.
async fn drawn(world: &WebWorld) -> Result<Drawn, String> {
    let row = events(world).first();
    let mut boxes = Vec::new();
    for selector in ["time.event-happened", ".event-kind", ".event-stream"] {
        let part = row.locator(selector);
        soon(&part).await?;
        boxes.push(
            part.bounding_box()
                .await
                .map_err(|failure| format!("It could not be measured: {failure}"))?
                .ok_or("Not drawn.")?,
        );
    }
    let [moment, kind, stream] = <[BoundingBox; 3]>::try_from(boxes)
        .map_err(|_| "Not every part was measured.".to_owned())?;
    Ok(Drawn {
        moment,
        kind,
        stream,
    })
}

// One claim to a step, so that a failure says which of them was wrong.
#[then("the first event's moment is before its kind")]
async fn the_first_events_moment_is_before_its_kind(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let Drawn { moment, kind, .. } = drawn(world).await?;
        if moment.x < kind.x {
            Ok(())
        } else {
            Err("The moment is not before the kind.".to_owned())
        }
    })
    .await;
}

#[then("the first event's kind is before its stream")]
async fn the_first_events_kind_is_before_its_stream(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let Drawn { kind, stream, .. } = drawn(world).await?;
        if kind.x < stream.x {
            Ok(())
        } else {
            Err("The kind is not before the stream.".to_owned())
        }
    })
    .await;
}

#[then("the first event's moment, kind and stream are on one row")]
async fn the_first_events_moment_kind_and_stream_are_on_one_row(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let Drawn {
            moment,
            kind,
            stream,
        } = drawn(world).await?;
        if (moment.y - kind.y).abs() < moment.height && (kind.y - stream.y).abs() < kind.height {
            Ok(())
        } else {
            Err("They are not on one row.".to_owned())
        }
    })
    .await;
}

#[then("the first event's moment is above its kind")]
async fn the_first_events_moment_is_above_its_kind(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let Drawn { moment, kind, .. } = drawn(world).await?;
        if moment.y < kind.y {
            Ok(())
        } else {
            Err("The moment is not above the kind.".to_owned())
        }
    })
    .await;
}

#[then("the first event's kind is above its stream")]
async fn the_first_events_kind_is_above_its_stream(world: &mut WebWorld) {
    let world = &*world;
    eventually(|| async {
        let Drawn { kind, stream, .. } = drawn(world).await?;
        if kind.y < stream.y {
            Ok(())
        } else {
            Err("The kind is not above the stream.".to_owned())
        }
    })
    .await;
}
