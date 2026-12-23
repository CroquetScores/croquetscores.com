//! The site's search and the page of its results, drawn by the server with no scripting
//! (`search.feature`).
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;
use url::Url;

use crate::common_layout_layout::out_of_sight;
use crate::support::browsing::drawn_lines::lines_drawn;
use crate::support::browsing::matching::exactly;
use crate::support::browsing::page_reads::{attribute_of, count_of};
use crate::support::locales::marks::{is_marked, unmarked_within};
use crate::support::on_pages::menu_link::menu_link;
use crate::support::on_pages::pages::loaded;
use crate::support::world::WebWorld;

fn search_box(world: &WebWorld) -> Locator {
    world
        .page()
        .locator("header.site-bar .site-search input[name='q']")
}

fn button(world: &WebWorld) -> Locator {
    world.page().locator("header.site-bar .site-search button")
}

fn results(world: &WebWorld, kind: &str) -> Locator {
    world.page().locator(format!("main .search-{kind}"))
}

/// Does what `act` does, and returns once the page has gone to another address because of it and
/// that page has loaded: what Playwright's `waitForNavigation` waits for, which playwright-rs has
/// no word for. The navigation is waited for from before `act` starts, so that one quick enough to
/// finish before it returns is not missed.
///
/// # Panics
///
/// Where the page goes nowhere within thirty seconds, or does not load.
pub async fn navigated_by<F, Fut>(world: &WebWorld, act: F)
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = ()>,
{
    let navigated = world
        .page()
        .expect_event("framenavigated", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be watched: {failure}"));
    act().await;
    navigated
        .wait()
        .await
        .unwrap_or_else(|failure| panic!("The page went nowhere: {failure}"));
    loaded(world).await;
}

// A name is what a manager typed, so any character in it that a pattern would read as more than
// itself is escaped (`exactly`).
fn named(world: &WebWorld, kind: &str, name: &str) -> Locator {
    results(world, kind).locator(format!("a.search-name >> {}", exactly(name)))
}

async fn is_visible(found: &Locator) -> bool {
    found
        .is_visible()
        .await
        .unwrap_or_else(|failure| panic!("Whether it is shown could not be read: {failure}"))
}

async fn value_of(found: &Locator) -> String {
    found
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The search box could not be read: {failure}"))
}

async fn inner_text_of(found: &Locator) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
}

// The header's box ---------------------------------------------------------------------------

#[then("the header has a search box")]
async fn the_header_has_a_search_box(world: &mut WebWorld) {
    assert_eq!(
        count_of(&search_box(world), "The page could not be read").await,
        1
    );
    assert_eq!(
        count_of(&button(world), "The page could not be read").await,
        1
    );
}

// On the strip beneath the pinned bar rather than in it, so that it scrolls away with the page.
fn page_named_in_header(world: &WebWorld) -> Locator {
    world.page().locator(".site-names-bar .site-page")
}

#[then(expr = "the header names the page {string}")]
async fn the_header_names_the_page(world: &mut WebWorld, name: String) {
    assert_eq!(
        inner_text_of(&page_named_in_header(world)).await.trim(),
        name
    );
}

#[then("the page named in the header is out of sight")]
async fn the_page_named_in_the_header_is_out_of_sight(world: &mut WebWorld) {
    out_of_sight(&page_named_in_header(world)).await;
}

#[then(expr = "the header's search box is called {string}")]
async fn the_headers_search_box_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(
        attribute_of(&search_box(world), "aria-label").await,
        Some(name)
    );
}

#[then(expr = "the header's magnifying glass is called {string}")]
async fn the_headers_magnifying_glass_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(attribute_of(&button(world), "aria-label").await, Some(name));
}

// A picture and no words, so what makes it a magnifying glass is a drawing inside the button.
#[then("the header shows a magnifying glass")]
async fn the_header_shows_a_magnifying_glass(world: &mut WebWorld) {
    assert_eq!(
        count_of(&button(world).locator("svg"), "The page could not be read").await,
        1
    );
    assert!(is_visible(&button(world)).await, "The glass is not shown.");
}

#[then("the header shows no magnifying glass")]
async fn the_header_shows_no_magnifying_glass(world: &mut WebWorld) {
    assert!(!is_visible(&button(world)).await, "The glass is shown.");
}

