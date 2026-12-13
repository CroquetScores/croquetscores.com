//! The players dialog (`players.feature`), open over a tournament's page. What finds a field,
//! presses a button, and reads a modal dialog or a player kept is shared with the player dialog
//! and the admin's other forms; these are what this dialog adds. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/view/modal-dialogs/players/players.steps.ts`.
use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use playwright_rs::protocol::GetByRoleOptions;
use playwright_rs::{AriaRole, BoundingBox, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attached, attribute_soon, read, there_soon,
};
use crate::support::kept::kept_of;
use crate::support::modal_dialog::pattern_in_selector;
use crate::support::tournament_page::{eventually, retried, tab_panel};
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN)
}

// The one box, found by the label the dialog gives it.
fn the_box(world: &WebWorld) -> Locator {
    dialog_of(world).get_by_label("Players", true)
}

/// What a scenario last wrote in the box, to hold what is left in it to.
struct Written(String);

// Narrows a locator to what has the whole of `words` and nothing else. The words are read as a
// pattern, as the TypeScript reads them, and not escaped.
fn having_only(words: &str) -> String {
    format!(
        "internal:has-text={}",
        pattern_in_selector(&format!("^{words}$"))
    )
}

// Measured once it is on the page, since Playwright for Rust does not wait for it before it
// measures, as Playwright for TypeScript does.
async fn box_of(found: &Locator, what: &str) -> Option<BoundingBox> {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be measured: {failure}"))
}

// What is drawn in the dialog ------------------------------------------------------

// A caption that is hidden is still in the page, for a screen reader, but is no larger than a
// point.
#[then("the players dialog draws no caption")]
async fn the_players_dialog_draws_no_caption(world: &mut WebWorld) {
    let size = box_of(&dialog_of(world).locator(".field-label"), "The caption").await;
    assert!(
        size.as_ref()
            .is_none_or(|size| size.width <= 1.0 && size.height <= 1.0),
        "The caption is drawn {size:?}."
    );
}

#[then("the players dialog draws no explanation")]
async fn the_players_dialog_draws_no_explanation(world: &mut WebWorld) {
    let explanations = dialog_of(world)
        .locator(".field-explanation")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
    assert_eq!(explanations, 0, "The players dialog draws an explanation.");
}

#[then(expr = "the players dialog is {int} pixels wide")]
async fn the_players_dialog_is_pixels_wide(world: &mut WebWorld, width: u32) {
    let size = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not laid out.");
    assert!(
        (size.width - f64::from(width)).abs() <= 1.0,
        "It is {} wide.",
        size.width
    );
}

#[then(expr = "the players dialog is {int} pixels from the left of the window")]
async fn the_players_dialog_is_pixels_from_the_left(world: &mut WebWorld, left: u32) {
    let size = box_of(&dialog_of(world), "The dialog")
        .await
        .expect("The dialog is not laid out.");
    assert!(
        (size.x - f64::from(left)).abs() <= 1.0,
        "It is {} from it.",
        size.x
    );
}

// The help icon -------------------------------------------------------------------

// The last dialog open, since one that tells the reader something is opened over the one that
// sent it and is the one being read.
fn help_icon(world: &WebWorld) -> Locator {
    dialog_of(world).locator("a.dialog-help").last()
}

async fn attribute_of(found: &Locator, name: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("It could not be read: {failure}"))
}

#[then(expr = "the players dialog has a help icon called {string}")]
async fn the_players_dialog_has_a_help_icon_called(world: &mut WebWorld, name: String) {
    let icons = dialog_of(world)
        .get_by_role(
            AriaRole::Link,
            Some(GetByRoleOptions::default().name(name.as_str()).exact(true)),
        )
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
    assert_eq!(icons, 1, "The dialog has {icons} links called {name}.");
}

#[then(expr = "the help icon leads to {string}")]
async fn the_help_icon_leads_to(world: &mut WebWorld, address: String) {
    assert_eq!(
        attribute_of(&help_icon(world), "href").await.as_deref(),
        Some(address.as_str())
    );
}

// The link inside a refusal's words, which is not the help icon in the title bar.
fn refusal_link(world: &WebWorld) -> Locator {
    dialog_of(world).locator(".field-message a")
}

async fn refusal_link_says(world: &WebWorld, name: &str, wanted: &str) {
    eventually(world, || async {
        let said = attribute_soon(&refusal_link(world), name).await?;
        if said.as_deref() == Some(wanted) {
            Ok(())
        } else {
            Err(format!("The refusal's link has the {name} {said:?}."))
        }
    })
    .await;
}

#[then(expr = "the refusal's link leads to {string}")]
async fn the_refusals_link_leads_to(world: &mut WebWorld, address: String) {
    refusal_link_says(world, "href", &address).await;
}

#[then("the refusal's link opens another tab")]
async fn the_refusals_link_opens_another_tab(world: &mut WebWorld) {
    refusal_link_says(world, "target", "_blank").await;
}

