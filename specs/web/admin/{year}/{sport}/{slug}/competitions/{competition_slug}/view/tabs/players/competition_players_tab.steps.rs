//! A competition's Players tab (`competition_players_tab.feature`). Its list is drawn as the
//! tournament's Players tab's is, so the steps that read a player's row are that tab's
//! (`players_tab.steps.rs`); these are what this tab has of its own: the drop-down of players to
//! add, those playing and the withdrawn, asking before removing or withdrawing, and dragging a
//! player into another place.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{CDPSession, FilterOptions, MouseOptions, SelectOption};
use serde_json::{Value, json};

use crate::support::kept::kept_of;
use crate::support::languages::unmarked;
use crate::support::marks::{is_marked, unmarked_within};
use crate::support::matching::exactly;
use crate::support::modal_dialog::{dialog_of, opened};
use crate::support::ordinals::ordinal;
use crate::support::page_reads::{attached_within, attribute_within, nth, read, trimmed};
use crate::support::tournament_page::{eventually, settled, tab_panel};
use crate::support::words::words_for;
use crate::support::world::WebWorld;

/// A tab of a competition's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompetitionTab {
    /// The players playing in it, and those withdrawn.
    Players,
    /// Its games' scores.
    Scores,
}

/// Opens the page of the competition `competition` of `name`, on `tab`.
///
/// # Panics
///
/// Where `name` has no competition called `competition`, or the page or the tab will not open.
pub async fn open_competition_tab(
    world: &WebWorld,
    competition: &str,
    name: &str,
    tab: CompetitionTab,
) {
    let tournament = kept_of(world, name).await;
    let found = tournament
        .competitions
        .iter()
        .find(|each| each.name == competition)
        .unwrap_or_else(|| panic!("{name} has no competition {competition}."));
    world
        .page()
        .goto(
            &format!(
                "{}/admin/{}/competitions/{}",
                world.base_url, tournament.address, found.slug
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {competition} would not open: {failure}"));
    let tab = match tab {
        CompetitionTab::Players => "players",
        CompetitionTab::Scores => "scores",
    };
    world
        .page()
        .locator(format!("#tab-{tab}"))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab {tab} would not open: {failure}"));
    settled(world).await;
}

/// That what is said above `found` was refused with `code` among its codes, by the codes it
/// carries rather than the words, which are the reader's language's to choose.
///
/// # Errors
///
/// Where it does not say so, with what it says.
pub async fn refused_with(found: &Locator, code: &str, what: &str) -> Result<(), String> {
    let refused = attribute_within(found, "data-refused", 500.0)
        .await?
        .unwrap_or_default();
    if refused.split(' ').any(|each| each == code) {
        Ok(())
    } else {
        Err(format!(
            "{what} refused with {}.",
            if refused.is_empty() {
                "nothing"
            } else {
                &refused
            }
        ))
    }
}

/// Whether `found` has the focus, asked of it rather than found by its label.
///
/// # Errors
///
/// Where it cannot be asked.
pub async fn has_the_focus(found: &Locator) -> Result<bool, String> {
    read(
        found
            .evaluate(
                "(element) => element === document.activeElement",
                None::<()>,
            )
            .await,
        "It could not be asked",
    )
}

#[given(regex = r#"^the players of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the players of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
async fn the_players_of_in_are_open(world: &mut WebWorld, competition: String, name: String) {
    open_competition_tab(world, &competition, &name, CompetitionTab::Players).await;
}

async fn names_in(world: &WebWorld, list: &str) -> Result<Vec<String>, String> {
    read(
        tab_panel(world)
            .locator(format!(
                r#"ul[data-listed="{list}"] > .listed-item .listed-name"#
            ))
            .all_inner_texts()
            .await,
        "The names could not be read",
    )
    .map(trimmed)
}

// The list a step names, by the words it names it with.
fn list_said(said: &str) -> &'static str {
    match said {
        "those playing" => "playing",
        "the withdrawn" => "withdrawn",
        _ => panic!("There is no list of {said}."),
    }
}

#[then(regex = r#"^the player "([^"]*)" is listed among (those playing|the withdrawn)$"#)]
async fn the_player_is_listed_among(world: &mut WebWorld, name: String, said: String) {
    let world = &*world;
    let list = list_said(&said);
    eventually(world, || async {
        let names = names_in(world, list).await?;
        if names.contains(&name) {
            Ok(())
        } else {
            Err(format!("{said} are {names:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the player "([^"]*)" is not listed among (those playing|the withdrawn)$"#)]
async fn the_player_is_not_listed_among(world: &mut WebWorld, name: String, said: String) {
    let world = &*world;
    let list = list_said(&said);
    eventually(world, || async {
        let names = names_in(world, list).await?;
        if names.contains(&name) {
            Err(format!("{said} are {names:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

// In none of the lists, whatever they are: those playing and the withdrawn here, and those in use
// and the archived on a team's page.
#[then(expr = "the player {string} is not listed")]
async fn the_player_is_not_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = read(
            tab_panel(world)
                .locator("ul[data-listed] > .listed-item .listed-name")
                .all_inner_texts()
                .await,
            "The names could not be read",
        )?;
        if listed.iter().any(|each| each.trim() == name) {
            Err(format!("{name} is listed."))
        } else {
            Ok(())
        }
    })
    .await;
}

fn heading(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".listed-archived-heading")
}

#[then(expr = "the withdrawn players are headed {string}")]
async fn the_withdrawn_players_are_headed(world: &mut WebWorld, words: String) {
    let world = &*world;
    eventually(world, || async {
        let said = read(
            heading(world).inner_text().await,
            "The heading could not be read",
        )?;
        if said.trim() == words {
            Ok(())
        } else {
            Err(format!("They are headed {said:?}."))
        }
    })
    .await;
}

#[then("no heading for the withdrawn players is shown")]
async fn no_heading_for_the_withdrawn_players_is_shown(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if names_in(world, "playing").await?.is_empty() {
            return Err("Nobody is listed as playing.".to_owned());
        }
        match read(
            heading(world).count().await,
            "The heading could not be counted",
        )? {
            0 => Ok(()),
            count => Err(format!("{count} headings are shown.")),
        }
    })
    .await;
}

#[then(expr = "the tab does not offer {string}")]
async fn the_tab_does_not_offer(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        match read(
            tab_panel(world)
                .locator("section > p button")
                .locator(exactly(&option))
                .count()
                .await,
            "The buttons could not be counted",
        )? {
            0 => Ok(()),
            _ => Err(format!("The tab offers {option}.")),
        }
    })
    .await;
}

#[then("the tab says every player is in the competition")]
async fn the_tab_says_every_player_is_in_the_competition(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        match read(
            tab_panel(world).locator(".listed-all").count().await,
            "What the tab says could not be counted",
        )? {
            1 => Ok(()),
            count => Err(format!("The tab says it {count} times.")),
        }
    })
    .await;
}

// The drop-down of players to add --------------------------------------------------------------

fn drop_down(world: &WebWorld) -> Locator {
    tab_panel(world).locator("select.listed-choice")
}

// The players it offers, without the choice of nobody it begins on.
async fn offered(world: &WebWorld) -> Result<Vec<String>, String> {
    read(
        drop_down(world)
            .locator(r#"option:not([value=""])"#)
            .all_inner_texts()
            .await,
        "The drop-down could not be read",
    )
    .map(trimmed)
}

#[given(expr = "{string} is chosen to add")]
async fn is_chosen_to_add(world: &mut WebWorld, name: String) {
    settled(world).await;
    drop_down(world)
        .select_option(SelectOption::Label(name.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be chosen: {failure}"));
}

#[when("nobody is chosen to add")]
async fn nobody_is_chosen_to_add(world: &mut WebWorld) {
    settled(world).await;
    drop_down(world)
        .select_option(SelectOption::Value(String::new()), None)
        .await
        .unwrap_or_else(|failure| panic!("Nobody could be chosen: {failure}"));
}

// What is said beneath the drop-down, by the codes it carries rather than the words, which are
// the reader's language's to choose.
fn said_beneath(world: &WebWorld) -> Locator {
    tab_panel(world).locator("#competition-players-refused")
}

#[then(expr = "the drop-down of players to add is refused with {string}")]
async fn the_drop_down_of_players_to_add_is_refused_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        refused_with(&said_beneath(world), &code, "The drop-down is").await
    })
    .await;
}

// Its own words, in English, rather than the tab's words for any refusal, which a refusal whose
// words the admin was not sent would be said in.
#[then(expr = "the drop-down of players to add says the words for {string}")]
async fn the_drop_down_of_players_to_add_says_the_words_for(world: &mut WebWorld, code: String) {
    let world = &*world;
    let words = words_for(&code);
    eventually(world, || async {
        let beneath = said_beneath(world);
        attached_within(&beneath, 500.0).await?;
        let said = read(beneath.inner_text().await, "It could not be read")?;
        if unmarked(&said).trim() == words {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

#[then("what is refused is read out with the drop-down of players to add")]
async fn what_is_refused_is_read_out_with_the_drop_down(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let described = attribute_within(&drop_down(world), "aria-describedby", 500.0).await?;
        if described.as_deref() != Some("competition-players-refused") {
            return Err(format!("The drop-down is described by {described:?}."));
        }
        match read(said_beneath(world).count().await, "It could not be counted")? {
            1 => Ok(()),
            count => Err(format!("{count} things are said beneath it.")),
        }
    })
    .await;
}

#[then("nothing is said beneath the drop-down of players to add")]
async fn nothing_is_said_beneath_the_drop_down(world: &mut WebWorld) {
    settled(world).await;
    let world = &*world;
    eventually(world, || async {
        let count = read(said_beneath(world).count().await, "It could not be counted")?;
        if count != 0 {
            return Err(format!("{count} things are said beneath it."));
        }
        let described = read(
            drop_down(world).get_attribute("aria-describedby").await,
            "The drop-down could not be read",
        )?;
        match described {
            None => Ok(()),
            Some(described) => Err(format!("The drop-down is described by {described}.")),
        }
    })
    .await;
}

#[then(expr = "the player {string} is offered to add")]
async fn the_player_is_offered_to_add(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world).await?;
        if all.contains(&name) {
            Ok(())
        } else {
            Err(format!("The drop-down offers {all:?}."))
        }
    })
    .await;
}

#[then(expr = "the player {string} is not offered to add")]
async fn the_player_is_not_offered_to_add(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world).await?;
        if all.contains(&name) {
            Err(format!("The drop-down offers {all:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

// Asked of the drop-down itself rather than found by its label, as the admin's forms' fields are,
// since it is not in a form.
#[then("the drop-down of players to add has the focus")]
async fn the_drop_down_of_players_to_add_has_the_focus(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if has_the_focus(&drop_down(world)).await? {
            Ok(())
        } else {
            Err("Something other than the drop-down has the focus.".to_owned())
        }
    })
    .await;
}

#[then(expr = "the first player offered to add is {string}")]
async fn the_first_player_offered_to_add_is(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world).await?;
        if all.first() == Some(&name) {
            Ok(())
        } else {
            Err(format!("The drop-down offers {all:?}."))
        }
    })
    .await;
}

#[then("the first player offered to add is in the test locale")]
async fn the_first_player_offered_to_add_is_in_the_test_locale(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world).await?;
        match all.first() {
            Some(first) if is_marked(first) => Ok(()),
            first => Err(format!("The first offered is {first:?}.")),
        }
    })
    .await;
}

