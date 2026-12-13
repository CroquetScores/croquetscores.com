//! The test dialog (`test.feature`), open over a tournament's Tests tab. What it shares with the
//! player dialog, being a modal dialog of the same kind, is said once for all in
//! `player.steps.rs`, and what finds a field by its label and reads what it says in
//! `new.steps.rs`; these are what it adds: the teams it offers, its days, and what was kept. The
//! TypeScript is `specs/web/admin/{year}/{sport}/{slug}/view/modal-dialogs/test/test.steps.ts`.
use std::sync::Mutex;

use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{SelectOption, WaitForOptions, WaitForState};

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{
    attached, attribute_soon, read, there_soon,
};
use crate::support::kept::{Kept, KeptCompetition, KeptKind, day_of, kept_of};
use crate::support::tournament_page::{eventually, retried};
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

fn dialog_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN)
}

async fn opened(world: &WebWorld) {
    dialog_of(world)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
}

// A field by the words it is labelled with, as the reader finds it.
fn field_of(world: &WebWorld, label: &str) -> Locator {
    dialog_of(world).get_by_label(label, true)
}

// The teams offered, without the choice of nobody each begins on, once they have arrived, which
// takes a moment after the dialog opens.
async fn teams_offered(world: &WebWorld, label: &str) -> Result<Vec<String>, String> {
    read(
        field_of(world, label)
            .locator(r#"option:not([value=""])"#)
            .first()
            .wait_for(
                WaitForOptions::builder()
                    .state(WaitForState::Attached)
                    .timeout(10_000.0)
                    .build(),
            )
            .await,
        &format!("No team is offered as {label}"),
    )?;
    Ok(read(
        field_of(world, label)
            .locator("option")
            .all_inner_texts()
            .await,
        "The teams could not be read",
    )?
    .into_iter()
    .map(|name| name.trim().to_owned())
    .filter(|name| !name.is_empty())
    .collect())
}

// Its teams -------------------------------------------------------------------

#[given(expr = "the team {string} is chosen as {string}")]
#[when(expr = "the team {string} is chosen as {string}")]
async fn the_team_is_chosen_as(world: &mut WebWorld, team: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = teams_offered(world, &label).await?;
        if offered.contains(&team) {
            Ok(())
        } else {
            Err(format!("The teams offered as {label} are {offered:?}."))
        }
    })
    .await;
    field_of(world, &label)
        .select_option(SelectOption::Label(team.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{team} could not be chosen as {label}: {failure}"));
}

#[then(expr = "no team is chosen as {string}")]
async fn no_team_is_chosen_as(world: &mut WebWorld, label: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            field_of(world, &label).input_value(None).await,
            "The field could not be read",
        )?;
        if chosen.is_empty() {
            Ok(())
        } else {
            Err(format!("{chosen} is chosen as {label}."))
        }
    })
    .await;
}

#[then(expr = "the team {string} is offered as {string}")]
async fn the_team_is_offered_as(world: &mut WebWorld, team: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = teams_offered(world, &label).await?;
        if offered.contains(&team) {
            Ok(())
        } else {
            Err(format!("The teams offered as {label} are {offered:?}."))
        }
    })
    .await;
}

#[then(expr = "the team {string} is not offered as {string}")]
async fn the_team_is_not_offered_as(world: &mut WebWorld, team: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let offered = teams_offered(world, &label).await?;
        if offered.contains(&team) {
            Err(format!("{team} is offered."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "the team {string} is offered before the team {string} as {string}")]
async fn the_team_is_offered_before_the_team_as(
    world: &mut WebWorld,
    one: String,
    other: String,
    label: String,
) {
    let world = &*world;
    eventually(world, || async {
        let offered = teams_offered(world, &label).await?;
        let at = |team: &str| offered.iter().position(|each| each == team);
        match (at(&one), at(&other)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The teams are offered as {offered:?}.")),
        }
    })
    .await;
}

// A team that cannot be changed is shown as the one it is, in a drop-down that cannot be used.
#[then(expr = "the test dialog shows {string} as {string}")]
async fn the_test_dialog_shows_as(world: &mut WebWorld, team: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let chosen = field_of(world, &label).locator("option:checked");
        there_soon(&chosen).await?;
        let shown = read(chosen.inner_text().await, "The field could not be read")?;
        if shown.trim() == team {
            Ok(())
        } else {
            Err(format!("The dialog shows {shown:?} as {label}."))
        }
    })
    .await;
}

