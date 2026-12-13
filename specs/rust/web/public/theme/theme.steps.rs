//! Choosing between the light and the dark theme, in a real browser. The TypeScript steps are
//! `specs/web/public/theme/theme.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::protocol::{
    BoundingBox, ColorScheme, Cookie, EmulateMediaOptions, FulfillOptions,
};

use crate::support::world::{ColourScheme, WebWorld};

/// What each theme actually looks like, so that "the page is dark" is a claim about what was
/// painted rather than about an attribute that is supposed to cause it.
fn surface_of(theme: &str) -> Option<&'static str> {
    match theme {
        "light" => Some("rgb(230, 242, 230)"),
        "dark" => Some("rgb(16, 20, 15)"),
        _ => None,
    }
}

fn theme_button(label: &str) -> String {
    format!(r#"footer form.theme button:text-is("{label}")"#)
}

#[given(expr = "a machine that prefers {word}")]
async fn a_machine_that_prefers(world: &mut WebWorld, scheme: String) {
    let (kept, asked) = match scheme.as_str() {
        "light" => (ColourScheme::Light, ColorScheme::Light),
        "dark" => (ColourScheme::Dark, ColorScheme::Dark),
        _ => panic!("Unknown preference {scheme}."),
    };
    world.colour_scheme = Some(kept);
    world
        .page()
        .emulate_media(EmulateMediaOptions::builder().color_scheme(asked).build())
        .await
        .unwrap_or_else(|failure| panic!("The browser could not be told its colours: {failure}"));
}

#[given(expr = "the theme {string} is chosen")]
#[when(expr = "the theme {string} is chosen")]
async fn the_theme_is_chosen(world: &mut WebWorld, label: String) {
    let page = world.page();
    page.locator(theme_button(&label))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The theme {label} could not be chosen: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

#[when("a page that is not there is opened")]
async fn a_page_that_is_not_there_is_opened(world: &mut WebWorld) {
    world
        .page()
        .goto(&format!("{}/no-such-page", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The page would not open: {failure}"));
}

#[then(expr = "the page is {word}")]
async fn the_page_is(world: &mut WebWorld, theme: String) {
    let wanted =
        surface_of(&theme).unwrap_or_else(|| panic!("There is no {theme} theme to check against."));
    let painted: String = world
        .page()
        .evaluate(
            "() => getComputedStyle(document.body).backgroundColor",
            None::<&()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(painted, wanted, "Expected the {theme} surface.");
}

#[then(expr = "the theme {string} is the one in force")]
async fn the_theme_is_the_one_in_force(world: &mut WebWorld, label: String) {
    let current = world
        .page()
        .locator(theme_button(&label))
        .get_attribute("aria-current")
        .await
        .unwrap_or_else(|failure| panic!("The theme {label} could not be read: {failure}"));
    assert_eq!(
        current.as_deref(),
        Some("true"),
        "Expected {label} to be shown as the theme in force."
    );
}

async fn theme_cookie(world: &WebWorld) -> Cookie {
    world
        .context()
        .cookies(None)
        .await
        .unwrap_or_else(|failure| panic!("The cookies could not be read: {failure}"))
        .into_iter()
        .find(|candidate| candidate.name == "theme")
        .expect("No theme cookie was set.")
}

#[then("the choice is kept in a cookie marked Secure")]
async fn the_choice_is_kept_in_a_cookie_marked_secure(world: &mut WebWorld) {
    assert!(theme_cookie(world).await.secure);
}

#[then("the choice is kept in a cookie marked HttpOnly")]
async fn the_choice_is_kept_in_a_cookie_marked_http_only(world: &mut WebWorld) {
    assert!(theme_cookie(world).await.http_only);
}

async fn measure(world: &WebWorld, label: &str) -> BoundingBox {
    world
        .page()
        .locator(theme_button(label))
        .bounding_box()
        .await
        .unwrap_or_else(|failure| {
            panic!("The theme button {label} could not be measured: {failure}")
        })
        .unwrap_or_else(|| panic!("The theme button {label} has no box to measure."))
}

#[then(expr = "the theme button {string} is at least {int} pixels tall")]
async fn the_theme_button_is_at_least_pixels_tall(
    world: &mut WebWorld,
    label: String,
    pixels: u32,
) {
    let drawn = measure(world, &label).await;
    assert!(
        drawn.height >= f64::from(pixels),
        "The theme button {label} is {} pixels tall, and wanted {pixels}.",
        drawn.height.round()
    );
}

#[then(expr = "the theme button {string} is at least {int} pixels wide")]
async fn the_theme_button_is_at_least_pixels_wide(
    world: &mut WebWorld,
    label: String,
    pixels: u32,
) {
    let drawn = measure(world, &label).await;
    assert!(
        drawn.width >= f64::from(pixels),
        "The theme button {label} is {} pixels wide, and wanted {pixels}.",
        drawn.width.round()
    );
}

/// Served into the browser by the scenario rather than by a second server: the address is made
/// up, and the browser treats it as the separate site it names.
const ELSEWHERE: &str = "http://elsewhere.example/";

#[given(expr = "a page on another site with a button that posts {string} here")]
async fn a_page_on_another_site_with_a_button_that_posts_here(world: &mut WebWorld, theme: String) {
    let target = format!("{}/theme", world.base_url);
    let body = format!(
        r#"<!doctype html>
<title>Something else entirely</title>
<form method="post" action="{target}">
  <input type="hidden" name="theme" value="{theme}" />
  <input type="hidden" name="return" value="/" />
  <button type="submit">Claim your prize</button>
</form>"#
    );
    world
        .page()
        .route(ELSEWHERE, move |route| {
            let body = body.clone();
            async move {
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .content_type("text/html")
                            .body_string(body)
                            .build(),
                    )
                    .await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
    world.elsewhere = Some(ELSEWHERE.to_owned());
}

#[when("the reader presses the button on that page")]
async fn the_reader_presses_the_button_on_that_page(world: &mut WebWorld) {
    let elsewhere = world
        .elsewhere
        .clone()
        .expect("There is no page on another site.");
    let page = world.page();
    page.goto(&elsewhere, None)
        .await
        .unwrap_or_else(|failure| panic!("The page elsewhere would not open: {failure}"));
    page.locator("button")
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The button could not be pressed: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}
