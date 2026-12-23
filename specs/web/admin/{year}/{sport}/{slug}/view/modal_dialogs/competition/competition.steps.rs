//! The competition dialog (`competition.feature`), open over a tournament's Competitions tab.
//! What it shares with the player dialog, being a modal dialog of the same kind, is said once for
//! both in `player.steps.rs`; these are what it adds: the kind, the places and rounds, and what
//! was kept.
use std::fmt::Debug;

use cucumber::{given, then, when};
use playwright_rs::protocol::{FilterOptions, SelectOption, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, Locator};
use regex::Regex;

use crate::admin_year_sport_slug_view_modal_dialogs_player_player::{
    all_marked, says_nothing_was_added, says_something, says_was_added,
};
use crate::support::browsing::matching::{exact_role, exactly};
use crate::support::browsing::page_reads::{attached, attribute_within, read, trimmed};
use crate::support::on_pages::modal_dialog::{dialog_of, field_of, opened, pattern_in_selector};
use crate::support::on_pages::tournament_page::{eventually, tab_panel};
use crate::support::running::kept::{KeptCompetition, KeptKind, KeptRules, kept_of};
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

async fn count_of(found: &Locator) -> Result<usize, String> {
    read(found.count().await, "The dialog could not be read")
}

#[then(
    regex = r#"^the (?:competition|player|team player|test|score|carry forward) dialog does not ask for "([^"]*)"$"#
)]
async fn the_dialog_does_not_ask_for(world: &mut WebWorld, label: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        match count_of(&field_of(world, &label)).await? {
            0 => Ok(()),
            _ => Err(format!("The dialog asks for {label}.")),
        }
    })
    .await;
}

// Which field comes after which, by the words each is labelled with, in the order the reader comes
// to them.
#[then(
    regex = r#"^the field after "([^"]*)" in the (?:player|team player|competition|test) dialog is "([^"]*)"$"#
)]
async fn the_field_after_in_the_dialog_is(world: &mut WebWorld, before: String, label: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        // A box to tick is a field too, and is read in the order it is met among the others.
        let labels = trimmed(read(
            dialog_of(world)
                .locator(".field-label, .field-tick")
                .all_text_contents()
                .await,
            "The fields could not be read",
        )?);
        // As JavaScript finds the one after a field that is not there: the first.
        let next = labels
            .iter()
            .position(|each| *each == before)
            .map_or(0, |at| at + 1);
        if labels.get(next) == Some(&label) {
            Ok(())
        } else {
            Err(format!("The fields are {labels:?}."))
        }
    })
    .await;
}

// Its kind ---------------------------------------------------------------------

#[given(expr = "the kind {string} is chosen")]
#[when(expr = "the kind {string} is chosen")]
async fn the_kind_is_chosen(world: &mut WebWorld, kind: String) {
    field_of(world, &kind)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be chosen: {failure}"));
}

#[given("the kind of competition is chosen to be a knockout")]
#[when("the kind of competition is chosen to be a knockout")]
async fn the_kind_of_competition_is_chosen_to_be_a_knockout(world: &mut WebWorld) {
    dialog_of(world)
        .locator("#field-kind-knockout")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("A knockout could not be chosen: {failure}"));
}

#[then(expr = "the kind {string} is offered")]
async fn the_kind_is_offered(world: &mut WebWorld, kind: String) {
    opened(world).await;
    let kind_of_field = field_of(world, &kind)
        .get_attribute("type")
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be read: {failure}"));
    assert_eq!(
        kind_of_field.as_deref(),
        Some("radio"),
        "{kind} is not offered as a kind."
    );
}

#[then(expr = "the kind chosen is {string}")]
async fn the_kind_chosen_is(world: &mut WebWorld, kind: String) {
    let world = &*world;
    eventually(world, || async {
        if read(
            field_of(world, &kind).is_checked().await,
            "The kind could not be read",
        )? {
            Ok(())
        } else {
            Err(format!("The kind {kind} is not chosen."))
        }
    })
    .await;
}

