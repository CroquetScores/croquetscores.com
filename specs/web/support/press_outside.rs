//! A press of the page itself, and of nothing on it. The TypeScript harness's was
//! `specs/web/support/pressOutside.ts`.
use super::world::WebWorld;

/// Presses the corner of the window, two pixels in: a place no menu's panel reaches and where a
/// page has no link, so that the press is the press of "the page" and not of anything on it.
///
/// # Panics
///
/// Where the page has no viewport, or the press cannot be made.
pub async fn press_outside(world: &WebWorld) {
    let size = world
        .page()
        .viewport_size()
        .expect("The page has no viewport.");
    world
        .page()
        .mouse()
        .click(
            f64::from(size.width) - 2.0,
            f64::from(size.height) - 2.0,
            None,
        )
        .await
        .expect("the page pressed");
}
