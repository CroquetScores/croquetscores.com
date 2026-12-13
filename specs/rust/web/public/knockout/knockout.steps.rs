//! A knockout's grid and its summary, in a real browser. The TypeScript steps are
//! `specs/web/public/knockout/knockout.steps.ts`.
//!
//! The page is drawn by the server, with no scripting, so what is read is there once the page has
//! loaded: nothing here waits for it to be drawn again, except where the browser scrolls.
//!
//! Said here for a knockout's grid and its summary alike, which draw a round and a match the same
//! way, the one side by side and the other one beneath another. Pressing a name and scrolling
//! across are said with a block's (`block.steps.rs`, `block_summary.steps.rs`), as are the views
//! offered.
//!
//! A side is named the same way in every step that names one: "the (first|second) side of the
//! (first|second) match of the (first|second|third|fourth) round in the (grid|summary)", written
//! out in each pattern, since a pattern is a literal here and cannot be put together from parts.
use std::future::Future;
use std::time::{Duration, Instant};

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::BoundingBox;
use regex::Regex;
use serde_json::Value;

use crate::support::placed::{assert_above, assert_below, assert_beside, assert_on_one_line};
use crate::support::struck_through::{is_meta_data_struck_through, is_struck_through};
use crate::support::world::WebWorld;

const PLACES: [&str; 4] = ["first", "second", "third", "fourth"];

fn place_of(which: &str) -> i32 {
    let at = PLACES
        .iter()
        .position(|&each| each == which)
        .unwrap_or_else(|| panic!("There is no {which} place."));
    i32::try_from(at).expect("a small place")
}

// The grid's rounds or the summary's, whichever `view` names.
fn rounds_in(world: &WebWorld, view: &str) -> Locator {
    world.page().locator(if view == "grid" {
        "main .knockout .knockout-round"
    } else {
        "main .knockout-summary .knockout-summary-round"
    })
}

fn round_at(world: &WebWorld, round: &str, view: &str) -> Locator {
    rounds_in(world, view).nth(place_of(round))
}

fn match_at(world: &WebWorld, game: &str, round: &str, view: &str) -> Locator {
    round_at(world, round, view)
        .locator(".knockout-match")
        .nth(place_of(game))
}

fn side_at(world: &WebWorld, side: &str, game: &str, round: &str, view: &str) -> Locator {
    match_at(world, game, round, view)
        .locator("tr.knockout-side")
        .nth(place_of(side))
}

fn score_at(
    world: &WebWorld,
    score: &str,
    side: &str,
    game: &str,
    round: &str,
    view: &str,
) -> Locator {
    side_at(world, side, game, round, view)
        .locator("td.knockout-score")
        .nth(place_of(score))
}

// What is said, as a reader reads it, one space between each word.
async fn said(found: &Locator) -> String {
    found
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn box_of(found: &Locator) -> BoundingBox {
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
        .expect("It is not shown.")
}

async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("It could not be counted: {failure}"))
}

// Its rounds ---------------------------------------------------------------------------------

#[then(regex = r#"^the (first|second|third|fourth) round in the (grid|summary) is headed "(.*)"$"#)]
async fn the_round_is_headed(world: &mut WebWorld, round: String, view: String, name: String) {
    assert_eq!(
        said(&round_at(world, &round, &view).locator(".knockout-round-name")).await,
        name
    );
}

#[then(regex = r"^(\d+) rounds? (?:is|are) listed in the summary$")]
async fn rounds_are_listed_in_the_summary(world: &mut WebWorld, count: usize) {
    assert_eq!(count_of(&rounds_in(world, "summary")).await, count);
}

#[then("the second round in the summary is beneath the first")]
async fn the_second_round_in_the_summary_is_beneath_the_first(world: &mut WebWorld) {
    let first = box_of(&round_at(world, "first", "summary")).await;
    let second = box_of(&round_at(world, "second", "summary")).await;
    assert!(
        second.y >= first.y + first.height,
        "It starts {} pixels down.",
        second.y
    );
}

// What each round's matches are the best of --------------------------------------------------

fn best_of_at(world: &WebWorld, round: &str, view: &str) -> Locator {
    round_at(world, round, view).locator(".knockout-best-of")
}