#[then(expr = "the header's magnifying glass is before the link {string} on the same line")]
async fn the_headers_magnifying_glass_is_before_the_link_on_the_same_line(
    world: &mut WebWorld,
    label: String,
) {
    let glass = button(world)
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The glass could not be measured: {failure}"));
    let link = world
        .page()
        .locator(menu_link(&label))
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The link could not be measured: {failure}"));
    let (Some(glass), Some(link)) = (glass, link) else {
        panic!("Nothing to measure.");
    };
    assert!(
        glass.x + glass.width <= link.x + 0.5,
        "The glass is not before."
    );
    assert!(
        glass.y < link.y + link.height && link.y < glass.y + glass.height,
        "The glass and the link are not on one line."
    );
}

#[then("the header's search box is shown")]
async fn the_headers_search_box_is_shown(world: &mut WebWorld) {
    assert!(
        is_visible(&search_box(world)).await,
        "The search box is not shown."
    );
}

#[then("the header's search box is not shown")]
async fn the_headers_search_box_is_not_shown(world: &mut WebWorld) {
    assert!(
        !is_visible(&search_box(world)).await,
        "The search box is shown."
    );
}

#[then("the cursor is in the header's search box")]
async fn the_cursor_is_in_the_headers_search_box(world: &mut WebWorld) {
    let inside = world
        .page()
        .evaluate::<bool>(
            r#"document.activeElement?.getAttribute("name") === "q""#,
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("Where the cursor is could not be read: {failure}"));
    assert!(inside, "The cursor is not in the search box.");
}

#[then(expr = "the header's search box says {string}")]
async fn the_headers_search_box_says(world: &mut WebWorld, text: String) {
    assert_eq!(value_of(&search_box(world)).await, text);
}

#[then("the header's search box is empty")]
async fn the_headers_search_box_is_empty(world: &mut WebWorld) {
    assert_eq!(value_of(&search_box(world)).await, "");
}

#[given(expr = "{string} is typed as the header's search box")]
#[when(expr = "{string} is typed as the header's search box")]
async fn is_typed_as_the_headers_search_box(world: &mut WebWorld, text: String) {
    // A reader opens the box before typing in it, where it is closed.
    if !is_visible(&search_box(world)).await {
        button(world)
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The glass could not be pressed: {failure}"));
    }
    search_box(world)
        .fill(&text, None)
        .await
        .unwrap_or_else(|failure| panic!("{text} could not be typed: {failure}"));
}

// Pressed with something typed, the glass asks for a search and the page changes; pressed with
// nothing, it only opens or closes the box.
async fn pressed(world: &WebWorld) {
    let searching = !value_of(&search_box(world)).await.trim().is_empty();
    let press = || async {
        button(world)
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The glass could not be pressed: {failure}"));
    };
    if searching {
        navigated_by(world, press).await;
    } else {
        press().await;
    }
}

#[given("the header's magnifying glass is pressed")]
#[when("the header's magnifying glass is pressed")]
async fn the_headers_magnifying_glass_is_pressed(world: &mut WebWorld) {
    pressed(world).await;
}

// Like the glass, it searches only with something typed; with nothing it does nothing, and there
// is no page to wait for.
#[given("Enter is pressed in the header's search box")]
#[when("Enter is pressed in the header's search box")]
async fn enter_is_pressed_in_the_headers_search_box(world: &mut WebWorld) {
    let searching = !value_of(&search_box(world)).await.trim().is_empty();
    let press = || async {
        search_box(world)
            .press("Enter", None)
            .await
            .unwrap_or_else(|failure| panic!("Enter could not be pressed: {failure}"));
    };
    if searching {
        navigated_by(world, press).await;
    } else {
        press().await;
    }
}

#[then(expr = "the address asks for {string}")]
async fn the_address_asks_for(world: &mut WebWorld, text: String) {
    let url = Url::parse(&world.page().url()).expect("the page's address");
    let asked = url
        .query_pairs()
        .find(|(name, _)| name == "q")
        .map(|(_, value)| value.into_owned());
    assert_eq!(asked, Some(text));
}

// What was found -----------------------------------------------------------------------------

fn kind_of(kinds: &str) -> &'static str {
    match kinds {
        "tournaments" => "tournament",
        "players" => "player",
        "competitions" => "competition",
        _ => panic!("Nothing is found as {kinds}."),
    }
}

