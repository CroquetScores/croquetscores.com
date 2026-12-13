//! A tournament's Notes tab (`notes_tab.feature`): its list of notes, and what each row offers.
//! The note panel it shows in place of its list is `note_panel.steps.rs`'s. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/view/tabs/notes/notes-tab.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::admin_home_tournaments::exactly;
use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::read;
use crate::support::icons::assert_drawn_as_trash_can;
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{Tab, eventually, open_tab, tab_panel};
use crate::support::world::WebWorld;

fn rows(world: &WebWorld) -> Locator {
    tab_panel(world).locator(".listed-item")
}

// The words exactly, rather than any row whose title holds them: "Lunch" is in "Lunch is at
// noon".
fn row_of(world: &WebWorld, title: &str) -> Locator {
    rows(world).filter(
        FilterOptions::default().has(
            world
                .page()
                .locator(format!(".listed-name >> {}", exactly(title))),
        ),
    )
}

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "The tab could not be read")
}

#[given(regex = r#"^the notes of "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the notes of "([^"]*)" are open(?:ed)?$"#)]
async fn the_notes_of_are_open(world: &mut WebWorld, name: String) {
    open_tab(world, &name, Tab::Notes).await;
}

#[then(expr = "the note {string} is listed")]
async fn the_note_is_listed(world: &mut WebWorld, title: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = count_of(&row_of(world, &title)).await?;
        if listed == 1 {
            Ok(())
        } else {
            Err(format!("The note {title} is listed {listed} times."))
        }
    })
    .await;
}

#[then(expr = "the note {string} is not listed")]
async fn the_note_is_not_listed(world: &mut WebWorld, title: String) {
    let world = &*world;
    eventually(world, || async {
        let listed = count_of(&row_of(world, &title)).await?;
        if listed == 0 {
            Ok(())
        } else {
            Err(format!("The note {title} is listed {listed} times."))
        }
    })
    .await;
}

#[then(expr = "the first note listed is {string}")]
async fn the_first_note_listed_is(world: &mut WebWorld, title: String) {
    let world = &*world;
    eventually(world, || async {
        let first = read(
            rows(world)
                .first()
                .locator(".listed-name")
                .inner_text()
                .await,
            "The first note could not be read",
        )?;
        if first.trim() == title {
            Ok(())
        } else {
            Err(format!("The first note listed is {first:?}."))
        }
    })
    .await;
}

// The page beneath is inert while a dialog is open, so the title is pressed with the page as it
// is.
#[given(expr = "the title of the note {string} is pressed")]
#[when(expr = "the title of the note {string} is pressed")]
async fn the_title_of_the_note_is_pressed(world: &mut WebWorld, title: String) {
    row_of(world, &title)
        .locator(".listed-name")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The title of {title} could not be pressed: {failure}"));
}

#[given(regex = r#"^(Edit|Delete) is pressed for the note "(.*)"$"#)]
#[when(regex = r#"^(Edit|Delete) is pressed for the note "(.*)"$"#)]
async fn is_pressed_for_the_note(world: &mut WebWorld, option: String, title: String) {
    row_of(world, &title)
        .locator(format!(
            r#"button[data-action="{}"]"#,
            option.to_lowercase()
        ))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} for {title} could not be pressed: {failure}"));
}

#[then(expr = "the note {string} offers Edit before Delete")]
async fn the_note_offers_edit_before_delete(world: &mut WebWorld, title: String) {
    let mut offered = Vec::new();
    for button in row_of(world, &title)
        .locator(".listed-options button")
        .all()
        .await
        .unwrap_or_else(|failure| panic!("The note {title} could not be read: {failure}"))
    {
        offered.push(
            button
                .get_attribute("data-action")
                .await
                .unwrap_or_else(|failure| panic!("A button could not be read: {failure}")),
        );
    }
    assert_eq!(
        offered,
        [Some("edit".to_owned()), Some("delete".to_owned())],
        "The note {title} offers {offered:?}."
    );
}

fn button_for(world: &WebWorld, title: &str, action: &str) -> Locator {
    row_of(world, title).locator(format!(r#"button[data-action="{action}"]"#))
}

#[then(expr = "Edit for the note {string} is a pencil")]
async fn edit_for_the_note_is_a_pencil(world: &mut WebWorld, title: String) {
    let edit = button_for(world, &title, "edit");
    let pencils = edit
        .locator(".icon-pencil")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("Edit for {title} could not be read: {failure}"));
    assert_eq!(
        pencils, 1,
        "Edit for {title} is drawn with {pencils} pencils."
    );
    let words = edit
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("Edit for {title} could not be read: {failure}"));
    assert_eq!(words.trim(), "", "Edit for {title} says {words:?}.");
}

#[then(expr = "Delete for the note {string} is a trash can")]
async fn delete_for_the_note_is_a_trash_can(world: &mut WebWorld, title: String) {
    assert_drawn_as_trash_can(&button_for(world, &title, "delete")).await;
}

#[then(expr = "Edit for the note {string} is named by its label")]
async fn edit_for_the_note_is_named_by_its_label(world: &mut WebWorld, title: String) {
    let label = button_for(world, &title, "edit")
        .get_attribute("aria-label")
        .await
        .unwrap_or_else(|failure| panic!("Edit for {title} could not be read: {failure}"));
    assert!(
        label.is_some_and(|label| !label.is_empty()),
        "Edit for {title} has no label."
    );
}

#[then("every word in the tab but the notes' titles is in the test locale")]
async fn every_word_in_the_tab_but_the_notes_titles(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&rows(world)).await? > 0 {
            Ok(())
        } else {
            Err("No note is listed.".to_owned())
        }
    })
    .await;
    let stray = unmarked_within(world, "#tab-panel section", &[".listed-name"]).await;
    assert!(
        stray.is_empty(),
        "Words in the tab came from elsewhere: {stray:?}"
    );
}

// Once the list is back: nothing above it saying a refusal, where something was said before.
#[then("nothing is said above the list of notes")]
async fn nothing_is_said_above_the_list_of_notes(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if count_of(&tab_panel(world).locator(".notes-tab .listed")).await? != 1 {
            return Err("The list is not back.".to_owned());
        }
        let refused = count_of(&tab_panel(world).locator(".listed-refused")).await?;
        if refused == 0 {
            Ok(())
        } else {
            Err("Something is said above the list.".to_owned())
        }
    })
    .await;
}