// Pressed by its words as much as by its button, so the whole of what can be pressed is measured:
// the label the button is in.
#[then(expr = "the kind {string} is at least {int} pixels tall")]
async fn the_kind_is_at_least_pixels_tall(world: &mut WebWorld, kind: String, pixels: u32) {
    opened(world).await;
    // The label the kind's button is in, measured once it is on the page, since Playwright for
    // Rust does not wait for it before it measures, as Playwright for JavaScript does.
    let label = field_of(world, &kind).locator("xpath=..");
    attached(&label).await;
    let drawn = label
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("The kind {kind} could not be measured: {failure}"))
        .expect("It is not laid out.");
    assert!(
        drawn.height >= f64::from(pixels),
        "It is {} pixels tall.",
        drawn.height
    );
}

// Its tie break ------------------------------------------------------------------

fn tie_break_of(world: &WebWorld) -> Locator {
    field_of(world, "Tie Breaks")
}

async fn tie_breaks_offered(world: &WebWorld) -> Vec<String> {
    trimmed(
        tie_break_of(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The tie breaks could not be read: {failure}")),
    )
}

#[given(expr = "the tie break {string} is chosen")]
#[when(expr = "the tie break {string} is chosen")]
async fn the_tie_break_is_chosen(world: &mut WebWorld, tie_break: String) {
    tie_break_of(world)
        .select_option(SelectOption::Label(tie_break.clone()), None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The tie break {tie_break} could not be chosen: {failure}")
        });
}

#[then(expr = "the tie break {string} is offered")]
async fn the_tie_break_is_offered(world: &mut WebWorld, tie_break: String) {
    opened(world).await;
    let offered = tie_breaks_offered(world).await;
    assert!(offered.contains(&tie_break), "{tie_break} is not offered.");
}

// Found by its place and not by its words, which are in another language where a scenario is
// about the words.
#[when("the box for Advantage is ticked")]
async fn the_box_for_advantage_is_ticked(world: &mut WebWorld) {
    dialog_of(world)
        .locator("#field-advantage")
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The box for Advantage could not be ticked: {failure}"));
}

#[then(expr = "the tie break {string} is not offered")]
async fn the_tie_break_is_not_offered(world: &mut WebWorld, tie_break: String) {
    opened(world).await;
    let offered = tie_breaks_offered(world).await;
    assert!(!offered.contains(&tie_break), "{tie_break} is offered.");
}

#[then(expr = "the tie break chosen is {string}")]
async fn the_tie_break_chosen_is(world: &mut WebWorld, tie_break: String) {
    let world = &*world;
    eventually(world, || async {
        let select = tie_break_of(world);
        read(
            select
                .wait_for(
                    WaitForOptions::builder()
                        .state(WaitForState::Attached)
                        .timeout(500.0)
                        .build(),
                )
                .await,
            "The tie breaks are not on the page",
        )?;
        let chosen: String = read(
            select
                .evaluate(
                    "(select) => select.selectedOptions[0]?.textContent ?? ''",
                    (),
                )
                .await,
            "The tie break could not be read",
        )?;
        if chosen.trim() == tie_break {
            Ok(())
        } else {
            Err(format!("The tie break chosen is {chosen:?}."))
        }
    })
    .await;
}

// Its places ----------------------------------------------------------------------

fn places_of(world: &WebWorld) -> Locator {
    field_of(world, "Places")
}

async fn places_offered(world: &WebWorld) -> Vec<String> {
    trimmed(
        places_of(world)
            .locator("option")
            .all_inner_texts()
            .await
            .unwrap_or_else(|failure| panic!("The places could not be read: {failure}")),
    )
}

