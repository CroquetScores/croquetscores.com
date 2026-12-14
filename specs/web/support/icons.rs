//! What a button is drawn as. The TypeScript harness's was `specs/web/support/icons.ts`.
use playwright_rs::Locator;

/// That `button` is drawn as a trash can and nothing else: the picture is there, and no words
/// beside it, since the button names itself to a reader who cannot see it.
///
/// # Panics
///
/// Where it is drawn otherwise, or the page cannot be asked.
pub async fn assert_drawn_as_trash_can(button: &Locator) {
    assert_eq!(
        button
            .locator(".icon-trash-can")
            .count()
            .await
            .expect("the pictures counted"),
        1
    );
    assert_eq!(
        button
            .inner_text()
            .await
            .expect("the button's words read")
            .trim(),
        ""
    );
}
