//! The steps of the admin's list of tournaments, in `tournaments.steps.rs`: the reader and their
//! clock, the admin opened at a year, the tournaments there are, what the reader does, and the
//! list.

use crate::support::already_there::tournaments::change_tournament;
use crate::support::browsing::evaluate_with::evaluate_with;
use crate::support::browsing::matching::exactly;
use crate::support::browsing::page_reads::read;
use crate::support::on_pages::pressed_twice::press_twice_at_once;
use crate::support::world::WebWorld;
use cucumber::{given, then, when};
use playwright_rs::protocol::Viewport;
use regex::Regex;
use serde_json::{Map, Value, json};

use super::{
    drop_down, equal, eventually, in_name_of, name_of, on_the_list, option_of, row_of, rows,
    settled, tab_years, tabs,
};

// The browser's clock rather than the site's: this year is the reader's year. At noon, so that
// the day is the day named wherever the browser thinks it is: the moment is worked out by the
// browser, as the browser's own clock reads the day, rather than here.
#[given(expr = "the reader's clock says {string}")]
async fn the_readers_clock_says(world: &mut WebWorld, day: String) {
    let page = world.page();
    let moment: f64 =
        evaluate_with(page, "(day) => new Date(`${day}T12:00:00`).getTime()", &day).await;
    assert!(moment.is_finite(), "{day} is not a day.");
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the browser's moment for a day at noon is a whole number of milliseconds since \
                  1970, which is positive and far within what a u64 holds"
    )]
    let moment = moment as u64;
    page.clock()
        .expect("the browser's clock")
        .set_fixed_time(moment)
        .await
        .unwrap_or_else(|failure| panic!("The browser's clock could not be set: {failure}"));
}

#[given(expr = "the admin for {int} is open")]
#[when(expr = "the admin for {int} is opened")]
async fn the_admin_for_is_open(world: &mut WebWorld, year: i32) {
    world
        .page()
        .goto(&format!("{}/admin/{year}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The admin for {year} would not open: {failure}"));
}

// Before anything is added to it, since a tournament's teams and tests, or its players and
// competitions, fix whether it is played by teams.
#[given(expr = "the tournament {string} is played in the format {string}")]
async fn the_tournament_is_played_in_the_format(
    world: &mut WebWorld,
    name: String,
    format: String,
) {
    let mut changed = Map::new();
    changed.insert("format".to_owned(), Value::String(format));
    change_tournament(world, &name, &changed).await;
}

// Whichever way the year is offered, as a tab or in the drop-down list, since what the scenario
// is saying is that the reader chose it.
#[given(expr = "the year {int} is chosen")]
#[when(expr = "the year {int} is chosen")]
async fn the_year_is_chosen(world: &mut WebWorld, year: i32) {
    settled(world).await;
    let offered = tab_years(world)
        .await
        .unwrap_or_else(|failure| panic!("{failure}"));
    if offered.contains(&f64::from(year)) {
        tabs(world)
            .locator(exactly(&year.to_string()))
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The tab {year} could not be pressed: {failure}"));
    } else {
        chosen_from_the_drop_down(world, year).await;
    }
}

async fn chosen_from_the_drop_down(world: &WebWorld, year: i32) {
    drop_down(world)
        .select_option(year.to_string(), None)
        .await
        .unwrap_or_else(|failure| panic!("{year} could not be chosen: {failure}"));
}

#[when(expr = "{int} is chosen from the drop-down list")]
async fn is_chosen_from_the_drop_down_list(world: &mut WebWorld, year: i32) {
    settled(world).await;
    chosen_from_the_drop_down(world, year).await;
}

#[when(regex = r"^the window is (?:narrowed|widened) to (\d+) pixels$")]
async fn the_window_is_narrowed_to(world: &mut WebWorld, width: u32) {
    settled(world).await;
    world
        .page()
        .set_viewport_size(Viewport { width, height: 800 })
        .await
        .unwrap_or_else(|failure| panic!("The window could not be resized: {failure}"));
}

pub(super) async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page never loaded: {failure}"));
}

#[when(expr = "the name {string} is pressed")]
async fn the_name_is_pressed(world: &mut WebWorld, name: String) {
    settled(world).await;
    name_of(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The name {name} could not be pressed: {failure}"));
    loaded(world).await;
}

// Pressed, and then waited on until the list has been asked for again, so that the next step
// reads what pressing it did.
#[given(expr = "{string} is pressed for the tournament {string}")]
#[when(expr = "{string} is pressed for the tournament {string}")]
async fn is_pressed_for_the_tournament(world: &mut WebWorld, option: String, name: String) {
    settled(world).await;
    option_of(world, &name, &option)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{option} could not be pressed for {name}: {failure}"));
    loaded(world).await;
    // Still on the list, where what was pressed changed the tournament rather than leading away
    // from it, so the list is waited on to be asked again.
    if on_the_list(world.page()) {
        settled(world).await;
    }
}

#[when(expr = "{string} is pressed twice at once for the tournament {string}")]
async fn is_pressed_twice_at_once_for_the_tournament(
    world: &mut WebWorld,
    option: String,
    name: String,
) {
    settled(world).await;
    press_twice_at_once(
        &option_of(world, &name, &option),
        &format!("{option} for {name}"),
    )
    .await;
}

#[then(expr = "the tournament {string} is listed")]
async fn the_tournament_is_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                row_of(world, &name).count().await,
                "It could not be counted",
            )?,
            1,
        )
    })
    .await;
}

// Counted as the list draws them, a page of them at a time.
#[then(regex = r"^(\d+) tournaments? (?:is|are) listed$")]
async fn tournaments_are_listed(world: &mut WebWorld, count: usize) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(rows(world).count().await, "It could not be counted")?,
            count,
        )
    })
    .await;
}