#[then("the help icon opens another tab")]
async fn the_help_icon_opens_another_tab(world: &mut WebWorld) {
    assert_eq!(
        attribute_of(&help_icon(world), "target").await.as_deref(),
        Some("_blank")
    );
}

#[then("the help icon is level with the dialog's title")]
async fn the_help_icon_is_level_with_the_dialogs_title(world: &mut WebWorld) {
    let icon = box_of(&help_icon(world), "The help icon").await;
    let title = box_of(&dialog_of(world).locator(".dialog-title"), "The title").await;
    let (Some(icon), Some(title)) = (icon, title) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        icon.y >= title.y && icon.y + icon.height <= title.y + title.height,
        "The help icon runs from {} to {}, and the title from {} to {}.",
        icon.y,
        icon.y + icon.height,
        title.y,
        title.y + title.height
    );
}

#[then(expr = "the page has the section {string} with the bookmark {string}")]
async fn the_page_has_the_section_with_the_bookmark(
    world: &mut WebWorld,
    heading: String,
    bookmark: String,
) {
    let said = world
        .page()
        .locator(format!("h2#{bookmark}"))
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The section could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(said.trim(), heading);
}

async fn box_soon(found: &Locator) -> Result<BoundingBox, String> {
    there_soon(found).await?;
    read(found.bounding_box().await, "It could not be measured")?
        .ok_or_else(|| "One is not drawn.".to_owned())
}

// The page is scrolled to the section by its address, and the pinned bar is over the top of the
// window, so the section must stop beneath it.
#[then(expr = "the section {string} is below the pinned bar")]
async fn the_section_is_below_the_pinned_bar(world: &mut WebWorld, heading: String) {
    let world = &*world;
    retried(|| async {
        let section = box_soon(
            &world.page().get_by_role(
                AriaRole::Heading,
                Some(
                    GetByRoleOptions::default()
                        .name(heading.as_str())
                        .exact(true),
                ),
            ),
        )
        .await?;
        let bar = box_soon(&world.page().locator(".site-bar")).await?;
        if section.y >= bar.y + bar.height {
            Ok(())
        } else {
            Err(format!(
                "The section is at {}, the bar ends at {}.",
                section.y,
                bar.y + bar.height
            ))
        }
    })
    .await;
}

// Beside Add Player ---------------------------------------------------------------

fn buttons_of_the_tab(world: &WebWorld) -> Locator {
    tab_panel(world).locator("section > p button")
}

#[then(expr = "the button after {string} is {string}")]
async fn the_button_after_is(world: &mut WebWorld, before: String, after: String) {
    let world = &*world;
    eventually(world, || async {
        let names: Vec<String> = read(
            buttons_of_the_tab(world).all_inner_texts().await,
            "The buttons could not be read",
        )?
        .iter()
        .map(|words| words.trim().to_owned())
        .collect();
        // As JavaScript finds the one after a button that is not there: the first.
        let next = names
            .iter()
            .position(|name| *name == before)
            .map_or(0, |at| at + 1);
        if names.get(next) == Some(&after) {
            Ok(())
        } else {
            Err(format!("The buttons are {names:?}."))
        }
    })
    .await;
}

// Looked for only once the tab has drawn its list of players, which is after it knows what the
// reader may do: before then a button that is not there is not there for want of the tab, and
// would be taken for one rightly kept away.
#[then(expr = "{string} is not offered")]
async fn is_not_offered(world: &mut WebWorld, name: String) {
    tab_panel(world)
        .locator(".listed, .listed-none")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab never drew its list: {failure}"));
    let offered = buttons_of_the_tab(world)
        .locator(having_only(&name))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The tab could not be read: {failure}"));
    assert_eq!(offered, 0, "{name} is offered.");
}

#[given("the way to add players is pressed")]
#[when("the way to add players is pressed")]
async fn the_way_to_add_players_is_pressed(world: &mut WebWorld) {
    buttons_of_the_tab(world)
        .nth(1)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to add players could not be pressed: {failure}"));
}

async fn write_in_the_box(world: &mut WebWorld, lines: String) {
    the_box(world)
        .fill(&lines, None)
        .await
        .unwrap_or_else(|failure| panic!("The lines could not be typed: {failure}"));
    world.keep(Written(lines));
}

// A list as long as the scenario says, a player to a line, under the one field every list needs.
#[given(expr = "a list of {int} players is typed as the {string}")]
async fn a_list_of_players_is_typed_as_the(world: &mut WebWorld, count: usize, label: String) {
    assert_eq!(label, "Players");
    let lines = std::iter::once("Name".to_owned())
        .chain((1..=count).map(|each| format!("Player {each}")))
        .collect::<Vec<_>>()
        .join("\n");
    write_in_the_box(world, lines).await;
}

// What is written ---------------------------------------------------------------