#[given(expr = "{int} places are chosen")]
#[when(expr = "{int} places are chosen")]
async fn places_are_chosen(world: &mut WebWorld, places: u32) {
    places_of(world)
        .select_option(SelectOption::Label(places.to_string()), None)
        .await
        .unwrap_or_else(|failure| panic!("{places} places could not be chosen: {failure}"));
}

#[then(expr = "{int} places are offered")]
async fn places_are_offered(world: &mut WebWorld, places: u32) {
    assert!(
        places_offered(world).await.contains(&places.to_string()),
        "{places} places are not offered."
    );
}

#[then(expr = "{int} numbers of places are offered")]
async fn numbers_of_places_are_offered(world: &mut WebWorld, count: usize) {
    let offered = places_offered(world).await;
    assert_eq!(offered.len(), count, "The places offered are {offered:?}.");
}

#[then(expr = "the places chosen are {int}")]
async fn the_places_chosen_are(world: &mut WebWorld, places: u32) {
    let world = &*world;
    let wanted = places.to_string();
    eventually(world, || async {
        let chosen = read(
            places_of(world).input_value(None).await,
            "The places could not be read",
        )?;
        if chosen == wanted {
            Ok(())
        } else {
            Err(format!("The places chosen are {chosen}."))
        }
    })
    .await;
}

// Its rounds ----------------------------------------------------------------------

// The group the rounds are asked for in, found as a screen reader finds it: a group, by the words
// it is named with.
fn rounds_under(world: &WebWorld, heading: &str) -> Locator {
    dialog_of(world).get_by_role(AriaRole::Group, Some(exact_role(heading)))
}

#[then(expr = "the rounds are asked for under {string}")]
async fn the_rounds_are_asked_for_under(world: &mut WebWorld, heading: String) {
    let world = &*world;
    eventually(world, || async {
        let rounds =
            count_of(&rounds_under(world, &heading).get_by_role(AriaRole::Textbox, None)).await?;
        if rounds == 3 {
            Ok(())
        } else {
            Err(format!("The rounds are not asked for under {heading}."))
        }
    })
    .await;
}

// The round in that place among the rounds, in the order a reader meets them, is the field named
// `name`: one element found both ways, which is what both locators together find.
#[then(expr = "round {int} is asked for as {string}")]
async fn round_is_asked_for_as(world: &mut WebWorld, round: i32, name: String) {
    let world = &*world;
    eventually(world, || async {
        let in_place = dialog_of(world)
            .locator(".field-best-ofs input")
            .nth(round - 1);
        if count_of(&in_place.and_(&field_of(world, &name))).await? == 1 {
            Ok(())
        } else {
            Err(format!("Round {round} is not asked for as {name}."))
        }
    })
    .await;
}

// What it says -----------------------------------------------------------------------

#[given(expr = "a name of {int} characters is typed as the {string}")]
#[when(expr = "a name of {int} characters is typed as the {string}")]
async fn a_name_of_characters_is_typed_as_the(world: &mut WebWorld, count: usize, label: String) {
    field_of(world, &label)
        .fill(&"a".repeat(count), None)
        .await
        .unwrap_or_else(|failure| panic!("The name could not be typed: {failure}"));
}

#[then(expr = "the competition dialog says {string} was added")]
async fn the_competition_dialog_says_was_added(world: &mut WebWorld, name: String) {
    says_was_added(world, &name).await;
}

#[then("the competition dialog says nothing was added")]
async fn the_competition_dialog_says_nothing_was_added(world: &mut WebWorld) {
    says_nothing_was_added(world).await;
}

// A status is read out when what it says changes, without the reader being taken to it.
#[then("what the competition dialog says about what was added is announced")]
async fn what_the_competition_dialog_says_is_announced(world: &mut WebWorld) {
    says_something(world).await;
}

#[given("the way to add a competition is pressed")]
#[when("the way to add a competition is pressed")]
async fn the_way_to_add_a_competition_is_pressed(world: &mut WebWorld) {
    tab_panel(world)
        .locator("section > p button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The way to add a competition could not be pressed: {failure}")
        });
}

