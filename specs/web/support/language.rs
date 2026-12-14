//! What a scenario says about the language a page is in, and how the test locale is read: every
//! phrase marked, so that an unmarked word is one that did not come from a catalogue. The
//! TypeScript harness's was `specs/web/support/language.ts`.
use cucumber::{given, then};

use super::headers::telling;
use super::marks::unmarked_within;
use super::world::WebWorld;

// What the browser says its reader reads, on every request from here on. The browser's own is
// replaced rather than added to, so the scenario says all of it.
#[given(expr = "a browser that asks for {string}")]
async fn a_browser_that_asks_for(world: &mut WebWorld, asked: String) {
    // The browser's own is replaced. A scenario that only reads pages has no browser to tell, and
    // tells its requests instead.
    telling(world, "accept-language", &asked).await;
}

// What the page says it is in, which is what a screen reader and a browser offering to translate
// go by.
#[then(expr = "the page is in {string}")]
async fn the_page_is_in(world: &mut WebWorld, tag: String) {
    let lang: String = world
        .page()
        .evaluate::<(), String>("document.documentElement.lang", None)
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked its language: {failure}"));
    assert_eq!(lang, tag);
}

#[then("every word in the page's content is in the test locale")]
async fn every_word_in_the_pages_content_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "main", &[]).await;
    assert!(
        stray.is_empty(),
        "These words did not come from a catalogue: {stray:?}"
    );
}
