//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: the years offered,
//! the sizes of what is drawn, starting a new tournament, and where a row's parts are.

use crate::support::browsing::matching::exactly;
use crate::support::browsing::page_reads::read;
use crate::support::on_pages::years::years_offered;
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use super::{drop_down, equal, eventually, name_of, option_of, row_of, size_of, tab_years, tabs};

#[then(regex = r"^(\d+) years? (?:is|are) offered$")]
async fn years_are_offered(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(years_offered(world).await?.len(), count)
    })
    .await;
}

#[then(expr = "the year selected in the drop-down list is {int}")]
async fn the_year_selected_in_the_drop_down_list_is(world: &mut WebWorld, year: i32) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                drop_down(world).input_value(None).await,
                "The drop-down list could not be read",
            )?,
            year.to_string(),
        )
    })
    .await;
}

#[then(regex = r#"^"([^"]*)" for the tournament "([^"]*)" is at least (\d+) pixels (tall|wide)$"#)]
async fn for_the_tournament_is_at_least_pixels(
    world: &mut WebWorld,
    option: String,
    name: String,
    least: f64,
    which: String,
) {
    let world = &*world;
    eventually(world, || async {
        let size = size_of(&option_of(world, &name, &option)).await?;
        let measured = if which == "tall" {
            size.height
        } else {
            size.width
        };
        if measured >= least {
            Ok(())
        } else {
            Err(format!("It is {measured} pixels {which}."))
        }
    })
    .await;
}

#[then(expr = "the name {string} is at least {int} pixels tall")]
async fn the_name_is_at_least_pixels_tall(world: &mut WebWorld, name: String, least: i32) {
    let world = &*world;
    eventually(world, || async {
        let height = size_of(&name_of(world, &name)).await?.height;
        if height >= f64::from(least) {
            Ok(())
        } else {
            Err(format!("It is {height} pixels tall."))
        }
    })
    .await;
}

/// What the list offers above its tournaments, rather than what any one of them offers, and what
/// a tab's form offers above what it lists. What a modal dialog offers where one is open, since
/// nothing beneath it can be pressed.
pub fn list_offers(world: &WebWorld, option: &str) -> Locator {
    world.page().locator(format!(
        "dialog[open] :is(a, button), body:not(:has(dialog[open])) main :is(a, button):not(.tournaments *):not(.listed *) >> {}",
        exactly(option)
    ))
}

#[then(expr = "the list offers {string}")]
async fn the_list_offers(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                list_offers(world, &option).count().await,
                "It could not be counted",
            )?,
            1,
        )
    })
    .await;
}

#[then(expr = "{string} is above the tournaments")]
async fn is_above_the_tournaments(world: &mut WebWorld, option: String) {
    let world = &*world;
    eventually(world, || async {
        let offer = size_of(&list_offers(world, &option)).await?;
        let list = size_of(&world.page().locator(".tournaments")).await?;
        if offer.y + offer.height <= list.y {
            Ok(())
        } else {
            Err(format!(
                "It ends {} pixels down, and the tournaments start {} down.",
                offer.y + offer.height,
                list.y
            ))
        }
    })
    .await;
}

// On the same row where each is level with the other, the top of each within the height of the
// other: a name that wraps onto two lines is still beside the dates it starts level with.
#[then(expr = "the dates of {string} are on the same row as its name")]
async fn the_dates_of_are_on_the_same_row_as_its_name(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let dates = size_of(&row_of(world, &name).locator(".tournament-dates")).await?;
        let called = size_of(&name_of(world, &name)).await?;
        if dates.y < called.y + called.height && called.y < dates.y + dates.height {
            Ok(())
        } else {
            Err(format!(
                "The dates are {} pixels down and the name {}.",
                dates.y.round(),
                called.y.round()
            ))
        }
    })
    .await;
}

#[then(expr = "the dates of {string} are to the left of its name")]
async fn the_dates_of_are_to_the_left_of_its_name(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let dates = size_of(&row_of(world, &name).locator(".tournament-dates")).await?;
        let called = size_of(&name_of(world, &name)).await?;
        if dates.x < called.x {
            Ok(())
        } else {
            Err(format!(
                "The dates start {} pixels across and the name {}.",
                dates.x.round(),
                called.x.round()
            ))
        }
    })
    .await;
}

#[then(expr = "{string} is at least {int} pixels tall")]
async fn is_at_least_pixels_tall(world: &mut WebWorld, option: String, least: i32) {
    let world = &*world;
    eventually(world, || async {
        // A button or a link by its words, or a field of an open dialog by its label, which is
        // drawn as the box around it and pressed anywhere in it.
        let field = world
            .page()
            .locator("dialog[open] label.field-box")
            .filter(FilterOptions::default().has(world.page().get_by_label(&option, true)));
        let found = if read(field.count().await, "It could not be counted")? > 0 {
            field
        } else {
            list_offers(world, &option)
        };
        let height = size_of(&found).await?.height;
        if height >= f64::from(least) {
            Ok(())
        } else {
            Err(format!("It is {height} pixels tall."))
        }
    })
    .await;
}

#[then("no tab is marked as the year chosen")]
async fn no_tab_is_marked_as_the_year_chosen(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if tab_years(world).await?.is_empty() {
            return Err("No year is a tab.".to_owned());
        }
        equal(
            read(
                tabs(world)
                    .and_(&world.page().locator("[aria-current]"))
                    .count()
                    .await,
                "It could not be counted",
            )?,
            0,
        )
    })
    .await;
}

#[then("the drop-down list selects no year")]
async fn the_drop_down_list_selects_no_year(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                drop_down(world).input_value(None).await,
                "The drop-down list could not be read",
            )?,
            String::new(),
        )
    })
    .await;
}