// Edit is the first a manager is offered on a competition, and is found by its place rather than
// its name, which is in the reader's language.
#[given(expr = "the way to edit the competition {string} is pressed")]
#[when(expr = "the way to edit the competition {string} is pressed")]
async fn the_way_to_edit_the_competition_is_pressed(world: &mut WebWorld, name: String) {
    tab_panel(world)
        .locator("ul[data-listed] > .listed-item")
        .filter(
            FilterOptions::default().has(
                world
                    .page()
                    .locator(format!(".listed-name >> {}", exactly(&name))),
            ),
        )
        .locator(".listed-options button")
        .first()
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way to edit {name} could not be pressed: {failure}"));
}

#[given(expr = "{string} is typed into the competition's name")]
#[when(expr = "{string} is typed into the competition's name")]
async fn is_typed_into_the_competitions_name(world: &mut WebWorld, words: String) {
    dialog_of(world)
        .locator("#field-name")
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

#[then("every word in the competition dialog is in the test locale")]
async fn every_word_in_the_competition_dialog_is_in_the_test_locale(world: &mut WebWorld) {
    opened(world).await;
    all_marked(world, OPEN, &[]).await;
}

// The competition's name is filled into what the dialog says, and read inside its marks with it.
#[then("every word in the competition dialog but the competition's name is in the test locale")]
async fn every_word_in_the_competition_dialog_but_the_competitions_name(world: &mut WebWorld) {
    says_something(world).await;
    all_marked(world, OPEN, &[]).await;
}

// What is said above the fields, about no one of them, by its code. The score dialog says it the
// same way, so the one step reads either.
#[then(regex = r#"^the (?:competition|score) dialog says "([^"]*)" above the fields$"#)]
async fn the_dialog_says_above_the_fields(world: &mut WebWorld, code: String) {
    let world = &*world;
    eventually(world, || async {
        let refused = attribute_within(
            &dialog_of(world).locator(".dialog-problems"),
            "data-refused",
            500.0,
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

async fn competitions_of(world: &WebWorld, tournament: &str) -> Vec<KeptCompetition> {
    kept_of(world, tournament).await.competitions
}

// The competition of `tournament` called `name`, as it is kept now.
async fn shape_of(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptCompetition, String> {
    competitions_of(world, tournament)
        .await
        .into_iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no competition {name}."))
}

async fn rules_of(world: &WebWorld, tournament: &str, name: &str) -> Result<KeptRules, String> {
    Ok(shape_of(world, tournament, name).await?.rules)
}

fn compared<T: PartialEq + Debug>(found: &T, wanted: &T, what: &str) -> Result<(), String> {
    if found == wanted {
        Ok(())
    } else {
        Err(format!("{what} is {found:?}, and not {wanted:?}."))
    }
}

// What the rules of a competition say, once they say what the scenario says: the tab settled, then
// asked again until they do.
async fn rule_is<T: PartialEq + Debug>(
    world: &WebWorld,
    tournament: &str,
    name: &str,
    rule: impl Fn(&KeptRules) -> T,
    wanted: T,
    what: &str,
) {
    eventually(world, || async {
        let rules = rules_of(world, tournament, name).await?;
        compared(&rule(&rules), &wanted, what)
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" (is|is not) played under handicap$"#)]
async fn the_competition_is_played_under_handicap(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    is: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.handicap,
        is == "is",
        "Whether it is played under handicap",
    )
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" (allows|does not allow) drawn results$"#)]
async fn the_competition_allows_drawn_results(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    allows: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.draws_allowed,
        allows == "allows",
        "Whether it allows drawn results",
    )
    .await;
}

#[then(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" (counts|does not count) towards the world rankings$"#
)]
async fn the_competition_counts_towards_the_world_rankings(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    counts: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.world_rankings,
        counts == "counts",
        "Whether it counts towards the world rankings",
    )
    .await;
}

// The kind as the site keeps it, which is how a step names it in lower case.
fn kind_name(kind: KeptKind) -> &'static str {
    match kind {
        KeptKind::Block => "block",
        KeptKind::Knockout => "knockout",
        KeptKind::Swiss => "swiss",
        KeptKind::Test => "test",
    }
}

/// A knockout's draw: its places, and each round's best of.
struct Draw {
    places: Option<i64>,
    rounds: Vec<i64>,
}

// A knockout's draw, where the competition is one.
async fn draw_of(world: &WebWorld, tournament: &str, name: &str) -> Result<Draw, String> {
    let shape = shape_of(world, tournament, name).await?;
    if shape.kind != KeptKind::Knockout {
        return Err(format!("{name} is a {}.", kind_name(shape.kind)));
    }
    Ok(Draw {
        places: shape.places,
        rounds: shape.draw_rounds.unwrap_or_default(),
    })
}

#[then(expr = "{string} has the competition {string}")]
async fn has_the_competition(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        shape_of(world, &tournament, &name).await.map(|_| ())
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no competitions")]
async fn has_no_competitions(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let all = competitions_of(world, &tournament).await;
        if all.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} competitions.", all.len()))
        }
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" is a (block|knockout|Swiss)$"#)]
async fn the_competition_is_a(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    kind: String,
) {
    let world = &*world;
    let wanted = kind.to_lowercase();
    eventually(world, || async {
        let shape = shape_of(world, &tournament, &name).await?;
        compared(&kind_name(shape.kind), &wanted.as_str(), "Its kind")
    })
    .await;
}

#[then(expr = "each match of the competition {string} of {string} is the best of {int}")]
async fn each_match_of_the_competition_is_the_best_of(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    games: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = shape_of(world, &tournament, &name).await?;
        if shape.kind == KeptKind::Knockout {
            return Err(format!("{name} is a knockout."));
        }
        compared(&shape.best_of, &Some(games), "Its best of")
    })
    .await;
}

// A block's shape, where the competition is one.
async fn block_of(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptCompetition, String> {
    let shape = shape_of(world, tournament, name).await?;
    if shape.kind == KeptKind::Block {
        Ok(shape)
    } else {
        Err(format!("{name} is a {}.", kind_name(shape.kind)))
    }
}

#[then(expr = "the competition {string} of {string} is played in {int} round(s)")]
async fn the_competition_is_played_in_rounds(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    rounds: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = block_of(world, &tournament, &name).await?;
        compared(&shape.rounds, &Some(rounds), "Its rounds")
    })
    .await;
}

#[then(expr = "the competition {string} of {string} goes by the tie break {string}")]
async fn the_competition_goes_by_the_tie_break(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = block_of(world, &tournament, &name).await?;
        compared(
            &shape.tie_break.as_deref(),
            &Some(code.as_str()),
            "Its tie break",
        )
    })
    .await;
}

