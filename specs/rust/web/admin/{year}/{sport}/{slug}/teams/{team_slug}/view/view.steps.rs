//! A team's page, opened at its address beneath its tournament's, and the players it lists. The
//! list is drawn as the Players tab's is, so the steps that read its rows are that tab's
//! (`players_tab.steps.rs`), and those of the dialog it opens the player dialog's (`player.steps.rs`).
//!
//! The page is taken as open once it has drawn its heading: the team's name, or what it says in
//! its place where the reader cannot see it. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/teams/{team-slug}/view/view.steps.ts`.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::admin_home_tournaments::exactly;
use crate::admin_year_sport_slug_competitions_competition_slug_view_view::headed;
use crate::support::kept::kept_of;
use crate::support::marks::unmarked_within;
use crate::support::tournament_page::{eventually, settled};
use crate::support::world::WebWorld;

async fn open_team(world: &WebWorld, team: &str, name: &str) {
    let tournament = kept_of(world, name).await;
    let found = tournament
        .teams
        .iter()
        .find(|each| each.name == team)
        .unwrap_or_else(|| panic!("{name} has no team {team}."));
    world
        .page()
        .goto(
            &format!(
                "{}/admin/{}/teams/{}",
                world.base_url, tournament.address, found.slug
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {team} would not open: {failure}"));
    // Where the reader is sent to sign in first there is no heading of the admin's to wait for,
    // and the sign in page is what the scenario looks at.
    headed(world).await;
}

// Given and When alike: the features say it both ways.
#[given(regex = r#"^the page of the team "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
#[when(regex = r#"^the page of the team "([^"]*)" in "([^"]*)" is open(?:ed)?$"#)]
async fn the_page_of_the_team_is_open(world: &mut WebWorld, team: String, name: String) {
    open_team(world, &team, &name).await;
}

// The page, once its list is the answer to what was asked, since the list is what it is opened
// for.
#[given(regex = r#"^the players of the team "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the players of the team "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
async fn the_players_of_the_team_are_open(world: &mut WebWorld, team: String, name: String) {
    open_team(world, &team, &name).await;
    settled(world).await;
}

// What the heading says ------------------------------------------------------------

fn about(world: &WebWorld) -> Locator {
    world.page().locator("main .page-about")
}

#[then(expr = "the heading shows the flag {string}")]
async fn the_heading_shows_the_flag(world: &mut WebWorld, flag: String) {
    about(world)
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The heading says nothing about the team: {failure}"));
    let shown = about(world)
        .locator(format!(r#"img[data-flag="{flag}"]"#))
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"));
    assert_eq!(shown, 1, "The heading shows the flag {flag} {shown} times.");
}

// What the page offers, outside any dialog: nothing beneath one can be pressed. Once the page has
// drawn its heading, which is when it has decided what to draw, so that something missing is
// missing rather than to come.
fn page_offers(world: &WebWorld, option: &str) -> Locator {
    world
        .page()
        .locator("main :is(a, button):not(.listed *):not(dialog *)")
        .locator(exactly(option))
}

async fn page_heading_drawn(world: &WebWorld) {
    world
        .page()
        .locator("main h1")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page drew no heading: {failure}"));
}

async fn offered(world: &WebWorld, option: &str) -> Result<usize, String> {
    page_offers(world, option)
        .count()
        .await
        .map_err(|failure| format!("The page could not be read: {failure}"))
}

#[then(expr = "the page offers {string}")]
async fn the_page_offers(world: &mut WebWorld, option: String) {
    page_heading_drawn(world).await;
    let world = &*world;
    eventually(world, || async {
        let count = offered(world, &option).await?;
        if count == 1 {
            Ok(())
        } else {
            Err(format!("The page offers {option} {count} times."))
        }
    })
    .await;
}

#[then(expr = "the page does not offer {string}")]
async fn the_page_does_not_offer(world: &mut WebWorld, option: String) {
    page_heading_drawn(world).await;
    let count = offered(world, &option)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(count, 0, "The page offers {option}.");
}

fn none_stray(stray: &[String], what: &str) -> Result<(), String> {
    if stray.is_empty() {
        Ok(())
    } else {
        Err(format!("Words in {what} came from elsewhere: {stray:?}"))
    }
}

// The team's name and short name, which head the page, are what the manager typed, and so are its
// players' names: none is anybody's language.
#[then(
    "every word in the admin's content but the team's and its players' own is in the test locale"
)]
async fn every_word_in_the_admins_content_but_the_teams(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "main", &["main h1", ".listed-name"]).await;
        none_stray(&stray, "the admin")
    })
    .await;
}

#[then("every word in the list but the players' own is in the test locale")]
async fn every_word_in_the_list_but_the_players_own(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, "#page-list section", &[".listed-name"]).await;
        none_stray(&stray, "the list")
    })
    .await;
}