// The weight of what the reader reads of the row, which is its dates and its name, as the browser
// works it out. Bold is 700 or more, which the weight of an ordinary row never reaches.
async fn weights_of(world: &WebWorld, name: &str, within: &str) -> Result<Vec<f64>, String> {
    let names = read(
        world
            .page()
            .locator(".tournaments > .tournament .tournament-name")
            .all_text_contents()
            .await,
        "The names could not be read",
    )?;
    let at = names
        .iter()
        .position(|each| each == name)
        .ok_or_else(|| format!("{name} is not listed."))?;
    // The position and the selector reach the page as data and are never spliced into code.
    Ok(evaluate_with(
        world.page(),
        r#"({ at, within }) => [...document.querySelectorAll(".tournaments > .tournament")[at].querySelectorAll(within)].map((element) => Number(getComputedStyle(element).fontWeight))"#,
        &json!({ "at": at, "within": within }),
    )
    .await)
}

const READ_BY_THE_READER: &str = ".tournament-dates, .tournament-name";

#[then(expr = "the tournament {string} is listed in bold")]
async fn the_tournament_is_listed_in_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, READ_BY_THE_READER).await?;
        equal(weights.len(), 2)?;
        match weights.iter().find(|&&weight| weight < 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is not listed in bold")]
async fn the_tournament_is_not_listed_in_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, READ_BY_THE_READER).await?;
        equal(weights.len(), 2)?;
        match weights.iter().find(|&&weight| weight >= 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

// Their own weight, which is not the row's: a button is a button whatever the tournament beside
// it is.
#[then(expr = "the buttons of the tournament {string} are not bold")]
async fn the_buttons_of_the_tournament_are_not_bold(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        let weights = weights_of(world, &name, ".tournament-options .button").await?;
        if weights.is_empty() {
            return Err("There are no buttons.".to_owned());
        }
        match weights.iter().find(|&&weight| weight >= 700.0) {
            Some(weight) => Err(format!("A weight is {weight}.")),
            None => Ok(()),
        }
    })
    .await;
}

#[then(expr = "the tournament {string} is not listed")]
async fn the_tournament_is_not_listed(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                row_of(world, &name).count().await,
                "It could not be counted",
            )?,
            0,
        )
    })
    .await;
}

#[then("the list says there are no tournaments")]
async fn the_list_says_there_are_no_tournaments(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                world.page().locator(".tournaments-none").count().await,
                "It could not be counted",
            )?,
            1,
        )
    })
    .await;
}

#[then(regex = r#"^the (first|second) tournament is "([^"]*)"$"#)]
async fn the_first_tournament_is(world: &mut WebWorld, which: String, name: String) {
    let world = &*world;
    let at = i32::from(which != "first");
    eventually(world, || async {
        let found = read(
            rows(world)
                .nth(at)
                .locator(".tournament-name")
                .text_content()
                .await,
            "The name could not be read",
        )?;
        equal(found.as_deref(), Some(name.as_str()))
    })
    .await;
}

#[then(expr = "the tournament {string} is dated {string}")]
async fn the_tournament_is_dated(world: &mut WebWorld, name: String, dated: String) {
    let world = &*world;
    eventually(world, || async {
        let found = read(
            row_of(world, &name)
                .locator(".tournament-dates")
                .text_content()
                .await,
            "The dates could not be read",
        )?;
        equal(found.as_deref(), Some(dated.as_str()))
    })
    .await;
}

#[then(expr = "the tournament {string} offers {string}")]
async fn the_tournament_offers(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                option_of(world, &name, &option).count().await,
                "It could not be counted",
            )?,
            1,
        )
    })
    .await;
}

#[then(expr = "the tournament {string} does not offer {string}")]
async fn the_tournament_does_not_offer(world: &mut WebWorld, name: String, option: String) {
    let world = &*world;
    eventually(world, || async {
        equal(
            read(
                row_of(world, &name).count().await,
                "It could not be counted",
            )?,
            1,
        )?;
        equal(
            read(
                option_of(world, &name, &option).count().await,
                "It could not be counted",
            )?,
            0,
        )
    })
    .await;
}

// Read off what is drawn, rather than off whether the row says it is archived, since the line
// through it is what the reader sees.
async fn struck_through(world: &WebWorld, name: &str) -> Result<bool, String> {
    in_name_of(
        world,
        name,
        r#"getComputedStyle(element).textDecorationLine.includes("line-through")"#,
    )
    .await
}

#[then(expr = "the tournament {string} is struck through")]
async fn the_tournament_is_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(struck_through(world, &name).await?, true)
    })
    .await;
}

#[then(expr = "the tournament {string} is not struck through")]
async fn the_tournament_is_not_struck_through(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(struck_through(world, &name).await?, false)
    })
    .await;
}

// What a screen reader is given of the row, which is not what is drawn.
async fn announced_as_archived(world: &WebWorld, name: &str) -> Result<bool, String> {
    let snapshot = read(
        row_of(world, name).aria_snapshot(None).await,
        "The row could not be read",
    )?;
    Ok(Regex::new(r"\bArchived\b")
        .expect("the pattern")
        .is_match(&snapshot))
}

#[then(expr = "the tournament {string} is announced as archived")]
async fn the_tournament_is_announced_as_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(announced_as_archived(world, &name).await?, true)
    })
    .await;
}

#[then(expr = "the tournament {string} is not announced as archived")]
async fn the_tournament_is_not_announced_as_archived(world: &mut WebWorld, name: String) {
    let world = &*world;
    eventually(world, || async {
        equal(announced_as_archived(world, &name).await?, false)
    })
    .await;
}