#[then(expr = "the knockout {string} of {string} has {int} places")]
async fn the_knockout_has_places(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    places: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let draw = draw_of(world, &tournament, &name).await?;
        compared(&draw.places, &Some(places), "Its places")
    })
    .await;
}

#[then(
    regex = r#"^the (first|second) round of the knockout "([^"]*)" of "([^"]*)" is the best of (\d+)$"#
)]
async fn the_round_of_the_knockout_is_the_best_of(
    world: &mut WebWorld,
    round: String,
    name: String,
    tournament: String,
    games: i64,
) {
    let world = &*world;
    let place = usize::from(round != "first");
    eventually(world, || async {
        let rounds = draw_of(world, &tournament, &name).await?.rounds;
        if rounds.get(place) == Some(&games) {
            Ok(())
        } else {
            Err(format!(
                "The rounds are the best of {}.",
                rounds
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" has a maximum of (\d+) hoops$"#)]
async fn the_competition_has_a_maximum_of_hoops(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    hoops: i64,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.maximum_hoops,
        Some(hoops),
        "Its maximum of hoops",
    )
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" has no maximum number of hoops$"#)]
async fn the_competition_has_no_maximum_number_of_hoops(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.maximum_hoops,
        None,
        "Its maximum of hoops",
    )
    .await;
}

// The dialog that adds a losers knockout, open over this one, which is the last of the open
// dialogs.
fn over_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN).last()
}

#[then(expr = "the competition dialog offers {string}")]
async fn the_competition_dialog_offers(world: &mut WebWorld, button: String) {
    opened(world).await;
    dialog_of(world)
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The competition dialog never offered {button}: {failure}")
        });
}

#[then(expr = "the competition dialog does not offer {string}")]
async fn the_competition_dialog_does_not_offer(world: &mut WebWorld, button: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let offered =
            count_of(&dialog_of(world).get_by_role(AriaRole::Button, Some(exact_role(&button))))
                .await?;
        if offered == 0 {
            Ok(())
        } else {
            Err(format!("The competition dialog offers {button}."))
        }
    })
    .await;
}

