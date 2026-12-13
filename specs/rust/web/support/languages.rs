//! The test locale, as a reader of a page sees it: English with every phrase marked where it
//! begins and ends (the site makes it, where it has the test control). The marks are written here
//! again rather than read from the site, since a site that changed them should fail these
//! scenarios and not follow them. The TypeScript harness's is `specs/web/support/languages.ts`.

/// The test locale's tag.
pub const TEST_LOCALE_TAG: &str = "en-XA";

/// How the test locale marks the beginning of every phrase.
pub const OPENS: &str = "⟦";

/// How the test locale marks the end of every phrase.
pub const CLOSES: &str = "⟧";

/// `text` with the test locale's marks taken off, where it has them.
pub fn unmarked(text: &str) -> String {
    text.replace(OPENS, "").replace(CLOSES, "")
}
