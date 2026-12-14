//! Where one thing on a page is drawn against another: on one line, beside it or on a row beneath
//! it. Here rather than in any one page's steps, because every view that shows a player is held
//! to the same rules. A pixel either way is a rounding, not a place. The TypeScript harness's was
//! `specs/web/support/placed.ts`.
use playwright_rs::Locator;
use playwright_rs::protocol::BoundingBox;

async fn box_of(found: &Locator, what: &str) -> BoundingBox {
    found
        .first()
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be found: {failure}"))
        .unwrap_or_else(|| panic!("{what} is not on the page."))
}

/// Asserts that `found` is drawn on one line, which a thing broken in two is not.
///
/// # Panics
///
/// Where it is drawn on more lines than one, or is not on the page.
pub async fn assert_on_one_line(found: &Locator, what: &str) {
    let lines: u32 = found
        .first()
        .evaluate::<u32, ()>("(element) => element.getClientRects().length", None)
        .await
        .unwrap_or_else(|failure| panic!("{what} could not be read: {failure}"));
    assert_eq!(lines, 1, "{what} is drawn on {lines} lines.");
}

/// Asserts that `lower` starts at or beyond where `upper` ends, down the page.
///
/// # Panics
///
/// Where it starts higher, or either is not on the page.
pub async fn assert_below(lower: &Locator, upper: &Locator, what: &str) {
    let under = box_of(lower, what).await;
    let above = box_of(upper, "The name").await;
    assert!(
        under.y >= above.y + above.height - 1.0,
        "{what} starts {}, and the name ends {}.",
        under.y,
        above.y + above.height
    );
}

/// Asserts that `beside` starts before where `name` ends, down the page: on its row.
///
/// # Panics
///
/// Where it starts lower, or either is not on the page.
pub async fn assert_beside(beside: &Locator, name: &Locator, what: &str) {
    let found = box_of(beside, what).await;
    let named = box_of(name, "The name").await;
    assert!(
        found.y < named.y + named.height - 1.0,
        "{what} starts {}, and the name ends {}.",
        found.y,
        named.y + named.height
    );
}

/// Asserts that `first` starts higher up the page than `second`, so is read before it.
///
/// # Panics
///
/// Where it does not, or either is not on the page.
pub async fn assert_above(first: &Locator, second: &Locator, what: &str) {
    let above = box_of(first, what).await;
    let below = box_of(second, "What it is above").await;
    assert!(
        above.y < below.y,
        "{what} starts {}, and what it is above starts {}.",
        above.y,
        below.y
    );
}