// Its days ------------------------------------------------------------------------

// Chosen from the browser's picker of days, or typed where the picker offers no such day: either
// way it is what the field holds.
#[given(regex = r#"^"([^"]*)" is (?:chosen|typed) as "([^"]*)"$"#)]
async fn is_chosen_or_typed_as(world: &mut WebWorld, day: String, label: String) {
    field_of(world, &label)
        .fill(&day, None)
        .await
        .unwrap_or_else(|failure| panic!("{day} could not be typed as {label}: {failure}"));
}

// The earliest day a field offers is its least, and the latest its greatest.
#[then(regex = r#"^"([^"]*)" offers no day (before|after) "([^"]*)"$"#)]
async fn offers_no_day_before_or_after(
    world: &mut WebWorld,
    label: String,
    said: String,
    day: String,
) {
    let attribute = if said == "before" { "min" } else { "max" };
    let world = &*world;
    eventually(world, || async {
        let bound = attribute_soon(&field_of(world, &label), attribute).await?;
        if bound.as_deref() == Some(day.as_str()) {
            Ok(())
        } else {
            Err(format!("{label} offers no day {said} {bound:?}."))
        }
    })
    .await;
}

// How it is asked -------------------------------------------------------------------

#[then(expr = "{string} is typed on a keypad of numbers")]
async fn is_typed_on_a_keypad_of_numbers(world: &mut WebWorld, label: String) {
    opened(world).await;
    let keypad = field_of(world, &label)
        .get_attribute("inputmode")
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be read: {failure}"));
    assert_eq!(
        keypad.as_deref(),
        Some("numeric"),
        "{label} is typed on {keypad:?}."
    );
}

// The first of what the reader fills in or chooses, in the order a reader meets them. Asked of
// the field, since Playwright for Rust cannot hand one element to a script run on another.
#[then(expr = "{string} is the first thing the test dialog asks for")]
async fn is_the_first_thing_the_test_dialog_asks_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let first: bool = field_of(world, &label)
        .evaluate(
            r#"(element) => element === document.querySelector(
                "dialog[open] .dialog-content :is(input, select, textarea)"
            )"#,
            None::<()>,
        )
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be asked: {failure}"));
    assert!(first, "{label} is not the first thing asked for.");
}

#[then(expr = "{string} comes after {string}")]
async fn comes_after(world: &mut WebWorld, later: String, earlier: String) {
    opened(world).await;
    let box_of = async |label: &str| {
        let field = field_of(world, label);
        // Measured once it is on the page, since Playwright for Rust does not wait for it before
        // it measures, as Playwright for TypeScript does.
        attached(&field).await;
        field
            .bounding_box()
            .await
            .unwrap_or_else(|failure| panic!("{label} could not be measured: {failure}"))
            .unwrap_or_else(|| panic!("{label} is not laid out."))
    };
    let first = box_of(&earlier).await;
    let second = box_of(&later).await;
    assert!(first.y + first.height <= second.y, "{later} is not after.");
}

// What is said above the fields, about no one of them, by its code.
#[then(expr = "the test dialog is refused above its fields with {string}")]
async fn the_test_dialog_is_refused_above_its_fields_with(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        let refused = attribute_soon(
            &dialog_of(world).locator(".dialog-problems"),
            "data-refused",
        )
        .await?
        .unwrap_or_default();
        if refused.split(' ').any(|each| each == code) {
            Ok(())
        } else {
            Err(format!(
                "Above the fields says {}.",
                if refused.is_empty() {
                    "nothing"
                } else {
                    &refused
                }
            ))
        }
    })
    .await;
}

// What was kept ------------------------------------------------------------------

async fn tests_of(world: &WebWorld, tournament: &str) -> Vec<KeptCompetition> {
    kept_of(world, tournament)
        .await
        .competitions
        .into_iter()
        .filter(|each| each.kind == KeptKind::Test)
        .collect()
}