// Where a cell's words begin, which is its edge less nothing for the padding before them, so that
// two are compared by what a reader sees begin together rather than by the boxes they happen to be
// drawn in.
async fn words_begin_at(found: &Locator) -> f64 {
    found
        .evaluate(
            r#"(element) => {
              const style = getComputedStyle(element);
              const { left, right } = element.getBoundingClientRect();
              // Where words begin is the right edge in a language written right to left.
              return style.direction === "rtl"
                ? right - parseFloat(style.paddingRight) - parseFloat(style.borderRightWidth)
                : left + parseFloat(style.paddingLeft) + parseFloat(style.borderLeftWidth);
            }"#,
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("Where its words begin could not be read: {failure}"))
}

#[then(
    regex = r#"^the best of (?:above|in) the (first|second|third|fourth) round in the (grid|summary) is "(.*)"$"#
)]
async fn the_best_of_the_round_is(
    world: &mut WebWorld,
    round: String,
    view: String,
    words: String,
) {
    assert_eq!(said(&best_of_at(world, &round, &view)).await, words);
}

#[then(
    regex = r"^the best of (?:above|in) the (first|second|third|fourth) round in the (grid|summary) is above its first match$"
)]
async fn the_best_of_the_round_is_above_its_first_match(
    world: &mut WebWorld,
    round: String,
    view: String,
) {
    let label = box_of(&best_of_at(world, &round, &view)).await;
    let first = box_of(&match_at(world, "first", &round, &view)).await;
    assert!(
        label.y + label.height <= first.y + 1.0,
        "It ends {} pixels down and the match starts {}.",
        label.y + label.height,
        first.y
    );
}

// Within a pixel, since a collapsed table's border is shared between its cells and a half pixel of
// it falls to either side.
#[then(
    regex = r"^the best of (?:above|in) the (first|second|third|fourth) round in the (grid|summary) is aligned with the names beneath it$"
)]
async fn the_best_of_the_round_is_aligned_with_the_names_beneath_it(
    world: &mut WebWorld,
    round: String,
    view: String,
) {
    let label = words_begin_at(&best_of_at(world, &round, &view)).await;
    let name =
        words_begin_at(&side_at(world, "first", "first", &round, &view).locator(".knockout-name"))
            .await;
    assert!(
        (label - name).abs() <= 1.0,
        "Its words begin {label} pixels across and the names {name}."
    );
}

#[then(
    regex = r"^the best of in the (first|second|third|fourth) round in the summary is beneath the round's name$"
)]
async fn the_best_of_in_the_round_is_beneath_the_rounds_name(world: &mut WebWorld, round: String) {
    let heading = box_of(&round_at(world, &round, "summary").locator(".knockout-round-name")).await;
    let label = box_of(&best_of_at(world, &round, "summary")).await;
    assert!(
        label.y >= heading.y + heading.height - 1.0,
        "It starts {} pixels down and the name ends {}.",
        label.y,
        heading.y + heading.height
    );
}

#[then(
    regex = r"^the best of above the (first|second|third|fourth) round in the grid is level with the best of above the first round$"
)]
async fn the_best_of_above_the_round_is_level_with_the_first(world: &mut WebWorld, round: String) {
    let first = box_of(&best_of_at(world, "first", "grid")).await;
    let found = box_of(&best_of_at(world, &round, "grid")).await;
    assert!(
        (found.y - first.y).abs() < f64::EPSILON,
        "It is {} pixels down and the first {}.",
        found.y,
        first.y
    );
}

// Its sides ----------------------------------------------------------------------------------

#[then(
    regex = r#"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is "(.*)"$"#
)]
async fn the_side_is(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
    name: String,
) {
    assert_eq!(
        said(&side_at(world, &side, &game, &round, &view).locator(".player-name")).await,
        name
    );
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is a bye$"
)]
async fn the_side_is_a_bye(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view).locator(".knockout-bye");
    assert_eq!(count_of(&found).await, 1);
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is not yet known$"
)]
async fn the_side_is_not_yet_known(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view);
    let class = found
        .get_attribute("class")
        .await
        .unwrap_or_else(|failure| panic!("The side could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        Regex::new(r"\bknockout-side-unknown\b")
            .expect("the pattern")
            .is_match(&class),
        "The side is {class}."
    );
    assert_eq!(said(&found.locator(".knockout-name")).await, "");
}