#[then(regex = r#"^"(.*)" is (not )?among the (tournaments|players|competitions) in the results$"#)]
async fn is_among_the_results(world: &mut WebWorld, name: String, not: String, kind: String) {
    assert_eq!(
        count_of(
            &named(world, kind_of(&kind), &name),
            "The page could not be read"
        )
        .await,
        usize::from(not.is_empty())
    );
}

#[then(expr = "the competition {string} is shown with the tournament {string}")]
async fn the_competition_is_shown_with_the_tournament(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let row = results(world, "competition").filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!("a >> {}", exactly(&competition))),
        ),
    );
    assert_eq!(
        inner_text_of(&row.locator(".search-of")).await.trim(),
        tournament
    );
}

// The picture names its country by its alt, as a flag on the lists of tournaments names it by the
// link around it, which a search does not have.
#[then(regex = r#"^the flag of "(.*)" in the (found tournaments|found competitions) says "(.*)"$"#)]
async fn the_flag_of_in_the_found_says(
    world: &mut WebWorld,
    name: String,
    which: String,
    country: String,
) {
    let kind = if which == "found tournaments" {
        "tournament"
    } else {
        "competition"
    };
    let flag = named(world, kind, &name)
        .locator("xpath=ancestor::tr")
        .locator(".tournament-flag img");
    assert_eq!(attribute_of(&flag, "alt").await, Some(country));
}

#[then(regex = r"^(\d+) players? (?:is|are) in the results$")]
async fn players_are_in_the_results(world: &mut WebWorld, count: usize) {
    assert_eq!(
        count_of(&results(world, "player"), "The page could not be read").await,
        count
    );
}

#[then("the search page lists nothing")]
async fn the_search_page_lists_nothing(world: &mut WebWorld) {
    assert_eq!(
        count_of(
            &world.page().locator("main .search-list"),
            "The page could not be read"
        )
        .await,
        0
    );
    assert_eq!(
        count_of(
            &world.page().locator("main .search-none"),
            "The page could not be read"
        )
        .await,
        0
    );
}

#[then(regex = r"^the search page (does not say|says) nothing was found$")]
async fn the_search_page_says_nothing_was_found(world: &mut WebWorld, which: String) {
    assert_eq!(
        count_of(
            &world.page().locator("main .search-none"),
            "The page could not be read"
        )
        .await,
        usize::from(which == "says")
    );
}

// Going to what was found --------------------------------------------------------------------

async fn follow(world: &WebWorld, link: Locator) {
    navigated_by(world, || async {
        link.click(None)
            .await
            .unwrap_or_else(|failure| panic!("What was found could not be pressed: {failure}"));
    })
    .await;
}

#[when(expr = "the found tournament {string} is pressed")]
async fn the_found_tournament_is_pressed(world: &mut WebWorld, name: String) {
    follow(world, named(world, "tournament", &name)).await;
}

#[when(expr = "the found player {string} is pressed")]
async fn the_found_player_is_pressed(world: &mut WebWorld, name: String) {
    let found = world.page().locator(format!(
        "main .search-player a, main .players-search-found a >> {}",
        exactly(&name)
    ));
    follow(world, found).await;
}

#[when(expr = "the found competition {string} is pressed")]
async fn the_found_competition_is_pressed(world: &mut WebWorld, name: String) {
    follow(world, named(world, "competition", &name)).await;
}

// The reader's language ----------------------------------------------------------------------

#[then("every word in the page's content but the names found is in the test locale")]
async fn every_word_in_the_pages_content_but_the_names_found_is_in_the_test_locale(
    world: &mut WebWorld,
) {
    let stray = unmarked_within(
        world,
        "main",
        &[
            ".tournament-name",
            ".tournament-dates",
            // A sport's code, as AC is, is a code and no word of any language.
            ".tournament-sport",
            ".search-of",
            ".search-player a",
        ],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words on the page came from elsewhere: {stray:?}"
    );
}