#[then(expr = "the drop-down of players to add is at least {int} pixels tall")]
async fn the_drop_down_of_players_to_add_is_at_least_pixels_tall(
    world: &mut WebWorld,
    pixels: i32,
) {
    let world = &*world;
    eventually(world, || async {
        let found = read(
            drop_down(world).bounding_box().await,
            "It could not be measured",
        )?
        .ok_or_else(|| "It is not laid out.".to_owned())?;
        if found.height >= f64::from(pixels) {
            Ok(())
        } else {
            Err(format!("It is {} tall.", found.height))
        }
    })
    .await;
}

// Asking before removing or withdrawing --------------------------------------------------------

/// The row of the player `name` in any of the tab's lists.
pub fn listed_item(world: &WebWorld, name: &str) -> Locator {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(name))),
            ),
        )
}

// Whatever the button is called in the reader's language.
#[when(regex = r#"^the way to (remove|withdraw) the player "([^"]*)" is pressed$"#)]
async fn the_way_to_remove_the_player_is_pressed(
    world: &mut WebWorld,
    action: String,
    name: String,
) {
    settled(world).await;
    listed_item(world, &name)
        .locator(format!(r#"button[data-action="{action}"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to {action} {name} could not be pressed: {failure}")
        });
}

async fn asked(world: &WebWorld) -> Locator {
    opened(world).await;
    dialog_of(world)
}

