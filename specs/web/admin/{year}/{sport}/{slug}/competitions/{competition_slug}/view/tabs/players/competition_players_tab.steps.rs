//! A competition's Players tab (`{competition_slug}/view/tabs/players/`). Its list is drawn as the
//! tournament's Players tab's is, so the steps that read a player's row are that tab's
//! (`players_tab.steps.rs`); these are what this tab has of its own: the drop-down of players to
//! add, those playing and the withdrawn, asking before removing or withdrawing, and dragging a
//! player into another place, in this tab or the tournament's Players tab.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{FilterOptions, SelectOption};

use crate::support::browsing::dragging::{
    draggable, finger_dragged, handle_hidden, handle_out_of_reach, handle_tall_enough,
    mouse_dragged, mouse_held_over, row_listed, said_in_the_test_locale, said_when_pointed_at,
};
use crate::support::browsing::matching::exactly;
use crate::support::browsing::page_reads::{attached_within, attribute_within, read, trimmed};
use crate::support::locales::languages::unmarked;
use crate::support::locales::marks::{is_marked, unmarked_within};
use crate::support::locales::words::words_for;
use crate::support::on_pages::modal_dialog::{dialog_of, opened};
use crate::support::on_pages::tournament_page::{eventually, settled, tab_panel};
use crate::support::running::held_back::{hold_back, is_held_back};
use crate::support::running::kept::kept_of;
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
            .evaluate("(element) => element === document.activeElement", ())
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
    // The list does not settle while the scenario holds it back.
    if !is_held_back(world) {
        settled(world).await;
    }
    drop_down(world)
        .select_option(SelectOption::Label(name.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be chosen: {failure}"));
}

#[given("the next list of the competition's players is held back")]
async fn the_next_list_of_the_competitions_players_is_held_back(world: &mut WebWorld) {
    hold_back(world, "GET", |path| {
        path.contains("/competitions/") && path.ends_with("/players")
    })
    .await;
}

#[then(expr = "{string} is still chosen to add")]
async fn is_still_chosen_to_add(world: &mut WebWorld, name: String) {
    settled(world).await;
    let chosen = drop_down(world)
        .locator("option:checked")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("Who is chosen could not be read: {failure}"));
    assert_eq!(chosen.trim(), name);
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
//
// The dragging is `support/browsing/dragging.rs`, shared with the tabs of a tournament's players
// and its competitions, whose players' steps are these: the tournament's Players tab lists its rows
// as this tab does, and these find a row in whichever tab is open.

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

#[given(
    regex = r#"^the player "([^"]*)" is held in the place of the (first|second|third|fourth) player listed$"#
)]
async fn is_held_in_the_place_of(world: &mut WebWorld, name: String, place: String) {
    mouse_held_over(
        world,
        &listed_item(world, &name),
        &row_listed(world, &place),
    )
    .await;
}

#[when(
    regex = r#"^a finger drags the player "([^"]*)" into the place of the (first|second|third|fourth) player listed$"#
)]
async fn a_finger_drags_the_player(world: &mut WebWorld, name: String, place: String) {
    finger_dragged(
        world,
        &listed_item(world, &name),
        &row_listed(world, &place),
    )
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

#[then(expr = "the handle to drag the player {string} is hidden from a reader who cannot see it")]
async fn the_handle_is_hidden_from_a_reader_who_cannot_see_it(world: &mut WebWorld, name: String) {
    handle_hidden(world, &listed_item(world, &name)).await;
}

#[then(expr = "the handle to drag the player {string} cannot be reached from the keyboard")]
async fn the_handle_cannot_be_reached_from_the_keyboard(world: &mut WebWorld, name: String) {
    handle_out_of_reach(world, &listed_item(world, &name)).await;
}

#[then(expr = "the handle to drag the player {string} says {string} when pointed at")]
async fn the_handle_says_when_pointed_at(world: &mut WebWorld, name: String, words: String) {
    let said = said_when_pointed_at(world, &listed_item(world, &name), &name).await;
    assert_eq!(said, words, "The handle says {said:?}.");
}

#[then(
    expr = "what the handle to drag the player {string} says when pointed at is in the test locale"
)]
async fn what_the_handle_says_is_in_the_test_locale(world: &mut WebWorld, name: String) {
    said_in_the_test_locale(world, &listed_item(world, &name), &name).await;
}

#[then(expr = "the handle to drag the player {string} is at least {int} pixels tall")]
async fn the_handle_is_at_least_pixels_tall(world: &mut WebWorld, name: String, pixels: i32) {
    handle_tall_enough(world, &listed_item(world, &name), pixels).await;
}
