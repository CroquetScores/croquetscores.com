//! The page where an administrator imports the world ranking players
//! (`import_world_ranking_players.feature`), in a real browser. A line of the log is read by what
//! it says it is, as the page marks it, rather than by its words, which are in whatever language
//! the page is in. The TypeScript is
//! `specs/web/admin/administrator/import-world-ranking-players/importWorldRankingPlayers.steps.ts`.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{FulfillOptions, WaitForOptions, WaitForState};
use url::Url;

use crate::support::marks::unmarked_within;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

/// The words exactly, rather than anything whose words hold them, written as a selector to narrow
/// a locator by, since playwright-rs's `filter` takes text and not a pattern.
fn exactly(words: &str) -> String {
    let mut escaped = String::with_capacity(words.len());
    for each in words.chars() {
        if ".*+?^${}()|[]\\".contains(each) {
            escaped.push('\\');
        }
        escaped.push(each);
    }
    format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{escaped}$"))
    )
}

/// What Playwright said went wrong, as what a check found wrong.
fn said<T>(result: playwright_rs::Result<T>) -> Result<T, String> {
    result.map_err(|failure| failure.to_string())
}

fn lines(world: &WebWorld) -> Locator {
    world.page().locator("ol.import-log > .import-log-line")
}

fn button_called(world: &WebWorld, words: &str) -> Locator {
    world
        .page()
        .locator(format!("main button >> {}", exactly(words)))
}

const PLACES: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];
const MARKS: [&str; 4] = ["kind", "sport", "players", "refused"];

/// What a line says it is, as the page marks it, for a step to compare with what the scenario
/// expects of it.
type Marked = BTreeMap<&'static str, Option<String>>;

async fn line_at(world: &WebWorld, place: &str) -> Result<Marked, String> {
    let all = lines(world);
    let count = said(all.count().await)?;
    let index = if place == "last" {
        count.checked_sub(1)
    } else {
        PLACES.iter().position(|each| *each == place)
    };
    let index = index
        .filter(|index| *index < count)
        .ok_or_else(|| format!("The log has {count} lines."))?;
    let line = all.nth(i32::try_from(index).expect("a line's place is small"));
    let mut marked = Marked::new();
    for mark in MARKS {
        marked.insert(
            mark,
            said(line.get_attribute(&format!("data-{mark}")).await)?,
        );
    }
    Ok(marked)
}

fn sport_of(name: &str) -> &'static str {
    if name == "association croquet" {
        "ac"
    } else {
        "gc"
    }
}

