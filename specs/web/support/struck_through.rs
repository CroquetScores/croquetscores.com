//! Whether something on a page is drawn struck through, as the page's own scripting would see it.
//! Here rather than in any one page's steps, because every page that strikes through a withdrawn
//! player or their games is held to it the same way. The TypeScript harness's was
//! `specs/web/support/struckThrough.ts`.
use playwright_rs::Locator;

// The lines `found` is drawn with, as "line-through underline", or "none".
async fn decoration_lines_of(found: &Locator) -> String {
    found
        .evaluate::<String, ()>(
            "(element) => getComputedStyle(element).textDecorationLine",
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("How it is drawn could not be read: {failure}"))
}

/// Whether `found` is drawn with a line through it.
///
/// # Panics
///
/// Where it is not on the page.
pub async fn is_struck_through(found: &Locator) -> bool {
    decoration_lines_of(found).await.contains("line-through")
}

/// Whether `found` is drawn underlined, as a link is.
///
/// # Panics
///
/// Where it is not on the page.
pub async fn is_underlined(found: &Locator) -> bool {
    decoration_lines_of(found).await.contains("underline")
}

/// Whether a player's meta-data, which is a box of its own that a line of text decoration does
/// not run through, is drawn with a line across it instead.
///
/// # Panics
///
/// Where it is not on the page.
pub async fn is_meta_data_struck_through(found: &Locator) -> bool {
    found
        .first()
        .evaluate::<bool, ()>(
            r#"(element) => {
              const style = getComputedStyle(element, "::after");
              return style.content !== "none" && parseFloat(style.borderTopWidth) > 0;
            }"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("How it is drawn could not be read: {failure}"))
}
