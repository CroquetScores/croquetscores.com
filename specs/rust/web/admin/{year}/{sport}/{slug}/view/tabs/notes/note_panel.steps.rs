//! The note panel (`note_panel.feature`), shown in a tournament's Notes tab in place of its list.
//! The TypeScript is `specs/web/admin/{year}/{sport}/{slug}/view/tabs/notes/notePanel.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::protocol::{BoundingBox, GetByRoleOptions, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, Locator};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attached, read,
};
use crate::support::kept::notes_of;
use crate::support::marks::{is_marked, unmarked_within};
use crate::support::tournament_page::eventually;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

fn panel_of(world: &WebWorld) -> Locator {
    world.page().locator("form.note-panel")
}

fn description(world: &WebWorld) -> Locator {
    panel_of(world).locator("#note-description")
}

fn toolbar(world: &WebWorld) -> Locator {
    panel_of(world).get_by_role(AriaRole::Toolbar, None)
}

fn exact_role(name: &str) -> GetByRoleOptions {
    GetByRoleOptions::default().name(name).exact(true)
}

fn tool(world: &WebWorld, name: &str) -> Locator {
    toolbar(world).get_by_role(AriaRole::Button, Some(exact_role(name)))
}

fn description_tab(world: &WebWorld, name: &str) -> Locator {
    panel_of(world).get_by_role(AriaRole::Tab, Some(exact_role(name)))
}

fn preview(world: &WebWorld) -> Locator {
    panel_of(world).locator(".note-preview")
}

// A feature cannot write a line break inside a step's quotes, so it writes "\n", which is read
// here as the line break it stands for.
fn with_line_breaks(written: &str) -> String {
    written.replace("\\n", "\n")
}

// An accented letter, one code point that takes two bytes to send. Not the letter with its accent
// typed after it, which takes three: a browser takes longer than a step may over laying out
// hundreds of thousands of accents.
const TWO_BYTES: &str = "\u{f6}";

const PLACES: [&str; 9] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];

/// What `found` says, its words trimmed.
///
/// # Panics
///
/// Where it is not drawn before Playwright stops waiting, or cannot be read.
async fn words_of(found: &Locator, what: &str) -> String {
    found
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be read: {failure}"))
        .trim()
        .to_owned()
}

/// The attribute `name` of `found`.
///
/// # Panics
///
/// Where it is not drawn before Playwright stops waiting, or cannot be read.
async fn attribute_of(found: &Locator, name: &str, what: &str) -> Option<String> {
    found
        .get_attribute(name)
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be read: {failure}"))
}

/// How many of `found` there are now.
///
/// # Panics
///
/// Where the page cannot be read.
async fn count_of(found: &Locator) -> usize {
    found
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The note panel could not be read: {failure}"))
}

/// Where `found` is laid out, once it is on the page, since Playwright for Rust does not wait for
/// it before it measures, as Playwright for TypeScript does.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting, or cannot be measured.
async fn box_of(found: &Locator) -> Option<BoundingBox> {
    attached(found).await;
    found
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("It could not be measured: {failure}"))
}

/// Waits for `found` to be drawn.
///
/// # Panics
///
/// Where it is not drawn before Playwright stops waiting.
async fn drawn(found: &Locator, what: &str) {
    found
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{what} is not drawn: {failure}"));
}

/// Waits for `found` to be on the page, drawn or not.
///
/// # Panics
///
/// Where it is not on the page before Playwright stops waiting.
async fn on_the_page(found: &Locator, what: &str) {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("{what} is not on the page: {failure}"));
}

// What is typed --------------------------------------------------------------------

