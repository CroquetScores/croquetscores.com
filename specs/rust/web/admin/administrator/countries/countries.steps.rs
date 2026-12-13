//! The page where an administrator reads the tournaments played in countries the world rankings do
//! not list (`countries.feature`), in a real browser. The rows are filled in once the API has
//! answered, so every step waits for what it looks at. The TypeScript is
//! `specs/web/admin/administrator/countries/countries.steps.ts`.
use cucumber::{given, then};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use serde_json::json;

use crate::support::control::{Method, call};
use crate::support::tournament_page::retried;
use crate::support::world::WebWorld;

fn row_at(world: &WebWorld, place: &str) -> Locator {
    let index = if place == "first" { 0 } else { 1 };
    world
        .page()
        .locator("main ul.countries > li.country-tournament-row")
        .nth(index)
}

// Waited for a tenth of a second, as the TypeScript reads with `{ timeout: 100 }`, so that what is
// not drawn yet is asked about again rather than waited out.
async fn soon(found: &Locator) -> Result<(), String> {
    found
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Attached)
                .timeout(100.0)
                .build(),
        )
        .await
        .map_err(|failure| format!("It is not on the page: {failure}"))
}

async fn text_soon(found: &Locator) -> Result<String, String> {
    soon(found).await?;
    found
        .inner_text()
        .await
        .map_err(|failure| format!("It could not be read: {failure}"))
}

async fn attribute_soon(found: &Locator, name: &str) -> Result<Option<String>, String> {
    soon(found).await?;
    found
        .get_attribute(name)
        .await
        .map_err(|failure| format!("It could not be read: {failure}"))
}

#[then(regex = r#"^the (first|second) row's tournament is "([^"]*)"$"#)]
async fn the_rows_tournament_is(world: &mut WebWorld, place: String, name: String) {
    let found = row_at(world, &place).locator(".country-tournament");
    retried(|| async {
        let said = text_soon(&found).await?;
        if said == name {
            Ok(())
        } else {
            Err(format!("The {place} row's tournament is \"{said}\"."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second) row's country is "([^"]*)"$"#)]
async fn the_rows_country_is(world: &mut WebWorld, place: String, name: String) {
    let found = row_at(world, &place).locator(".country-name");
    retried(|| async {
        let said = text_soon(&found).await?;
        if said == name {
            Ok(())
        } else {
            Err(format!("The {place} row's country is \"{said}\"."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second) row's link to the old site leads to "([^"]*)"$"#)]
async fn the_rows_link_to_the_old_site_leads_to(
    world: &mut WebWorld,
    place: String,
    address: String,
) {
    let found = row_at(world, &place).locator("a.country-old-site");
    retried(|| async {
        let said = attribute_soon(&found, "href").await?;
        if said.as_deref() == Some(address.as_str()) {
            Ok(())
        } else {
            Err(format!("The {place} row's link leads to {said:?}."))
        }
    })
    .await;
}

#[then("the page says no tournament is played in a country the lists do not name")]
async fn the_page_says_no_tournament_is_played_in_a_country_the_lists_do_not_name(
    world: &mut WebWorld,
) {
    world
        .page()
        .locator("main [data-none]")
        .wait_for(WaitForOptions::builder().timeout(3000.0).build())
        .await
        .unwrap_or_else(|failure| panic!("The page does not say there is none: {failure}"));
    let rows = world
        .page()
        .locator("main ul.countries > li.country-tournament-row")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The rows could not be counted: {failure}"));
    assert_eq!(rows, 0, "The page lists {rows} rows.");
}

// The countries the world rankings' lists name, said to the site, which knows none until it is
// told.
#[given(regex = r#"^the (Association Croquet|Golf Croquet) world rankings list names the country "(.*)"$"#)]
async fn the_world_rankings_list_names_the_country(
    _world: &mut WebWorld,
    which: String,
    name: String,
) {
    let sport = if which == "Association Croquet" {
        "ac"
    } else {
        "gc"
    };
    let answer = call(
        Method::Post,
        "/world-ranking-countries",
        Some(json!({ "sport": sport, "country": name })),
    )
    .await;
    assert_eq!(answer.status, 201, "{}", answer.body);
}