#[then(
    regex = r#"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) says they represent "(.*)"$"#
)]
async fn the_side_says_they_represent(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
    representing: String,
) {
    assert_eq!(
        said(&side_at(world, &side, &game, &round, &view).locator(".player-representing")).await,
        format!("({representing})")
    );
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) says they have withdrawn$"
)]
async fn the_side_says_they_have_withdrawn(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view).locator(".knockout-withdrawn");
    assert_eq!(count_of(&found).await, 1);
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) (does not have|has) its name struck through$"
)]
async fn the_side_has_its_name_struck_through(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
    has: String,
) {
    let found = side_at(world, &side, &game, &round, &view).locator(".player-name");
    assert_eq!(is_struck_through(&found).await, has == "has");
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is beneath its first$"
)]
async fn the_side_is_beneath_its_first(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let first = box_of(&side_at(world, "first", &game, &round, &view)).await;
    let found = box_of(&side_at(world, &side, &game, &round, &view)).await;
    assert!(
        found.y >= first.y + first.height - 1.0,
        "It starts {} pixels down.",
        found.y
    );
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has room for (\d+) scores?$"
)]
async fn the_side_has_room_for_scores(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
    count: usize,
) {
    let found = side_at(world, &side, &game, &round, &view).locator("td.knockout-score");
    assert_eq!(count_of(&found).await, count);
}

// Its scores ---------------------------------------------------------------------------------

#[then(
    regex = r#"^the (first|second|third) score of the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is "(.*)"$"#
)]
async fn the_score_is(
    world: &mut WebWorld,
    score: String,
    side: String,
    game: String,
    round: String,
    view: String,
    points: String,
) {
    let found = score_at(world, &score, &side, &game, &round, &view).locator(".knockout-points");
    assert_eq!(said(&found).await, points);
}

#[then(
    regex = r"^the (first|second|third) score of the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is (not )?struck through$"
)]
async fn the_score_is_struck_through(
    world: &mut WebWorld,
    score: String,
    side: String,
    game: String,
    round: String,
    view: String,
    not: String,
) {
    let found = score_at(world, &score, &side, &game, &round, &view);
    assert_eq!(is_struck_through(&found).await, not.is_empty());
}

#[then(
    regex = r"^the (first|second|third) score of the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is (not )?said to be withdrawn$"
)]
async fn the_score_is_said_to_be_withdrawn(
    world: &mut WebWorld,
    score: String,
    side: String,
    game: String,
    round: String,
    view: String,
    not: String,
) {
    let aloud =
        said(&score_at(world, &score, &side, &game, &round, &view).locator(".visually-hidden"))
            .await;
    let withdrawn = Regex::new(r"\bwithdrawn\b")
        .expect("the pattern")
        .is_match(&aloud);
    assert_eq!(withdrawn, not.is_empty(), "{aloud}");
}

#[then(
    regex = r"^the (first|second|third) score of the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is empty$"
)]
async fn the_score_is_empty(
    world: &mut WebWorld,
    score: String,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    assert_eq!(
        said(&score_at(world, &score, &side, &game, &round, &view)).await,
        ""
    );
}

// Marked by more than colour: by a word said aloud, which is the result's, and by a weight, which
// the other result has not.
#[then(
    regex = r"^the (first|second|third) score of the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) is marked as (won|lost)$"
)]
async fn the_score_is_marked_as(
    world: &mut WebWorld,
    score: String,
    side: String,
    game: String,
    round: String,
    view: String,
    result: String,
) {
    let found = score_at(world, &score, &side, &game, &round, &view);
    assert_eq!(
        count_of(&found.locator(format!(".knockout-{result}"))).await,
        1
    );
    assert_ne!(
        said(&found.locator(".visually-hidden")).await,
        "",
        "Nothing is said aloud of the result."
    );
}

// Where the matches stand --------------------------------------------------------------------

#[then(
    "the first match of the second round in the grid is to the right of the first match of the first round"
)]
async fn the_first_match_of_the_second_round_is_to_the_right(world: &mut WebWorld) {
    let before = box_of(&match_at(world, "first", "first", "grid")).await;
    let after = box_of(&match_at(world, "first", "second", "grid")).await;
    assert!(
        after.x >= before.x + before.width,
        "It starts {} pixels across.",
        after.x
    );
}

#[then(
    "the first match of the second round in the grid is between the first and second matches of the first round"
)]
async fn the_first_match_of_the_second_round_is_between(world: &mut WebWorld) {
    let above = box_of(&match_at(world, "first", "first", "grid")).await;
    let below = box_of(&match_at(world, "second", "first", "grid")).await;
    let between = box_of(&match_at(world, "first", "second", "grid")).await;
    let middle = between.y + between.height / 2.0;
    assert!(
        middle > above.y + above.height / 2.0 && middle < below.y + below.height / 2.0,
        "Its middle is {middle} pixels down."
    );
}

// The arrow across the grid ------------------------------------------------------------------