#[given(expr = "{string} is typed in the description")]
async fn is_typed_in_the_description(world: &mut WebWorld, words: String) {
    description(world)
        .fill(&with_line_breaks(&words), None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

// Where the reader is in the box, as a tool left them, rather than in place of what the box
// holds.
#[when(expr = "{string} is typed in the description as it stands")]
async fn is_typed_in_the_description_as_it_stands(world: &mut WebWorld, words: String) {
    world
        .page()
        .keyboard()
        .type_text(&with_line_breaks(&words), None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

// Hundreds of thousands of characters, which Playwright's typing takes longer over than a step
// may: put in the box at once, as pasting them would, and the input event that pasting raises
// raised, so that the panel hears of it. React keeps its own note of what the box holds, and hears
// of a change only through the value's own setter, not the one it puts on the element.
async fn pasted(world: &WebWorld, words: &str) {
    description(world)
        .evaluate::<(), _>(
            r#"(element, value) => {
              Reflect.set(HTMLTextAreaElement.prototype, "value", value, element);
              element.dispatchEvent(new Event("input", { bubbles: true }));
            }"#,
            Some(words),
        )
        .await
        .unwrap_or_else(|failure| panic!("The description could not be pasted: {failure}"));
}

#[given(expr = "a description of {int} characters is typed")]
async fn a_description_of_characters_is_typed(world: &mut WebWorld, length: usize) {
    pasted(world, &"n".repeat(length)).await;
}

#[given(expr = "a description of {int} letters of two bytes each is typed")]
async fn a_description_of_letters_of_two_bytes_each_is_typed(world: &mut WebWorld, length: usize) {
    pasted(world, &TWO_BYTES.repeat(length)).await;
}

// As Playwright for TypeScript's selectText does, which Playwright for Rust has not: the box is
// given the focus and all it holds selected.
#[given("the description's words are all selected")]
async fn the_descriptions_words_are_all_selected(world: &mut WebWorld) {
    description(world)
        .evaluate::<(), ()>(
            "(textarea) => { textarea.focus(); textarea.select(); }",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The description could not be selected: {failure}"));
}

// The first line and the line break after it, as a triple-click selects a line in some browsers.
#[given("the description's first line is selected with its line break")]
async fn the_descriptions_first_line_is_selected_with_its_line_break(world: &mut WebWorld) {
    description(world)
        .evaluate::<(), ()>(
            r#"(textarea) => {
              textarea.focus();
              textarea.setSelectionRange(0, textarea.value.indexOf("\n") + 1);
            }"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The first line could not be selected: {failure}"));
}

#[then(expr = "the description says {string}")]
async fn the_description_says(world: &mut WebWorld, words: String) {
    let said = description(world)
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The description could not be read: {failure}"));
    assert_eq!(
        said,
        with_line_breaks(&words),
        "The description says {said:?}."
    );
}

#[then("the description has the focus")]
async fn the_description_has_the_focus(world: &mut WebWorld) {
    let focused: Option<String> = world
        .page()
        .evaluate::<(), _>("document.activeElement?.id ?? null", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"));
    assert_eq!(
        focused.as_deref(),
        Some("note-description"),
        "{focused:?} has the focus."
    );
}

// In English, the language a scenario reads the site in unless it says otherwise: the words a
// reader is told, which a code with none of its own would leave as the panel's words for anything
// at all.
#[then(expr = "the title is refused in the words for {string}")]
async fn the_title_is_refused_in_the_words_for(world: &mut WebWorld, key: String) {
    let words = words_for(&key);
    let message = panel_of(world).locator("#field-title-message");
    drawn(&message, "What is said of the title").await;
    let said = words_of(&message, "What is said of the title").await;
    assert_eq!(said, words, "The title is refused with {said:?}.");
}

#[then(expr = "the description is refused with {string}")]
async fn the_description_is_refused_with(world: &mut WebWorld, code: String) {
    let message = panel_of(world).locator("#note-description-message");
    drawn(&message, "What is said of the description").await;
    let codes = attribute_of(&message, "data-refused", "What is said of the description")
        .await
        .unwrap_or_default();
    assert!(
        codes.split(' ').any(|each| each == code),
        "It is refused with {}.",
        codes.split(' ').collect::<Vec<_>>().join(", ")
    );
}

// Write and Preview ------------------------------------------------------------------

#[then(expr = "the description's tab {string} is offered")]
async fn the_descriptions_tab_is_offered(world: &mut WebWorld, name: String) {
    let offered = count_of(&description_tab(world, &name)).await;
    assert_eq!(
        offered, 1,
        "The description offers {offered} tabs called {name}."
    );
}

#[then(expr = "the description's first tab is {string}")]
async fn the_descriptions_first_tab_is(world: &mut WebWorld, name: String) {
    let first = panel_of(world).get_by_role(AriaRole::Tab, None).first();
    let said = words_of(&first, "The first tab").await;
    assert_eq!(said, name, "The description's first tab is {said:?}.");
}

#[then(expr = "the description's tab {string} is the one being read")]
async fn the_descriptions_tab_is_the_one_being_read(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let selected = read(
            description_tab(world, &name)
                .get_attribute("aria-selected")
                .await,
            "The tab could not be read",
        )?;
        if selected.as_deref() == Some("true") {
            Ok(())
        } else {
            Err(format!("The tab {name} is not the one being read."))
        }
    })
    .await;
}

#[given(expr = "the description's tab {string} is chosen")]
#[when(expr = "the description's tab {string} is chosen")]
async fn the_descriptions_tab_is_chosen(world: &mut WebWorld, name: String) {
    description_tab(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab {name} could not be chosen: {failure}"));
}

// The toolbar ----------------------------------------------------------------------

#[then(
    regex = r#"^the toolbar's (first|second|third|fourth|fifth|sixth|seventh|eighth|ninth) tool is named "(.*)"$"#
)]
async fn the_toolbars_nth_tool_is_named(world: &mut WebWorld, place: String, name: String) {
    let at = PLACES
        .iter()
        .position(|each| *each == place)
        .expect("a place of the nine");
    let found = toolbar(world)
        .get_by_role(AriaRole::Button, None)
        .nth(i32::try_from(at).expect("a place of the nine"));
    let named = attribute_of(&found, "aria-label", "The tool").await;
    assert_eq!(
        named.as_deref(),
        Some(name.as_str()),
        "The {place} tool is named {named:?}."
    );
}