// Given and When alike: the features say it both ways.
#[given(expr = "{string} is pressed in the competition dialog")]
#[when(expr = "{string} is pressed in the competition dialog")]
async fn is_pressed_in_the_competition_dialog(world: &mut WebWorld, button: String) {
    dialog_of(world)
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
}

async fn title_of(found: &Locator) -> Result<String, String> {
    Ok(read(
        found.locator(".dialog-title").inner_text().await,
        "The title could not be read",
    )?
    .trim()
    .to_owned())
}

#[then(expr = "the dialog open over the competition dialog is titled {string}")]
async fn the_dialog_open_over_the_competition_dialog_is_titled(
    world: &mut WebWorld,
    title: String,
) {
    let world = &*world;
    eventually(world, || async {
        let open = count_of(&world.page().locator(OPEN)).await?;
        if open != 2 {
            return Err(format!("{open} dialogs are open."));
        }
        compared(&title_of(&over_of(world)).await?, &title, "Its title")
    })
    .await;
}

#[given(expr = "{string} is typed in the losers dialog")]
#[when(expr = "{string} is typed in the losers dialog")]
async fn is_typed_in_the_losers_dialog(world: &mut WebWorld, name: String) {
    over_of(world)
        .locator("input[type=text]")
        .fill(&name, None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be typed: {failure}"));
}

// The button's words read as a pattern, and not escaped.
#[given(expr = "{string} is pressed in the losers dialog")]
#[when(expr = "{string} is pressed in the losers dialog")]
async fn is_pressed_in_the_losers_dialog(world: &mut WebWorld, button: String) {
    over_of(world)
        .locator(".dialog-buttons button")
        .locator(format!(
            "internal:has-text={}",
            pattern_in_selector(&format!("^{button}$"))
        ))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed: {failure}"));
    // Add closes it once the knockout is kept, so what follows is not read before then.
    world
        .page()
        .locator(OPEN)
        .nth(1)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The losers dialog stayed open: {failure}"));
}

#[then("the competition dialog is the only dialog open")]
async fn the_competition_dialog_is_the_only_dialog_open(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let open = count_of(&world.page().locator(OPEN)).await?;
        if open != 1 {
            return Err(format!("{open} dialogs are open."));
        }
        compared(
            &title_of(&dialog_of(world)).await?.as_str(),
            &"Edit Competition",
            "Its title",
        )
    })
    .await;
}