#[then("a modal dialog asks to confirm")]
async fn a_modal_dialog_asks_to_confirm(world: &mut WebWorld) {
    asked(world).await;
}

// What opened is the dialog it opens, if any, not a question about it: one that asks has the
// button that does it and Cancel, and nothing to type in.
#[then("no modal dialog asks to confirm")]
async fn no_modal_dialog_asks_to_confirm(world: &mut WebWorld) {
    let question = asked(world).await;
    assert!(
        question
            .locator("input")
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"))
            > 0,
        "A modal dialog asks to confirm."
    );
}

#[then(expr = "the question names {string}")]
async fn the_question_names(world: &mut WebWorld, name: String) {
    let said = asked(world)
        .await
        .locator(".dialog-content")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The question could not be read: {failure}"));
    assert!(said.contains(&name), "It says {said:?}.");
}

// Confirmed by the button that does what it asks about, which comes first, and declined by
// Cancel, which comes last.
#[given("the question is confirmed")]
#[when("the question is confirmed")]
async fn the_question_is_confirmed(world: &mut WebWorld) {
    asked(world)
        .await
        .locator(".dialog-buttons button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The question could not be confirmed: {failure}"));
    settled(world).await;
}

#[when("the question is declined")]
async fn the_question_is_declined(world: &mut WebWorld) {
    asked(world)
        .await
        .locator(".dialog-buttons button")
        .last()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The question could not be declined: {failure}"));
    settled(world).await;
}