// The arrow on to the right, or the one back to the left, halfway down the grid ("across"), or
// above it or below it. `back` is empty for the arrow on.
fn arrow(world: &WebWorld, back: &str, place: &str) -> Locator {
    let way = if back.is_empty() { "onward" } else { "back" };
    world.page().locator(if place == "across" {
        format!("main .knockout-frame > .knockout-{way}")
    } else {
        format!("main .knockout-{place} .knockout-edge-{way}")
    })
}

// Asked again until it holds or a second has gone, since the browser scrolls and redraws in its
// own time after a press, and whether the arrow shows follows how far the grid is scrolled.
async fn eventually<F, Fut>(mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let until = Instant::now() + Duration::from_secs(1);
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

async fn is_visible(found: &Locator) -> bool {
    found
        .is_visible()
        .await
        .unwrap_or_else(|failure| panic!("It could not be looked for: {failure}"))
}

async fn arrow_shown(world: &WebWorld, back: &str, place: &str, shown: bool, failure: &str) {
    eventually(|| async {
        if is_visible(&arrow(world, back, place)).await == shown {
            Ok(())
        } else {
            Err(failure.to_owned())
        }
    })
    .await;
}

#[then(regex = r"^an arrow (back )?(across|above|below) the grid is shown$")]
async fn an_arrow_is_shown(world: &mut WebWorld, back: String, place: String) {
    arrow_shown(world, &back, &place, true, "No arrow is shown.").await;
}

#[then(regex = r"^no arrow (back )?(across|above|below) the grid is shown$")]
async fn no_arrow_is_shown(world: &mut WebWorld, back: String, place: String) {
    arrow_shown(world, &back, &place, false, "An arrow is shown.").await;
}

#[given(regex = r"^the arrow (back )?(across|above|below) the grid is pressed$")]
#[when(regex = r"^the arrow (back )?(across|above|below) the grid is pressed$")]
async fn the_arrow_is_pressed(world: &mut WebWorld, back: String, place: String) {
    // Once it shows, since the arrow back shows only once the grid has scrolled from its start,
    // which the press before it begins.
    arrow_shown(world, &back, &place, true, "The arrow is not shown.").await;
    arrow(world, &back, &place)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The arrow could not be pressed: {failure}"));
}

// Wholly within the grid's scrolled view, give or take a pixel.
async fn in_view(world: &WebWorld, selector: &str) {
    eventually(|| async {
        let grid = box_of(&world.page().locator("main .knockout-scroll")).await;
        let round = box_of(&world.page().locator(selector)).await;
        if round.x >= grid.x - 1.0 && round.x + round.width <= grid.x + grid.width + 1.0 {
            Ok(())
        } else {
            Err(format!(
                "The round runs from {} to {} pixels across.",
                round.x,
                round.x + round.width
            ))
        }
    })
    .await;
}

#[then("the final is in view within the grid")]
async fn the_final_is_in_view_within_the_grid(world: &mut WebWorld) {
    in_view(world, "main #knockout-final").await;
}

#[then("the first round is in view within the grid")]
async fn the_first_round_is_in_view_within_the_grid(world: &mut WebWorld) {
    in_view(world, "main #knockout-first").await;
}

#[then("the arrow above the grid is above the first round")]
async fn the_arrow_above_the_grid_is_above_the_first_round(world: &mut WebWorld) {
    let above = box_of(&arrow(world, "", "above")).await;
    let round = box_of(&world.page().locator("main #knockout-first")).await;
    assert!(
        above.y + above.height <= round.y + 1.0,
        "It ends {} pixels down.",
        above.y + above.height
    );
}

#[then(regex = r"^no room is kept (above|below) the grid$")]
async fn no_room_is_kept_the_grid(world: &mut WebWorld, edge: String) {
    let found = world.page().locator(format!("main .knockout-{edge}"));
    assert!(!is_visible(&found).await, "Room is kept {edge} the grid.");
}

#[then("the arrow below the grid is below the first round")]
async fn the_arrow_below_the_grid_is_below_the_first_round(world: &mut WebWorld) {
    let below = box_of(&arrow(world, "", "below")).await;
    let round = box_of(&world.page().locator("main #knockout-first")).await;
    assert!(
        below.y >= round.y + round.height - 1.0,
        "It starts {} pixels down.",
        below.y
    );
}

// Where an arrow's link leads: the round it names, or something within it, since following a link
// to part of the page brings that part into view.
#[then(
    regex = r"^the arrow (back )?(across|above|below) the grid leads to the (first round|final)$"
)]
async fn the_arrow_leads_to(world: &mut WebWorld, back: String, place: String, round: String) {
    let href = arrow(world, &back, &place)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The arrow could not be read: {failure}"));
    let href = match href {
        Some(href) if href.starts_with('#') => href,
        other => panic!("It leads to {other:?}."),
    };
    let rounds = world.page().locator("main .knockout .knockout-round");
    let named = if round == "final" {
        rounds.last()
    } else {
        rounds.first()
    };
    let target = world.page().locator(&href);
    assert_eq!(count_of(&target).await, 1, "Nothing is {href}.");
    assert_eq!(
        count_of(&named.and_(&target)).await + count_of(&named.locator(&href)).await,
        1,
        "{href} is not the {round}."
    );
}

