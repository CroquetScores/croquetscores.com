//! Every word of the bars a page is drawn with, read for the marks the test locale puts on them:
//! the header, the footer, the section bar and the rest are the site's own, so one reader of them
//! is one answer for every page. The TypeScript harness's was `specs/web/support/localeBars.ts`.
use cucumber::then;

use super::languages::unmarked;
use super::marks::{announced_as, is_marked, left_to_fill, unmarked_within};
use super::world::WebWorld;

// The site's name is not a word of the reader's language, so it is left out of what is read for
// marks, and neither is the source of the script that opens the search, which is text in the page
// and no word a reader sees; the account menu inside the header has its own scenarios
// (`account_menu.feature`).
#[then("every word in the header is in the test locale")]
async fn every_word_in_the_header_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(
        world,
        "header.site-bar",
        &[".site-name", ".site-tournament", "script"],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words in the header came from elsewhere: {stray:?}"
    );
}

// Each language in the list is named in its own language, which is the point of the list, so
// those names are left out with the site's. So is the version, which is a number and in no
// language. The copyright line is one phrase with the owner's name in it made a link, so its text
// is in three pieces, none of them marked at both ends: it is read whole instead, as the reader
// reads it.
#[then("every word in the footer is in the test locale")]
async fn every_word_in_the_footer_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(
        world,
        "footer.site-footer",
        &["#language-choice option", ".site-version", ".copyright"],
    )
    .await;
    assert!(
        stray.is_empty(),
        "Words in the footer came from elsewhere: {stray:?}"
    );
    let copyright = world
        .page()
        .locator("footer.site-footer .copyright")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The copyright could not be read: {failure}"));
    let copyright = copyright.trim();
    assert!(
        is_marked(copyright) && !left_to_fill(copyright),
        "The copyright says {copyright}."
    );
}

#[then("every word in the try website's banner is in the test locale")]
async fn every_word_in_the_try_websites_banner_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, ".try-banner", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the banner came from elsewhere: {stray:?}"
    );
}

#[then("every word in the theme choice is in the test locale")]
async fn every_word_in_the_theme_choice_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "footer form.theme", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the theme choice came from elsewhere: {stray:?}"
    );
}

#[then("the section bar is named in the test locale")]
async fn the_section_bar_is_named_in_the_test_locale(world: &mut WebWorld) {
    // Waited for, since the admin draws its bars once it knows what is in them, and a public
    // page's is there from the start.
    world
        .page()
        .locator("nav.site-sections")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("There is no section bar: {failure}"));
    let named = announced_as(world, "nav.site-sections").await;
    let named = named.unwrap_or_else(|| panic!("The section bar is not named."));
    assert!(is_marked(&named), "The section bar is named {named:?}.");
}

// The link most pages carry back to the home page, which names the site as the plea does, and
// takes the name the same way.
#[then(regex = r#"^the plea names the site "([^"]*)"$"#)]
async fn the_plea_names_the_site(world: &mut WebWorld, site_name: String) {
    let plea = unmarked(
        &world
            .page()
            .locator("footer .site-footer-bar p")
            .first()
            .inner_text()
            .await
            .unwrap_or_else(|failure| panic!("The plea could not be read: {failure}")),
    );
    assert!(plea.contains(&site_name), "The plea says {plea:?}.");
}

#[then("the offer to register with Google is in the test locale")]
async fn the_offer_to_register_with_google_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, ".dialog-alternative", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the offer came from elsewhere: {stray:?}"
    );
}

#[then("the offer to sign in with Google is in the test locale")]
async fn the_offer_to_sign_in_with_google_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, ".dialog-alternative", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the offer came from elsewhere: {stray:?}"
    );
}