// The player's name is filled into the question's words, inside their marks.
#[then("every word in the question but the player's name is in the test locale")]
async fn every_word_in_the_question_but_the_players_name(world: &mut WebWorld) {
    asked(world).await;
    let stray = unmarked_within(world, "dialog[open]", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the question came from elsewhere: {stray:?}"
    );
}

// Dragging a player into another place ---------------------------------------------------------

/// What a player is dragged by.
fn handle_in(row: &Locator) -> Locator {
    row.locator(".listed-handle")
}

/// The row at `place` among every row listed, those playing first, since a knockout's byes are
/// all called Bye.
fn row_listed(world: &WebWorld, place: &str) -> Locator {
    nth(
        &tab_panel(world).locator("ul[data-listed] > .listed-item"),
        ordinal(place),
    )
}

fn withdrawn_rows(world: &WebWorld) -> Locator {
    tab_panel(world).locator(r#"ul[data-listed="withdrawn"] > .listed-item"#)
}

/// The middle of `found` in the window, once it is drawn.
async fn middle_of(found: &Locator, what: &str) -> (f64, f64) {
    attached_within(found, 5_000.0)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not there: {failure}"));
    let found = found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not laid out."));
    (found.x + found.width / 2.0, found.y + found.height / 2.0)
}

/// The box `found` is drawn in, once it is drawn.
async fn box_of(found: &Locator, what: &str) -> (f64, f64) {
    attached_within(found, 5_000.0)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not there: {failure}"));
    let found = found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not laid out."));
    (found.y, found.y + found.height)
}

/// Where a drag of `row` onto `onto` begins and ends: on the row's handle, and as far down or up
/// as the middle of `onto` is from the middle of the row, so that the row's middle comes to rest
/// on the other's, which is letting it go there. The page is scrolled first so that both rows are
/// in the middle of the window, since a pointer is only ever in the window, and one held near its
/// edge scrolls the page.
async fn drag_path(world: &WebWorld, row: &Locator, onto: &Locator) -> ((f64, f64), f64) {
    settled(world).await;
    let (row_top, row_bottom) = box_of(row, "The row dragged").await;
    let (onto_top, onto_bottom) = box_of(onto, "The row let go on").await;
    let middle = f64::midpoint(row_top.min(onto_top), row_bottom.max(onto_bottom));
    world
        .page()
        .evaluate_expression(&format!(
            "window.scrollBy(0, {middle} - window.innerHeight / 2)"
        ))
        .await
        .unwrap_or_else(|failure| panic!("The page could not be scrolled: {failure}"));
    let (x, y) = middle_of(&handle_in(row), "The handle").await;
    let (_, from) = middle_of(row, "The row dragged").await;
    let (_, to) = middle_of(onto, "The row let go on").await;
    ((x, y), y + to - from)
}

// Moved in several steps, so that the page is told of the pointer on its way, as a hand moves
// it, and first by a little, as a hand lifts a row before taking it anywhere.
const STEPS: u32 = 10;

async fn mouse_held(world: &WebWorld, (x, y): (f64, f64), to: f64) {
    let mouse = world.page().mouse();
    let moving = |steps| MouseOptions::builder().steps(steps).build();
    mouse
        .move_to(x, y, None)
        .await
        .unwrap_or_else(|failure| panic!("The pointer could not be moved: {failure}"));
    mouse
        .down(None)
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be pressed: {failure}"));
    mouse
        .move_to(x, y + if to < y { -8.0 } else { 8.0 }, moving(2))
        .await
        .unwrap_or_else(|failure| panic!("The row could not be lifted: {failure}"));
    mouse
        .move_to(x, to, moving(STEPS))
        .await
        .unwrap_or_else(|failure| panic!("The row could not be dragged: {failure}"));
}

async fn mouse_let_go(world: &WebWorld) {
    world
        .page()
        .mouse()
        .up(None)
        .await
        .unwrap_or_else(|failure| panic!("The row could not be let go: {failure}"));
}

async fn mouse_dragged(world: &WebWorld, row: &Locator, onto: &Locator) {
    let (from, to) = drag_path(world, row, onto).await;
    mouse_held(world, from, to).await;
    mouse_let_go(world).await;
}

#[given(
    regex = r#"^the player "([^"]*)" is dragged into the place of the (first|second|third|fourth) player listed$"#
)]
#[when(
    regex = r#"^the player "([^"]*)" is dragged into the place of the (first|second|third|fourth) player listed$"#
)]
async fn the_player_is_dragged_into_the_place_of(
    world: &mut WebWorld,
    name: String,
    place: String,
) {
    mouse_dragged(
        world,
        &listed_item(world, &name),
        &row_listed(world, &place),
    )
    .await;
}