// A word is broken where a line wraps within it, which a range over the word then has two tops for
// where an unbroken one has one (`block_summary.steps.rs` does the same for a block's). The page is
// asked as a whole expression, since a function given as text is not called.
#[then("no word of any name in the knockout summary is broken")]
async fn no_word_of_any_name_in_the_knockout_summary_is_broken(world: &mut WebWorld) {
    let broken: Vec<String> = world
        .page()
        .evaluate::<(), Vec<String>>(
            r#"(() => {
      const split = [];
      for (const name of document.querySelectorAll("main .knockout-summary .player-name")) {
        const texts = document.createTreeWalker(name, NodeFilter.SHOW_TEXT);
        for (let at = texts.nextNode(); at !== null; at = texts.nextNode()) {
          for (const word of (at.textContent ?? "").matchAll(/\S+/gu)) {
            const range = document.createRange();
            range.setStart(at, word.index);
            range.setEnd(at, word.index + word[0].length);
            const tops = new Set(
              [...range.getClientRects()].map((box) => Math.round(box.top)),
            );
            if (tops.size > 1) split.push(word[0]);
          }
        }
      }
      return split;
    })()"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    assert!(broken.is_empty(), "{broken:?} are broken.");
}

#[then(regex = r"^the knockout summary (scrolls|does not scroll) sideways$")]
async fn the_knockout_summary_scrolls_sideways(world: &mut WebWorld, said: String) {
    // Whether it scrolls, or nothing where there is no region to scroll, so that a summary that has
    // lost it is not taken for one that fits.
    let found: Value = world
        .page()
        .evaluate::<(), Value>(
            r#"(() => {
          const found = document.querySelector("main .knockout-summary-scroll");
          return found === null ? null : found.scrollWidth > found.clientWidth;
        })()"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    let scrolls = found
        .as_bool()
        .expect("The summary has no region to scroll.");
    assert_eq!(scrolls, said == "scrolls");
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has its name on one line$"
)]
async fn the_side_has_its_name_on_one_line(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    assert_on_one_line(
        &side_at(world, &side, &game, &round, &view).locator(".player-name"),
        "The name",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has its meta-data on one line$"
)]
async fn the_side_has_its_meta_data_on_one_line(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view);
    assert_on_one_line(
        &found.locator(".player-representing"),
        "What they represent",
    )
    .await;
    assert_beside(
        &found.locator(".player-flag"),
        &found.locator(".player-representing"),
        "Their flag",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has its meta-data below its name$"
)]
async fn the_side_has_its_meta_data_below_its_name(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view);
    assert_below(
        &found.locator(".player-meta-data"),
        &found.locator(".player-name"),
        "The meta-data",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has its meta-data beside its name$"
)]
async fn the_side_has_its_meta_data_beside_its_name(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view);
    assert_beside(
        &found.locator(".player-meta-data"),
        &found.locator(".player-name"),
        "The meta-data",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) has the mark that they have withdrawn above its meta-data$"
)]
async fn the_side_has_the_withdrawn_mark_above_its_meta_data(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
) {
    let found = side_at(world, &side, &game, &round, &view);
    assert_above(
        &found.locator(".knockout-withdrawn"),
        &found.locator(".player-meta-data"),
        "The mark",
    )
    .await;
}

#[then(
    regex = r"^the (first|second) side of the (first|second) match of the (first|second|third|fourth) round in the (grid|summary) (has|does not have) its meta-data struck through$"
)]
async fn the_side_has_its_meta_data_struck_through(
    world: &mut WebWorld,
    side: String,
    game: String,
    round: String,
    view: String,
    has: String,
) {
    let found = side_at(world, &side, &game, &round, &view).locator(".player-meta-data");
    assert_eq!(is_meta_data_struck_through(&found).await, has == "has");
}