#[then("every word in the header's search box is in the test locale")]
async fn every_word_in_the_headers_search_box_is_in_the_test_locale(world: &mut WebWorld) {
    // The box is a field and a picture, so what it says is in the attributes a reader is told
    // rather than in text. Every one of them is read, so that a placeholder or a title added
    // later is held to the language too, and so is any text that is added.
    let said = world
        .page()
        .evaluate::<Vec<String>>(
            r#"(() => {
      const form = document.querySelector("header.site-bar .site-search");
      const found = [];
      for (const each of [form, ...form.querySelectorAll("*")]) {
        for (const name of ["aria-label", "placeholder", "title", "alt"]) {
          const value = each.getAttribute(name);
          if (value !== null) found.push(value);
        }
      }
      const text = form.textContent.trim();
      if (/\p{L}/u.test(text)) found.push(text);
      return found;
    })()"#,
            (),
        )
        .await
        .unwrap_or_else(|failure| panic!("The search box could not be read: {failure}"));
    assert!(!said.is_empty(), "The search box says nothing.");
    let stray: Vec<&String> = said.iter().filter(|words| !is_marked(words)).collect();
    assert!(
        stray.is_empty(),
        "Words in the box came from elsewhere: {stray:?}"
    );
}

// The blurb to refine the search, beneath the end of a list that was cut.
fn blurb_of(world: &WebWorld, kind: &str) -> Locator {
    world.page().locator(format!(
        "main .search-list:has(.search-{}) .search-more",
        kind_of(kind)
    ))
}

#[then(regex = r"^the (tournaments|players|competitions) found (say|do not say) there are more$")]
async fn the_found_say_there_are_more(world: &mut WebWorld, kind: String, which: String) {
    assert_eq!(
        count_of(&blurb_of(world, &kind), "The page could not be read").await,
        usize::from(which == "say")
    );
}

#[then(
    regex = r"^the blurb to refine the search is after the last (tournament|player|competition) found$"
)]
async fn the_blurb_to_refine_the_search_is_after_the_last_found(
    world: &mut WebWorld,
    kind: String,
) {
    let after = world.page().locator(format!(
        "main .search-list:has(.search-{kind}) > :is(ul, table) + .search-more"
    ));
    assert_eq!(count_of(&after, "The page could not be read").await, 1);
}

#[then("the competitions found are before the players found")]
async fn the_competitions_found_are_before_the_players_found(world: &mut WebWorld) {
    let headings = world
        .page()
        .locator("main .search-list > h2")
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The headings could not be read: {failure}"));
    let competitions = headings.iter().position(|each| each == "Competitions");
    let players = headings.iter().position(|each| each == "Players");
    let (Some(competitions), Some(players)) = (competitions, players) else {
        panic!("{}", headings.join(", "));
    };
    assert!(competitions < players, "{}", headings.join(", "));
}

// The dates of the row of `name` in a table of what was found, "found tournaments" or "found
// competitions".
fn dates_found(world: &WebWorld, which: &str, name: &str) -> Locator {
    world
        .page()
        .locator(format!(
            r#"main section[data-list="{}"] tbody tr"#,
            &which[6..]
        ))
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!("a.search-name >> {}", exactly(name))),
            ),
        )
        .locator(".tournament-dates")
}

#[then(
    regex = r#"^the dates of "(.*)" in the (found tournaments|found competitions) are on (\d+) lines?$"#
)]
async fn the_dates_of_in_the_found_are_on_lines(
    world: &mut WebWorld,
    name: String,
    which: String,
    count: usize,
) {
    let lines = lines_drawn(&dates_found(world, &which, &name)).await;
    assert_eq!(lines.len(), count, "They are {}.", lines.join(" / "));
}

#[then(
    regex = r#"^the (first|second) line of the dates of "(.*)" in the (found tournaments|found competitions) is "(.*)"$"#
)]
async fn the_line_of_the_dates_of_in_the_found_is(
    world: &mut WebWorld,
    place: String,
    name: String,
    which: String,
    expected: String,
) {
    let lines = lines_drawn(&dates_found(world, &which, &name)).await;
    let line = lines.get(usize::from(place != "first"));
    assert_eq!(line, Some(&expected), "They are {}.", lines.join(" / "));
}

#[then(regex = r#"^the (first|second|third) player found is "(.*)"$"#)]
async fn the_player_found_is(world: &mut WebWorld, which: String, name: String) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|&each| each == which)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or_else(|| panic!("There is no {which} player."));
    assert_eq!(
        inner_text_of(&results(world, "player").nth(at))
            .await
            .trim(),
        name
    );
}