// The lines as the reader would paste them, from a spreadsheet or an entry form.
#[given(expr = "these lines are typed as the {string}:")]
async fn these_lines_are_typed_as_the(world: &mut WebWorld, label: String, step: &Step) {
    assert_eq!(label, "Players");
    let given = step
        .docstring
        .as_deref()
        .expect("The step gives the lines as a docstring.");
    // As Cucumber for JavaScript gives a docstring: without the line breaks around it.
    let text = given.strip_prefix('\n').unwrap_or(given);
    let text = text.strip_suffix('\n').unwrap_or(text);
    // A tab is written \t, since an editor turns a real one into spaces.
    let lines = text.replace(r"\t", "\t");
    write_in_the_box(world, lines).await;
}

#[then(expr = "{string} takes several lines")]
async fn takes_several_lines(world: &mut WebWorld, label: String) {
    let field = dialog_of(world).get_by_label(&label, true);
    attached(&field).await;
    let tag: String = field
        .evaluate("(element) => element.tagName", None::<()>)
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be read: {failure}"));
    assert_eq!(tag, "TEXTAREA", "{label} takes one line.");
}

#[then(expr = "{string} says the lines it was given")]
async fn says_the_lines_it_was_given(world: &mut WebWorld, label: String) {
    let world = &*world;
    let written = world
        .kept::<Written>()
        .map(|Written(lines)| lines.clone())
        .expect("Nothing was typed as the Players.");
    eventually(world, || async {
        let says = read(
            dialog_of(world)
                .get_by_label(&label, true)
                .input_value(None)
                .await,
            "The field could not be read",
        )?;
        if says == written {
            Ok(())
        } else {
            Err(format!("{label} says {says:?}."))
        }
    })
    .await;
}

// What was refused, line by line -----------------------------------------------

async fn refusals(world: &WebWorld, selector: &str) -> Result<usize, String> {
    read(
        dialog_of(world).locator(selector).count().await,
        "The dialog could not be read",
    )
}

#[then(expr = "{string} is refused with {string} on line {int}")]
async fn is_refused_with_on_line(world: &mut WebWorld, label: String, code: String, line: u32) {
    let world = &*world;
    let selector = format!(r#".field-message [data-code="{code}"][data-line="{line}"]"#);
    eventually(world, || async {
        if refusals(world, &selector).await? == 1 {
            Ok(())
        } else {
            Err(format!("{label}: {code} is not said of line {line}."))
        }
    })
    .await;
}

#[then(expr = "{string} is refused once with {string}")]
async fn is_refused_once_with(world: &mut WebWorld, label: String, code: String) {
    let world = &*world;
    let selector = format!(r#".field-message [data-code="{code}"]"#);
    eventually(world, || async {
        if refusals(world, &selector).await? == 1 {
            Ok(())
        } else {
            Err(format!("{label}: {code} is not said once."))
        }
    })
    .await;
}

#[then(expr = "{string} is not refused on line {int}")]
async fn is_not_refused_on_line(world: &mut WebWorld, label: String, line: u32) {
    // Waited for what is refused elsewhere first, so that nothing refused yet is not taken for
    // nothing refused at all.
    dialog_of(world)
        .locator(".field-message span")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("Nothing was refused anywhere: {failure}"));
    let refused = refusals(world, &format!(r#".field-message [data-line="{line}"]"#))
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(refused, 0, "{label}: line {line} is refused.");
}

// What was kept ------------------------------------------------------------------

async fn names_of(world: &WebWorld, tournament: &str) -> Vec<String> {
    kept_of(world, tournament)
        .await
        .players
        .into_iter()
        .map(|player| player.name)
        .collect()
}

#[then(expr = "the player {string} of {string} comes before the player {string}")]
async fn the_player_comes_before_the_player(
    world: &mut WebWorld,
    first: String,
    tournament: String,
    second: String,
) {
    let world = &*world;
    eventually(world, || async {
        let names = names_of(world, &tournament).await;
        let place = |name: &str| names.iter().position(|each| each == name);
        match (place(&first), place(&second)) {
            (Some(first_at), Some(second_at)) if first_at < second_at => Ok(()),
            _ => Err(format!("{tournament} has {names:?}.")),
        }
    })
    .await;
}

#[then(expr = "the Players tab lists the player {string}")]
async fn the_players_tab_lists_the_player(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = read(
            tab_panel(world)
                .locator(".listed-name")
                .locator(having_only(&name))
                .count()
                .await,
            "The tab could not be read",
        )?;
        if listed == 1 {
            Ok(())
        } else {
            Err(format!("The Players tab lists {name} {listed} times."))
        }
    })
    .await;
}

#[then(expr = "the player {string} of {string} has no handicap")]
async fn the_player_has_no_handicap(world: &mut WebWorld, name: String, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let players = kept_of(world, &tournament).await.players;
        match players.iter().find(|each| each.name == name) {
            None => Err(format!("{tournament} has no player {name}.")),
            Some(player) if player.handicap.is_none() => Ok(()),
            Some(player) => Err(format!("{name} has the handicap {:?}.", player.handicap)),
        }
    })
    .await;
}