/// The test called `name`, the first of them where there are two, or what was found wrong where
/// there is none, for a check that is asked again until it is satisfied.
fn test_in(kept: Kept, name: &str) -> Result<KeptCompetition, String> {
    kept.competitions
        .into_iter()
        .filter(|each| each.kind == KeptKind::Test && each.name == name)
        .min_by_key(|each| each.order)
        .ok_or_else(|| format!("The tournament has no test {name}."))
}

/// The test of `tournament` called `name`, as it is kept once the tab has settled and the test
/// is there.
///
/// # Panics
///
/// Where the tab never settles, or `tournament` has no such test after fifteen seconds.
async fn shape_of(world: &WebWorld, tournament: &str, name: &str) -> KeptCompetition {
    let found = Mutex::new(None);
    eventually(world, || async {
        let test = test_in(kept_of(world, tournament).await, name)?;
        *found.lock().expect("the test found") = Some(test);
        Ok::<(), String>(())
    })
    .await;
    found
        .into_inner()
        .expect("the test found")
        .expect("a test, once the wait for it is over")
}

#[then(expr = "{string} has the test {string}")]
async fn has_the_test(world: &mut WebWorld, tournament: String, name: String) {
    // The TypeScript retries a wait that is itself retried for as long, which comes to the one
    // wait: a failure of the inner is only reported once the outer's time is up too.
    shape_of(world, &tournament, &name).await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no tests")]
async fn has_no_tests(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let tests = tests_of(world, &tournament).await;
        if tests.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} tests.", tests.len()))
        }
    })
    .await;
}

#[then(regex = r#"^the test "([^"]*)" of "([^"]*)" (starts|finishes) on "([^"]*)"$"#)]
async fn the_test_of_starts_or_finishes_on(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    said: String,
    on: String,
) {
    let shape = shape_of(world, &tournament, &name).await;
    let day = if said == "starts" {
        day_of(shape.starts.as_deref())
    } else {
        day_of(shape.finishes.as_deref())
    };
    assert_eq!(day, on, "{name} {said} on {day}.");
}

#[then(expr = "the test {string} of {string} is expected to have {int} matches")]
async fn the_test_of_is_expected_to_have_matches(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    matches: i64,
) {
    let world = &*world;
    retried(|| async {
        let expected = shape_of(world, &tournament, &name).await.expected_matches;
        if expected == Some(matches) {
            Ok(())
        } else {
            Err(format!("{name} is expected to have {expected:?} matches."))
        }
    })
    .await;
}

#[then(expr = "each match of the test {string} of {string} is the best of {int}")]
async fn each_match_of_the_test_of_is_the_best_of(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    games: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let best_of = shape_of(world, &tournament, &name).await.best_of;
        if best_of == Some(games) {
            Ok(())
        } else {
            Err(format!("Each match of {name} is the best of {best_of:?}."))
        }
    })
    .await;
}

#[then(expr = "the test {string} of {string} is in the group {string}")]
async fn the_test_of_is_in_the_group(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    group: String,
) {
    let world = &*world;
    eventually(world, || async {
        let in_group = shape_of(world, &tournament, &name).await.group;
        if in_group.as_deref() == Some(group.as_str()) {
            Ok(())
        } else {
            Err(format!("{name} is in the group {in_group:?}."))
        }
    })
    .await;
}

#[then(expr = "the test {string} of {string} is in no group")]
async fn the_test_of_is_in_no_group(world: &mut WebWorld, name: String, tournament: String) {
    let world = &*world;
    retried(|| async {
        match shape_of(world, &tournament, &name).await.group {
            None => Ok(()),
            Some(group) => Err(format!("{name} is in the group {group}.")),
        }
    })
    .await;
}

#[then(regex = r#"^the test "([^"]*)" of "([^"]*)" has a maximum of (\d+) hoops$"#)]
async fn the_test_of_has_a_maximum_of_hoops(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    hoops: i64,
) {
    let maximum_hoops = shape_of(world, &tournament, &name)
        .await
        .rules
        .maximum_hoops;
    assert_eq!(
        maximum_hoops,
        Some(hoops),
        "{name} has a maximum of {maximum_hoops:?} hoops."
    );
}