/// Checks again and again that the line at `place` says what `expected` says, and nothing more.
///
/// # Panics
///
/// Where it never does.
async fn expecting(world: &WebWorld, place: &str, expected: &[(&'static str, &str)]) {
    let mut wanted: Marked = MARKS.iter().map(|mark| (*mark, None)).collect();
    for (mark, value) in expected {
        wanted.insert(mark, Some((*value).to_owned()));
    }
    let wanted = &wanted;
    retried(|| async move {
        let found = line_at(world, place).await?;
        if found == *wanted {
            Ok(())
        } else {
            Err(format!(
                "The {place} line says {found:?}, and not {wanted:?}."
            ))
        }
    })
    .await;
}

// The next import asked for, answered as a failure of the site's is: a server error, and a page
// rather than a code. Every request is seen and all but the one are let through, since
// playwright-rs routes by a pattern of the whole address and as often as it is matched.
#[given("the import is answered with a server error")]
async fn the_import_is_answered_with_a_server_error(world: &mut WebWorld) {
    let answered = Arc::new(AtomicBool::new(false));
    world
        .page()
        .route("**/*", move |route| {
            let answered = answered.clone();
            async move {
                let path =
                    Url::parse(&route.request().url()).map_or_default(|url| url.path().to_owned());
                if path != "/api/site/world-ranking-players/import"
                    || answered.swap(true, Ordering::SeqCst)
                {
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
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
}

#[then(expr = "{string} is offered")]
async fn is_offered(world: &mut WebWorld, words: String) {
    let found = button_called(world, &words);
    let found = &found;
    retried(|| async move {
        let count = said(found.count().await)?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The page has {count} such buttons."))
        }
    })
    .await;
}

#[then(expr = "{string} cannot be pressed")]
async fn cannot_be_pressed(world: &mut WebWorld, words: String) {
    let found = button_called(world, &words);
    let found = &found;
    retried(|| async move {
        if said(found.is_disabled().await)? {
            Ok(())
        } else {
            Err("It can be pressed.".to_owned())
        }
    })
    .await;
}

#[then(expr = "{string} can be pressed")]
async fn can_be_pressed(world: &mut WebWorld, words: String) {
    let found = button_called(world, &words);
    let found = &found;
    retried(|| async move {
        if said(found.is_enabled().await)? {
            Ok(())
        } else {
            Err("It cannot be pressed.".to_owned())
        }
    })
    .await;
}

#[then("the import's log is empty")]
async fn the_imports_log_is_empty(world: &mut WebWorld) {
    // Attached rather than visible, since a list with nothing in it takes up no room on the page.
    world
        .page()
        .locator("ol.import-log")
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The page has no log: {failure}"));
    let count = lines(world)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The log's lines could not be counted: {failure}"));
    assert_eq!(count, 0, "The log has {count} lines.");
}

// Once Import can be pressed again with the last line saying so, which is when the import is over
// and nothing more will be said of it.
#[given("the import's log says it has finished")]
#[when("the import's log says it has finished")]
async fn the_imports_log_says_it_has_finished(world: &mut WebWorld) {
    let page = world.page();
    page.locator(r#"main [aria-busy="false"] .import-log-line:last-child"#)
        .and_(&page.locator(r#"[data-kind="finished"]"#))
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The import did not finish: {failure}"));
}

#[then(expr = "the import's log has {int} lines")]
async fn the_imports_log_has_lines(world: &mut WebWorld, count: usize) {
    let world = &*world;
    retried(|| async move {
        let found = said(lines(world).count().await)?;
        if found == count {
            Ok(())
        } else {
            Err(format!("The log has {found} lines."))
        }
    })
    .await;
}

#[then(
    regex = r"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says the (association croquet|golf croquet) list is being read$"
)]
async fn the_line_says_the_list_is_being_read(world: &mut WebWorld, place: String, sport: String) {
    expecting(
        world,
        &place,
        &[("kind", "reading"), ("sport", sport_of(&sport))],
    )
    .await;
}

// A number in the scenario, and text on the page.
#[then(
    regex = r"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says (\d+) (association croquet|golf croquet) players? (?:was|were) (read|kept)$"
)]
async fn the_line_says_players_were(
    world: &mut WebWorld,
    place: String,
    players: u64,
    sport: String,
    kind: String,
) {
    expecting(
        world,
        &place,
        &[
            ("kind", &kind),
            ("sport", sport_of(&sport)),
            ("players", &players.to_string()),
        ],
    )
    .await;
}

#[then(
    regex = r#"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says the (association croquet|golf croquet) list was refused with "([^"]*)"$"#
)]
async fn the_line_says_the_list_was_refused_with(
    world: &mut WebWorld,
    place: String,
    sport: String,
    code: String,
) {
    expecting(
        world,
        &place,
        &[
            ("kind", "refused"),
            ("sport", sport_of(&sport)),
            ("refused", &code),
        ],
    )
    .await;
}

// A list that could not be read is the line that says its players were left as they were: the
// words are the reader's language's, so it is told by what the line says it is.
#[then(
    regex = r"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says the (association croquet|golf croquet) players were left as they were$"
)]
async fn the_line_says_the_players_were_left_as_they_were(
    world: &mut WebWorld,
    place: String,
    sport: String,
) {
    let (world, place, sport) = (&*world, &place, sport_of(&sport));
    retried(|| async move {
        let found = line_at(world, place).await?;
        let kind = found.get("kind").cloned().flatten();
        let said_sport = found.get("sport").cloned().flatten();
        if kind.as_deref() == Some("refused") && said_sport.as_deref() == Some(sport) {
            Ok(())
        } else {
            Err(format!("The {place} line says {found:?}."))
        }
    })
    .await;
}

#[then(
    regex = r"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says it has finished$"
)]
async fn the_line_says_it_has_finished(world: &mut WebWorld, place: String) {
    expecting(world, &place, &[("kind", "finished")]).await;
}

#[then(
    regex = r#"^the import's log's (first|second|third|fourth|fifth|sixth|last) line says the import was refused with "([^"]*)"$"#
)]
async fn the_line_says_the_import_was_refused_with(
    world: &mut WebWorld,
    place: String,
    code: String,
) {
    expecting(world, &place, &[("kind", "failed"), ("refused", &code)]).await;
}

// By its place rather than its words, which are in whatever language the page is in.
#[given("the way to import is pressed")]
#[when("the way to import is pressed")]
async fn the_way_to_import_is_pressed(world: &mut WebWorld) {
    world
        .page()
        .locator("main h1 ~ p > button")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to import could not be pressed: {failure}"));
}

// A number is written into the words around it, which are marked as a whole, and a code is not
// shown at all, only what the reader's language says of it.
#[then("every word in the import's log but its numbers and codes is in the test locale")]
async fn every_word_in_the_imports_log_but_its_numbers_and_codes_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let stray = unmarked_within(world, "ol.import-log", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the log came from elsewhere: {stray:?}"
    );
}
