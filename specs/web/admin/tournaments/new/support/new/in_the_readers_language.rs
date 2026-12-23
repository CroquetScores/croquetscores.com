//! The steps of `new.feature`, in `admin/tournaments/new/new.steps.rs`: the form in the reader's
//! language.

use crate::support::browsing::page_reads::said;
use crate::support::locales::marks::unmarked_within;
use crate::support::on_pages::modal_dialog::dialog_of;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};

use super::{FORMS, drawn, eventually};

// What was typed is in the fields rather than among the form's words, and is not read for marks.
// Asked again for a while, as the rest of the form is, since the lists fill a moment after the
// form is drawn.
#[then("every word in the form is in the test locale")]
async fn every_word_in_the_form_is_in_the_test_locale(world: &mut WebWorld) {
    eventually(world, || async {
        let stray = unmarked_within(world, "section.dialog", &[]).await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!("Words in the form came from elsewhere: {stray:?}."))
        }
    })
    .await;
}

// Sent by its one button, found by what it is rather than by its words, which are in whatever
// language the page is in.
#[given("the form is sent as it is")]
#[when("the form is sent as it is")]
async fn the_form_is_sent_as_it_is(world: &mut WebWorld) {
    drawn(world).await;
    world
        .page()
        .locator(r#"form.dialog-form button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The form could not be sent: {failure}"));
}

// Something said beside a field, which is where the form says what it refused.
#[then("the form says what it refused")]
async fn the_form_says_what_it_refused(world: &mut WebWorld) {
    world
        .page()
        .locator("form.dialog-form .field-message")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The form says nothing it refused: {failure}"));
}

// By the list's own id rather than by its label, which is in the language the page is in, and a
// scenario about order may be read in any of them.
#[then(expr = "the country {string} is offered before the country {string}")]
async fn the_country_is_offered_before_the_country(
    world: &mut WebWorld,
    one: String,
    other: String,
) {
    eventually(world, || async {
        let countries = said(
            world
                .page()
                .locator("#field-country option")
                .all_text_contents()
                .await,
        )?;
        let Some(first) = countries.iter().position(|each| *each == one) else {
            return Err(format!("{one} is not offered."));
        };
        let Some(second) = countries.iter().position(|each| *each == other) else {
            return Err(format!("{other} is not offered."));
        };
        if first < second {
            Ok(())
        } else {
            Err(format!(
                "{one} is offered {}th and {other} {}th.",
                first + 1,
                second + 1
            ))
        }
    })
    .await;
}

// The name, found by its id and not its label, which is in whatever language the page is in.
#[given(expr = "{string} is typed as the name in the form")]
async fn is_typed_as_the_name_in_the_form(world: &mut WebWorld, words: String) {
    drawn(world).await;
    world
        .page()
        .locator(format!("{FORMS} #field-name"))
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed in: {failure}"));
}

// The dialog that asks whether a tournament named like a test is to be saved here
// (`new.feature`).
#[then(expr = "the modal dialog links to {string}")]
async fn the_modal_dialog_links_to(world: &mut WebWorld, address: String) {
    let link = world.page().locator("dialog[open] a").first();
    link.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The modal dialog has no link: {failure}"));
    let leads_to = link
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"));
    assert_eq!(
        leads_to.as_deref(),
        Some(address.as_str()),
        "The modal dialog links to {leads_to:?}."
    );
}

// Not the shared step of the same kind, which waits for a tab to settle and this page has none.
#[then("every word in the question about a test is in the test locale")]
async fn every_word_in_the_question_about_a_test_is_in_the_test_locale(world: &mut WebWorld) {
    dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No dialog is open: {failure}"));
    // The try website's address is an address and nobody's language.
    let stray = unmarked_within(world, "dialog[open]", &["a"]).await;
    assert!(
        stray.is_empty(),
        "Words in the question came from elsewhere: {stray:?}."
    );
}

#[then("the modal dialog's link opens in another tab")]
async fn the_modal_dialogs_link_opens_in_another_tab(world: &mut WebWorld) {
    let link = world.page().locator("dialog[open] a").first();
    link.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The modal dialog has no link: {failure}"));
    let target = link
        .get_attribute("target")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"));
    assert_eq!(
        target.as_deref(),
        Some("_blank"),
        "The link opens in {target:?}."
    );
    let rel = link
        .get_attribute("rel")
        .await
        .unwrap_or_else(|failure| panic!("The link could not be read: {failure}"))
        .unwrap_or_default();
    assert!(
        rel.contains("noopener"),
        "The link is related as {rel:?}, without noopener."
    );
}