#[when(
    regex = r"^the (first|second|third|fourth) player listed is dragged into the place of the (first|second|third|fourth) player listed$"
)]
async fn the_nth_player_listed_is_dragged_into_the_place_of(
    world: &mut WebWorld,
    from: String,
    place: String,
) {
    mouse_dragged(world, &row_listed(world, &from), &row_listed(world, &place)).await;
}

#[when(expr = "the player {string} is dragged onto the withdrawn players")]
async fn is_dragged_onto_the_withdrawn_players(world: &mut WebWorld, name: String) {
    mouse_dragged(
        world,
        &listed_item(world, &name),
        &withdrawn_rows(world).first(),
    )
    .await;
}

#[given(
    regex = r#"^the player "([^"]*)" is held in the place of the (first|second|third|fourth) player listed$"#
)]
async fn is_held_in_the_place_of(world: &mut WebWorld, name: String, place: String) {
    let (from, to) = drag_path(
        world,
        &listed_item(world, &name),
        &row_listed(world, &place),
    )
    .await;
    mouse_held(world, from, to).await;
}

#[when("the player is let go")]
async fn the_player_is_let_go(world: &mut WebWorld) {
    mouse_let_go(world).await;
}

// Chromium is told to behave as a touch screen, and a finger is put on the page through its own
// protocol, as `text_size.steps.rs` does, so that what is tried is what a finger does to the
// browser, scrolling and all, rather than events written for the page to receive.
async fn sent(session: &CDPSession, method: &str, params: Value) {
    session
        .send(method, Some(params))
        .await
        .unwrap_or_else(|failure| panic!("{method} was refused: {failure}"));
}

async fn touched(session: &CDPSession, kind: &str, x: f64, y: f64) {
    sent(
        session,
        "Input.dispatchTouchEvent",
        json!({ "type": kind, "touchPoints": [{ "x": x, "y": y, "id": 1 }] }),
    )
    .await;
}

#[when(
    regex = r#"^a finger drags the player "([^"]*)" into the place of the (first|second|third|fourth) player listed$"#
)]
async fn a_finger_drags_the_player(world: &mut WebWorld, name: String, place: String) {
    let ((x, y), to) = drag_path(
        world,
        &listed_item(world, &name),
        &row_listed(world, &place),
    )
    .await;
    let session = world
        .context()
        .new_cdp_session(world.page())
        .await
        .expect("a session of the browser's protocol");
    sent(
        &session,
        "Emulation.setTouchEmulationEnabled",
        json!({ "enabled": true, "maxTouchPoints": 1 }),
    )
    .await;
    touched(&session, "touchStart", x, y).await;
    for step in 1..=STEPS {
        let at = y + (to - y) * f64::from(step) / f64::from(STEPS);
        touched(&session, "touchMove", x, at).await;
    }
    sent(
        &session,
        "Input.dispatchTouchEvent",
        json!({ "type": "touchEnd", "touchPoints": [] }),
    )
    .await;
    session.detach().await.expect("the session let go of");
}

