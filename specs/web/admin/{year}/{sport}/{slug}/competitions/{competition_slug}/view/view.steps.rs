//! A competition's page, opened at its address beneath its tournament's. Its tabs are laid out and
//! chosen as the tournament's page's are, so the steps that read them are that page's (`view.steps.rs`
//! beneath the tournament).
//!
//! The page is taken as open once it has drawn its heading: the competition's name, or what it
//! says in its place where the reader cannot see it. The TypeScript was
//! `specs/web/admin/{year}/{sport}/{slug}/competitions/{competition-slug}/view/view.steps.ts`.
use cucumber::{given, when};
use url::Url;

use crate::support::kept::kept_of;
use crate::support::world::WebWorld;

/// Whether the page is one of the admin's, and not the sign in page the reader was sent to
/// first, where there is no heading of the admin's to wait for and which is what the scenario
/// looks at.
pub fn in_the_admin(world: &WebWorld) -> bool {
    Url::parse(&world.page().url()).is_ok_and(|url| url.path().starts_with("/admin/"))
}

/// Waits for the admin's page to draw its heading, unless the reader was sent to sign in first.
///
/// # Panics
///
/// Where the admin's page draws no heading before Playwright stops waiting.
pub async fn headed(world: &WebWorld) {
    if !in_the_admin(world) {
        return;
    }
    world
        .page()
        .locator("main h1")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page drew no heading: {failure}"));
}

// Given and When alike: the features say it both ways.
#[given(regex = r#"^the page of the competition "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
#[when(regex = r#"^the page of the competition "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
async fn the_page_of_the_competition_is_open(
    world: &mut WebWorld,
    competition: String,
    name: String,
) {
    let tournament = kept_of(world, &name).await;
    let found = tournament
        .competitions
        .iter()
        .find(|each| each.name == competition)
        .unwrap_or_else(|| panic!("{name} has no competition {competition}."));
    world
        .page()
        .goto(
            &format!(
                "{}/admin/{}/competitions/{}",
                world.base_url, tournament.address, found.slug
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {competition} would not open: {failure}"));
    headed(world).await;
}
