//! What the steps that read the red asterisk marking something new share, whichever page it is
//! on: the notes' (`notes.feature`) and the commentaries' (`commentaries.feature`). The TypeScript
//! harness's was `specs/web/support/newMarks.ts`.
use playwright_rs::Locator;

use super::world::WebWorld;

// What reads a mark for what it is reads the page's own idea of red: an element coloured with the
// palette's --danger, put on the page and asked its colour, so that the step does not have to
// know the palette.
/// The colour the page draws its --danger in.
///
/// # Panics
///
/// Where the page cannot be asked.
pub async fn danger_on(world: &WebWorld) -> String {
    world
        .page()
        .evaluate::<(), String>(
            r#"(() => {
              const probe = document.createElement("span");
              probe.style.color = "var(--danger)";
              document.body.append(probe);
              const colour = getComputedStyle(probe).color;
              probe.remove();
              return colour;
            })()"#,
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be asked its red: {failure}"))
}

/// The colour `mark` is drawn in.
///
/// # Panics
///
/// Where the mark is not on the page.
pub async fn colour_of(mark: &Locator) -> String {
    mark.evaluate::<String, ()>("(element) => getComputedStyle(element).color", None)
        .await
        .unwrap_or_else(|failure| panic!("The mark's colour could not be read: {failure}"))
}