/// How many handles `row` offers, once the row itself is there.
async fn handles_on(row: &Locator, what: &str) -> Result<usize, String> {
    match read(row.count().await, "The rows could not be counted")? {
        1 => read(
            handle_in(row).count().await,
            "The handles could not be counted",
        ),
        count => Err(format!("There are {count} rows of {what}.")),
    }
}

async fn draggable(world: &WebWorld, row: &Locator, what: &str, can: bool) {
    eventually(world, || async {
        let handles = handles_on(row, what).await?;
        match (handles, can) {
            (1, true) | (0, false) => Ok(()),
            (handles, _) => Err(format!("{what} has {handles} handles to drag by.")),
        }
    })
    .await;
}

#[then(regex = r#"^the player "([^"]*)" (can|cannot) be dragged$"#)]
async fn the_player_can_be_dragged(world: &mut WebWorld, name: String, can: String) {
    let world = &*world;
    draggable(world, &listed_item(world, &name), &name, can == "can").await;
}

#[then(regex = r"^the (first|second|third|fourth) player listed can be dragged$")]
async fn the_nth_player_listed_can_be_dragged(world: &mut WebWorld, place: String) {
    let world = &*world;
    draggable(
        world,
        &row_listed(world, &place),
        &format!("the {place} player"),
        true,
    )
    .await;
}

/// The handle to drag the player `name` by, once it is there.
async fn handle_of(world: &WebWorld, name: &str) -> Locator {
    let handle = handle_in(&listed_item(world, name));
    eventually(world, || attached_within(&handle, 500.0)).await;
    handle
}

#[then(expr = "the handle to drag the player {string} is hidden from a reader who cannot see it")]
async fn the_handle_is_hidden_from_a_reader_who_cannot_see_it(world: &mut WebWorld, name: String) {
    let handle = handle_of(world, &name).await;
    let hidden = handle
        .get_attribute("aria-hidden")
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be read: {failure}"));
    assert_eq!(hidden.as_deref(), Some("true"), "The handle is read out.");
}

// Not a stop of the keyboard's: what is focusable has a place in the order Tab goes in.
#[then(expr = "the handle to drag the player {string} cannot be reached from the keyboard")]
async fn the_handle_cannot_be_reached_from_the_keyboard(world: &mut WebWorld, name: String) {
    let handle = handle_of(world, &name).await;
    let reached: bool = read(
        handle
            .evaluate("(element) => element.tabIndex >= 0", None::<()>)
            .await,
        "The handle could not be asked",
    )
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(!reached, "The handle can be reached from the keyboard.");
}

async fn said_when_pointed_at(world: &WebWorld, name: &str) -> String {
    handle_of(world, name)
        .await
        .get_attribute("title")
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be read: {failure}"))
        .unwrap_or_else(|| panic!("The handle to drag {name} says nothing when pointed at."))
}

#[then(expr = "the handle to drag the player {string} says {string} when pointed at")]
async fn the_handle_says_when_pointed_at(world: &mut WebWorld, name: String, words: String) {
    let said = said_when_pointed_at(world, &name).await;
    assert_eq!(said, words, "The handle says {said:?}.");
}

#[then(
    expr = "what the handle to drag the player {string} says when pointed at is in the test locale"
)]
async fn what_the_handle_says_is_in_the_test_locale(world: &mut WebWorld, name: String) {
    let said = said_when_pointed_at(world, &name).await;
    assert!(is_marked(&said), "The handle says {said:?}.");
}

#[then(expr = "the handle to drag the player {string} is at least {int} pixels tall")]
async fn the_handle_is_at_least_pixels_tall(world: &mut WebWorld, name: String, pixels: i32) {
    let handle = handle_of(world, &name).await;
    let found = handle
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The handle could not be measured: {failure}"))
        .expect("The handle is not laid out.");
    assert!(
        found.height >= f64::from(pixels),
        "The handle is {} pixels tall.",
        found.height
    );
}