#[then(expr = "the tool {string} shows no words")]
async fn the_tool_shows_no_words(world: &mut WebWorld, name: String) {
    let said = words_of(&tool(world, &name), "The tool").await;
    assert_eq!(said, "", "The tool {name} shows {said:?}.");
}

#[then(expr = "the tool {string} is titled {string}")]
async fn the_tool_is_titled(world: &mut WebWorld, name: String, title: String) {
    let titled = attribute_of(&tool(world, &name), "title", "The tool").await;
    assert_eq!(
        titled.as_deref(),
        Some(title.as_str()),
        "The tool {name} is titled {titled:?}."
    );
}

#[then("the toolbar is above the description")]
async fn the_toolbar_is_above_the_description(world: &mut WebWorld) {
    let tools = box_of(&toolbar(world)).await;
    let typed = box_of(&description(world)).await;
    let (Some(tools), Some(typed)) = (tools, typed) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        tools.y + tools.height <= typed.y,
        "The toolbar is not above it."
    );
}

#[given(expr = "the tool {string} is pressed")]
#[when(expr = "the tool {string} is pressed")]
async fn the_tool_is_pressed(world: &mut WebWorld, name: String) {
    tool(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tool {name} could not be pressed: {failure}"));
}

#[then("every tool's name is in the test locale")]
async fn every_tools_name_is_in_the_test_locale(world: &mut WebWorld) {
    let mut names = Vec::new();
    for each in toolbar(world)
        .get_by_role(AriaRole::Button, None)
        .all()
        .await
        .unwrap_or_else(|failure| panic!("The tools could not be read: {failure}"))
    {
        names.push(
            attribute_of(&each, "aria-label", "A tool")
                .await
                .unwrap_or_default(),
        );
    }
    assert!(!names.is_empty(), "There are no tools.");
    for name in names {
        assert!(is_marked(&name), "{name} came from elsewhere.");
    }
}

#[then("the toolbar is no wider than the note panel")]
async fn the_toolbar_is_no_wider_than_the_note_panel(world: &mut WebWorld) {
    let tools = box_of(&toolbar(world)).await;
    let panel = box_of(&panel_of(world)).await;
    let (Some(tools), Some(panel)) = (tools, panel) else {
        panic!("One of them is not drawn.");
    };
    assert!(
        tools.x + tools.width <= panel.x + panel.width,
        "The toolbar is {} pixels wide.",
        tools.width
    );
}

#[then(expr = "the tool {string} is at least {int} pixels tall")]
async fn the_tool_is_at_least_pixels_tall(world: &mut WebWorld, name: String, height: u32) {
    let found = box_of(&tool(world, &name))
        .await
        .unwrap_or_else(|| panic!("It is not drawn."));
    assert!(
        found.height >= f64::from(height),
        "It is {} tall.",
        found.height
    );
}

// Preview ----------------------------------------------------------------------------

#[then(expr = "the preview's heading is {string}")]
async fn the_previews_heading_is(world: &mut WebWorld, heading: String) {
    let said = words_of(&preview(world).locator("h2"), "The preview's heading").await;
    assert_eq!(said, heading, "The preview is headed {said:?}.");
}

#[then(expr = "the preview draws {string} bold")]
async fn the_preview_draws_bold(world: &mut WebWorld, words: String) {
    let bold = preview(world)
        .locator(".note-text strong")
        .all_inner_texts()
        .await
        .unwrap_or_else(|failure| panic!("The preview could not be read: {failure}"));
    assert_eq!(bold, [words], "The preview draws {bold:?} bold.");
}

#[then(expr = "the preview says {string}")]
async fn the_preview_says(world: &mut WebWorld, said: String) {
    let shown = words_of(&preview(world).locator(".note-text"), "The preview").await;
    assert_eq!(shown, said, "The preview says {shown:?}.");
}

#[then(expr = "the preview's link {string} is marked as not vouched for")]
async fn the_previews_link_is_marked_as_not_vouched_for(world: &mut WebWorld, words: String) {
    let rel = attribute_of(
        &preview(world)
            .locator(".note-text")
            .get_by_role(AriaRole::Link, Some(exact_role(&words))),
        "rel",
        "The link",
    )
    .await
    .unwrap_or_default();
    let rel: Vec<&str> = rel.split_whitespace().collect();
    assert!(rel.contains(&"nofollow"), "It is marked {}.", rel.join(" "));
    assert!(rel.contains(&"ugc"), "It is marked {}.", rel.join(" "));
}

#[then("the preview has no heading")]
async fn the_preview_has_no_heading(world: &mut WebWorld) {
    on_the_page(&preview(world), "The preview").await;
    let headings = count_of(&preview(world).locator("h2")).await;
    assert_eq!(headings, 0, "The preview has {headings} headings.");
}

#[then("the preview shows no description")]
async fn the_preview_shows_no_description(world: &mut WebWorld) {
    on_the_page(&preview(world), "The preview").await;
    let shown = count_of(&preview(world).locator(".note-text")).await;
    assert_eq!(shown, 0, "The preview shows a description.");
}

#[then("the preview says nothing")]
async fn the_preview_says_nothing(world: &mut WebWorld) {
    on_the_page(&preview(world), "The preview").await;
    let said = words_of(&preview(world), "The preview").await;
    assert_eq!(said, "", "The preview says {said:?}.");
}

// The panel ----------------------------------------------------------------------

#[then(expr = "the note panel is headed {string}")]
async fn the_note_panel_is_headed(world: &mut WebWorld, heading: String) {
    let said = panel_of(world).locator(".note-panel-heading");
    drawn(&said, "The note panel's heading").await;
    let words = words_of(&said, "The note panel's heading").await;
    assert_eq!(words, heading, "The note panel is headed {words:?}.");
}

#[then(expr = "the note panel's first button is {string}")]
async fn the_note_panels_first_button_is(world: &mut WebWorld, words: String) {
    // Once the note it edits is in hand: until then it offers Cancel alone.
    drawn(
        &world
            .page()
            .locator(r#"form.note-panel[aria-busy="false"]"#),
        "The settled note panel",
    )
    .await;
    let first = panel_of(world)
        .locator(".note-panel-buttons button")
        .first();
    let said = words_of(&first, "The first button").await;
    assert_eq!(said, words, "The note panel's first button is {said:?}.");
}

#[then(regex = r"^the note panel is (not )?shown$")]
async fn the_note_panel_is_shown(world: &mut WebWorld, not: String) {
    let state = if not.is_empty() {
        WaitForState::Visible
    } else {
        WaitForState::Detached
    };
    panel_of(world)
        .wait_for(WaitForOptions::builder().state(state).build())
        .await
        .unwrap_or_else(|failure| panic!("The note panel is {not}shown: {failure}"));
}

#[then("every word in the note panel is in the test locale")]
async fn every_word_in_the_note_panel_is_in_the_test_locale(world: &mut WebWorld) {
    drawn(&panel_of(world), "The note panel").await;
    let stray = unmarked_within(world, "form.note-panel", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the panel came from elsewhere: {stray:?}"
    );
}

#[then("the note panel is no wider than the window")]
async fn the_note_panel_is_no_wider_than_the_window(world: &mut WebWorld) {
    let panel = box_of(&panel_of(world)).await;
    let window = world.page().viewport_size();
    let (Some(panel), Some(window)) = (panel, window) else {
        panic!("It is not drawn.");
    };
    assert!(
        panel.x + panel.width <= f64::from(window.width),
        "It ends {} pixels across.",
        panel.x + panel.width
    );
}

fn refusal(world: &WebWorld) -> Locator {
    panel_of(world).locator(".dialog-problems [data-refused]")
}

#[then(expr = "the note panel is refused with {string}")]
async fn the_note_panel_is_refused_with(world: &mut WebWorld, code: String) {
    let said = refusal(world);
    drawn(&said, "What the note panel says above its fields").await;
    let refused = attribute_of(&said, "data-refused", "The refusal").await;
    assert_eq!(
        refused.as_deref(),
        Some(code.as_str()),
        "The note panel is refused with {refused:?}."
    );
}

// In English, as the panel says it above the fields: the words a reader is told, which a code with
// none of its own would leave as the panel's words for anything at all.
#[then(expr = "the note panel is refused in the words for {string}")]
async fn the_note_panel_is_refused_in_the_words_for(world: &mut WebWorld, key: String) {
    let words = words_for(&key);
    let said = refusal(world);
    drawn(&said, "What the note panel says above its fields").await;
    let refused = words_of(&said, "The refusal").await;
    assert_eq!(
        refused, words,
        "The note panel is refused with {refused:?}."
    );
}

/// Waits for the panel to say what it refused, so that what it never offers is not taken to be
/// missing only because the panel has not yet been told.
///
/// # Panics
///
/// Where it says nothing before Playwright stops waiting.
async fn told(world: &WebWorld) {
    drawn(
        &panel_of(world).locator(".dialog-problems"),
        "What the note panel says above its fields",
    )
    .await;
}

#[then(expr = "the note panel does not offer {string}")]
async fn the_note_panel_does_not_offer(world: &mut WebWorld, words: String) {
    told(world).await;
    let offered =
        count_of(&panel_of(world).get_by_role(AriaRole::Button, Some(exact_role(&words)))).await;
    assert_eq!(offered, 0, "The note panel offers {words}.");
}

#[then(expr = "the note panel does not offer the field {string}")]
async fn the_note_panel_does_not_offer_the_field(world: &mut WebWorld, label: String) {
    told(world).await;
    let offered = count_of(&panel_of(world).get_by_label(&label, true)).await;
    assert_eq!(offered, 0, "The note panel offers the field {label}.");
}

// What is kept ---------------------------------------------------------------------

#[then(expr = "the manager note {string} of {string} says {int} letters of two bytes each")]
async fn the_manager_note_of_says_letters_of_two_bytes_each(
    world: &mut WebWorld,
    title: String,
    name: String,
    length: usize,
) {
    let world = &*world;
    let expected = TWO_BYTES.repeat(length);
    eventually(world, || async {
        let notes = notes_of(world, &name).await;
        let Some(note) = notes
            .iter()
            .find(|each| each.title == title && !each.deleted)
        else {
            return Err(format!("{name} has no note {title}."));
        };
        if note.description.as_deref() == Some(expected.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "The note {title} says {} characters.",
                note.description
                    .as_deref()
                    .map_or(0, |said| said.chars().count())
            ))
        }
    })
    .await;
}