#[then(expr = "the knockout {string} of {string} takes the losers of the first round of {string}")]
async fn the_knockout_takes_the_losers_of_the_first_round_of(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    from: String,
) {
    let world = &*world;
    eventually(world, || async {
        let all = competitions_of(world, &tournament).await;
        let found = all.iter().find(|each| each.name == name);
        let source = all.iter().find(|each| each.name == from);
        let (Some(found), Some(source)) = (found, source) else {
            return Err(format!(
                "The competitions are {:?}.",
                all.iter().map(|each| &each.name).collect::<Vec<_>>()
            ));
        };
        if found.kind != KeptKind::Knockout {
            return Err(format!("{name} is a {}.", kind_name(found.kind)));
        }
        let losers_of = found
            .losers_of
            .as_ref()
            .ok_or_else(|| format!("{name} takes no losers."))?;
        compared(
            &losers_of.competition_id,
            &source.id,
            "The knockout it takes the losers of",
        )?;
        compared(&losers_of.round, &0, "The round it takes the losers of")
    })
    .await;
}

// The losers knockouts asked for while adding a knockout, listed in the dialog.
fn asked_of(world: &WebWorld) -> Locator {
    dialog_of(world).locator(r#"[data-listed="losers-asked"] .listed-item"#)
}

#[then(
    regex = r#"^the competition dialog (lists|does not list) the losers knockout "([^"]*)"(?: for "([^"]*)")?$"#
)]
async fn the_competition_dialog_lists_the_losers_knockout(
    world: &mut WebWorld,
    lists: String,
    name: String,
    round: String,
) {
    opened(world).await;
    let world = &*world;
    let listed = lists == "lists";
    let spaces = Regex::new(r"\s+").expect("the pattern");
    eventually(world, || async {
        let rows: Vec<String> = read(
            asked_of(world).all_inner_texts().await,
            "The losers knockouts could not be read",
        )?
        .iter()
        .map(|each| spaces.replace_all(each, " ").trim().to_owned())
        .collect();
        let found = rows
            .iter()
            .any(|row| row.starts_with(&name) && row.contains(&round));
        if found == listed {
            Ok(())
        } else {
            Err(format!("Listed: {rows:?}"))
        }
    })
    .await;
}

#[given(expr = "{string} is chosen as the round of the losers knockout asked for")]
#[when(expr = "{string} is chosen as the round of the losers knockout asked for")]
async fn is_chosen_as_the_round_of_the_losers_knockout(world: &mut WebWorld, round: String) {
    over_of(world)
        .locator("select")
        .select_option(SelectOption::Label(round.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{round} could not be chosen: {failure}"));
}

#[given(expr = "{string} is pressed on the losers knockout {string}")]
#[when(expr = "{string} is pressed on the losers knockout {string}")]
async fn is_pressed_on_the_losers_knockout(world: &mut WebWorld, button: String, name: String) {
    asked_of(world)
        .filter(FilterOptions::default().has_text(name.as_str()))
        .get_by_role(AriaRole::Button, Some(exact_role(&button)))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{button} could not be pressed on {name}: {failure}"));
}

#[then(expr = "the tournament {string} has only the competition {string}")]
async fn the_tournament_has_only_the_competition(
    world: &mut WebWorld,
    tournament: String,
    name: String,
) {
    let world = &*world;
    let wanted = vec![name];
    eventually(world, || async {
        let names: Vec<String> = competitions_of(world, &tournament)
            .await
            .into_iter()
            .map(|each| each.name)
            .collect();
        compared(&names, &wanted, "Its competitions")
    })
    .await;
}

async fn places_can_be_chosen(world: &WebWorld, can: bool) {
    opened(world).await;
    eventually(world, || async {
        let enabled = read(
            places_of(world).is_enabled().await,
            "The places could not be read",
        )?;
        if enabled == can {
            Ok(())
        } else {
            Err(format!(
                "The places {} be chosen.",
                if enabled { "can" } else { "cannot" }
            ))
        }
    })
    .await;
}

#[then("the places cannot be chosen")]
async fn the_places_cannot_be_chosen(world: &mut WebWorld) {
    places_can_be_chosen(world, false).await;
}

#[then("the places can be chosen")]
async fn the_places_can_be_chosen(world: &mut WebWorld) {
    places_can_be_chosen(world, true).await;
}
