//! The score dialog (`modal_dialogs/score_modal_dialog/`), open over a competition's Scores tab.
//! What finds a field by its label, types into it, and reads what was refused beside it is shared
//! with the admin's other forms and dialogs; what reads a modal dialog is shared with the player
//! dialog. These are what the score dialog adds: choosing the winner and the loser, and where the
//! parts of a result sit.
use cucumber::{given, then, when};
use playwright_rs::protocol::{SelectOption, WaitForOptions, WaitForState};
use playwright_rs::{AriaRole, BoundingBox, Locator};
use regex::Regex;
use tokio::sync::oneshot;

use crate::support::browsing::matching::exact_role;
use crate::support::browsing::page_reads::{attached, attribute_within, read, trimmed};
use crate::support::locales::marks::{none_stray, unmarked_within};
use crate::support::on_pages::modal_dialog::{self, dialog_of, field_of, status};
use crate::support::on_pages::tournament_page::eventually;
use crate::support::running::server_error::{A_SERVER_ERROR, AN_EMPTY_REPLY, answer_next_get};
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

async fn opened(world: &WebWorld) -> Locator {
    modal_dialog::opened(world).await;
    dialog_of(world)
}

// The players offered, without the choice of nobody each begins on, once they have arrived, which
// takes a moment after the dialog opens.
async fn offered(world: &WebWorld, label: &str) -> Result<Vec<String>, String> {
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
        "Nobody has arrived to be offered",
    )?;
    let mut all = trimmed(read(
        field_of(world, label)
            .locator("option")
            .all_inner_texts()
            .await,
        "The choices could not be read",
    )?);
    all.retain(|name| !name.is_empty());
    Ok(all)
}

async fn offering(world: &WebWorld, label: &str, name: &str) {
    eventually(world, || async {
        let all = offered(world, label).await?;
        if all.iter().any(|each| each == name) {
            Ok(())
        } else {
            Err(format!("{label} offers {all:?}."))
        }
    })
    .await;
}

#[given(expr = "{string} is chosen as the {string}")]
#[when(expr = "{string} is chosen as the {string}")]
async fn is_chosen_as_the(world: &mut WebWorld, name: String, label: String) {
    offering(world, &label, &name).await;
    field_of(world, &label)
        .select_option(SelectOption::Label(name.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be chosen as the {label}: {failure}"));
}

// Whether a game corrected lets its players be chosen again, which is whether their drop-downs
// can be used.
#[then(regex = r#"^"([^"]*)" (can|cannot) be changed$"#)]
async fn can_be_changed(world: &mut WebWorld, label: String, said: String) {
    let world = &*world;
    let can = said == "can";
    eventually(world, || async {
        let enabled = read(
            field_of(world, &label).is_enabled().await,
            "The field could not be read",
        )?;
        if enabled == can {
            Ok(())
        } else {
            Err(format!(
                "{label} {} be changed.",
                if enabled { "can" } else { "cannot" }
            ))
        }
    })
    .await;
}

#[then(expr = "the {string} chosen is {string}")]
async fn the_chosen_is(world: &mut WebWorld, label: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let chosen = read(
            field_of(world, &label)
                .locator("option:checked")
                .inner_text()
                .await,
            "The choice could not be read",
        )?;
        if chosen.trim() == name {
            Ok(())
        } else {
            Err(format!("The {label} chosen is {chosen:?}."))
        }
    })
    .await;
}

#[given(expr = "{string} is emptied")]
#[when(expr = "{string} is emptied")]
async fn is_emptied(world: &mut WebWorld, label: String) {
    let field = field_of(world, &label);
    attached(&field).await;
    let tag: String = field
        .evaluate("(element) => element.tagName", ())
        .await
        .unwrap_or_else(|failure| panic!("{label} could not be read: {failure}"));
    if tag == "SELECT" {
        field
            .select_option(SelectOption::Value(String::new()), None)
            .await
            .unwrap_or_else(|failure| panic!("{label} could not be emptied: {failure}"));
    } else {
        field
            .fill("", None)
            .await
            .unwrap_or_else(|failure| panic!("{label} could not be emptied: {failure}"));
    }
}

// An Advantage game's hoops and target, each side's the same two words, so a field is found by
// whose it is and which: the winner's "Hoops". By its id, which says both, since the words are the
// same on each side. Written out in each step's pattern as (winner|loser)'s "(Hoops|Target)",
// since a pattern is a literal here and cannot be put together from parts.
fn number_field_of(world: &WebWorld, side: &str, which: &str) -> Locator {
    dialog_of(world).locator(format!("#field-{side}{which}"))
}

// The box a field is drawn in, which is what is pressed and what sits on a line.
fn number_box_of(world: &WebWorld, side: &str, which: &str) -> Locator {
    dialog_of(world).locator(format!("label.field-box:has(#field-{side}{which})"))
}

#[given(regex = r#"^"([^"]*)" is typed as the (winner|loser)'s "(Hoops|Target)"$"#)]
#[when(regex = r#"^"([^"]*)" is typed as the (winner|loser)'s "(Hoops|Target)"$"#)]
async fn is_typed_as_the_sides(world: &mut WebWorld, words: String, side: String, which: String) {
    number_field_of(world, &side, &which)
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

#[given(regex = r#"^the (winner|loser)'s "(Hoops|Target)" is emptied$"#)]
#[when(regex = r#"^the (winner|loser)'s "(Hoops|Target)" is emptied$"#)]
async fn the_sides_is_emptied(world: &mut WebWorld, side: String, which: String) {
    number_field_of(world, &side, &which)
        .fill("", None)
        .await
        .unwrap_or_else(|failure| panic!("The {side}'s {which} could not be emptied: {failure}"));
}

#[then(regex = r#"^the (winner|loser)'s "(Hoops|Target)" says "([^"]*)"$"#)]
async fn the_sides_says(world: &mut WebWorld, side: String, which: String, words: String) {
    let world = &*world;
    eventually(world, || async {
        let says = read(
            number_field_of(world, &side, &which)
                .input_value(None)
                .await,
            "The field could not be read",
        )?;
        if says == words {
            Ok(())
        } else {
            Err(format!("The {side}'s {which} says {says:?}."))
        }
    })
    .await;
}

#[then(regex = r#"^the score dialog asks for the (winner|loser)'s "(Hoops|Target)"$"#)]
async fn the_score_dialog_asks_for_the_sides(world: &mut WebWorld, side: String, which: String) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        match read(
            number_field_of(world, &side, &which).count().await,
            "The field could not be counted",
        )? {
            1 => Ok(()),
            _ => Err(format!("The dialog does not ask for the {side}'s {which}.")),
        }
    })
    .await;
}

// Read from what the field is described by, as a screen reader reads it out with it, so that a
// refusal said somewhere else does not count.
#[then(regex = r#"^the (winner|loser)'s "(Hoops|Target)" is refused with "([^"]*)"$"#)]
async fn the_sides_is_refused_with(
    world: &mut WebWorld,
    side: String,
    which: String,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let described = read(
            number_field_of(world, &side, &which)
                .get_attribute("aria-describedby")
                .await,
            "The field could not be read",
        )?
        .ok_or_else(|| format!("Nothing is said beside the {side}'s {which}."))?;
        let mut codes = Vec::new();
        for id in described.split(' ') {
            if let Some(refused) = attribute_within(
                &world.page().locator(format!("#{id}")),
                "data-refused",
                500.0,
            )
            .await?
            {
                codes.push(refused);
            }
        }
        let refused = codes.join(" ");
        if refused.split(' ').any(|each| each == code) {
            Ok(())
        } else {
            Err(format!("The {side}'s {which} is refused with {refused}."))
        }
    })
    .await;
}

async fn box_of(found: &Locator, what: &str) -> Result<BoundingBox, String> {
    read(found.bounding_box().await, "It could not be measured")?.ok_or_else(|| what.to_owned())
}

#[then(regex = r#"^the (winner|loser)'s "(Hoops|Target)" is at least (\d+) pixels tall$"#)]
async fn the_sides_is_at_least_pixels_tall(
    world: &mut WebWorld,
    side: String,
    which: String,
    least: f64,
) {
    let world = &*world;
    eventually(world, || async {
        let found = box_of(
            &number_box_of(world, &side, &which),
            "The field is not drawn.",
        )
        .await?;
        if found.height >= least {
            Ok(())
        } else {
            Err(format!("It is {} pixels tall.", found.height))
        }
    })
    .await;
}

#[when(regex = r#"^the (winner|loser)'s "(Hoops|Target)" is given the focus$"#)]
async fn the_sides_is_given_the_focus(world: &mut WebWorld, side: String, which: String) {
    number_field_of(world, &side, &which)
        .focus()
        .await
        .unwrap_or_else(|failure| {
            panic!("The {side}'s {which} could not be given the focus: {failure}")
        });
}

// A label too long for its field is drawn with an ellipsis, which changes none of its words, so
// it is the room its words need against the room it has that says whether it is cut short.
async fn label_shown_in_full(world: &WebWorld, field: Locator) {
    let label = field.locator(".field-label");
    eventually(world, || async {
        let (needed, given): (f64, f64) = read(
            label
                .evaluate(
                    "(element) => [element.scrollWidth, element.clientWidth]",
                    (),
                )
                .await,
            "The label could not be measured",
        )?;
        // A label that is not drawn has no width to be cut short, and would pass as shown.
        if given > 0.0 && needed <= given {
            Ok(())
        } else {
            Err(format!("It needs {needed} pixels and has {given}."))
        }
    })
    .await;
}

#[then(regex = r#"^the label of the (winner|loser)'s "(Hoops|Target)" is shown in full$"#)]
async fn the_label_of_the_sides_is_shown_in_full(
    world: &mut WebWorld,
    side: String,
    which: String,
) {
    label_shown_in_full(world, number_box_of(world, &side, &which)).await;
}

#[then(regex = r"^the label of the (winner|loser)'s player is shown in full$")]
async fn the_label_of_the_sides_player_is_shown_in_full(world: &mut WebWorld, side: String) {
    let player = dialog_of(world).locator(format!("label.field-box:has(#field-{side})"));
    label_shown_in_full(world, player).await;
}

// Clear of the ring drawn round the player while it has the focus as well as of its box, which
// stands five pixels outside it: a label drawn over the ring breaks it.
#[then(
    regex = r#"^the label of the (winner|loser)'s "(Hoops|Target)" is clear of the (winner|loser)'s player$"#
)]
async fn the_label_of_the_sides_is_clear_of_the_player(
    world: &mut WebWorld,
    side: String,
    which: String,
    above: String,
) {
    const RING: f64 = 5.0;
    let world = &*world;
    eventually(world, || async {
        let label = box_of(
            &number_box_of(world, &side, &which).locator(".field-label"),
            "The label is not drawn.",
        )
        .await?;
        let player = box_of(
            &dialog_of(world).locator(format!("label.field-box:has(#field-{above})")),
            "The player is not drawn.",
        )
        .await?;
        let ends = player.y + player.height + RING;
        if label.y >= ends {
            Ok(())
        } else {
            Err(format!(
                "The label begins at {} and the player ends at {ends}.",
                label.y
            ))
        }
    })
    .await;
}

#[then(regex = r#"^the (winner|loser)'s "Hoops" is as wide as the (winner|loser)'s "Target"$"#)]
async fn the_sides_hoops_is_as_wide_as_the_target(
    world: &mut WebWorld,
    side: String,
    other: String,
) {
    let world = &*world;
    eventually(world, || async {
        let hoops = box_of(
            &number_box_of(world, &side, "Hoops"),
            "The hoops are not drawn.",
        )
        .await?
        .width;
        let target = box_of(
            &number_box_of(world, &other, "Target"),
            "The target is not drawn.",
        )
        .await?
        .width;
        if (hoops - target).abs() < 1.0 {
            Ok(())
        } else {
            Err(format!("They are {hoops} and {target} pixels wide."))
        }
    })
    .await;
}

// A side's three fields share a line when each's box spans the same height as the others', as a
// row of a grid does; one that wrapped would be below.
#[then(regex = r"^the (winner|loser)'s player, hoops and target are on one line$")]
async fn the_sides_player_hoops_and_target_are_on_one_line(world: &mut WebWorld, side: String) {
    let world = &*world;
    eventually(world, || async {
        let tops = [
            box_of(
                &dialog_of(world).locator(format!("label.field-box:has(#field-{side})")),
                "A field is not drawn.",
            )
            .await?
            .y,
            box_of(
                &number_box_of(world, &side, "Hoops"),
                "A field is not drawn.",
            )
            .await?
            .y,
            box_of(
                &number_box_of(world, &side, "Target"),
                "A field is not drawn.",
            )
            .await?
            .y,
        ];
        let highest = tops.iter().copied().fold(f64::INFINITY, f64::min);
        let lowest = tops.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if lowest - highest < 4.0 {
            Ok(())
        } else {
            Err(format!("The fields are at {tops:?}."))
        }
    })
    .await;
}

// By the fields' own ids, where the reader's language names them otherwise.
#[given(regex = r#"^"([^"]*)" is chosen as the (winner|loser) in the score dialog$"#)]
#[when(regex = r#"^"([^"]*)" is chosen as the (winner|loser) in the score dialog$"#)]
async fn is_chosen_as_the_winner_in_the_score_dialog(
    world: &mut WebWorld,
    name: String,
    part: String,
) {
    let field = dialog_of(world).locator(format!("#field-{part}"));
    let world = &*world;
    eventually(world, || async {
        let all = read(
            field.locator("option").all_inner_texts().await,
            "The choices could not be read",
        )?;
        if all.iter().any(|each| each.trim() == name) {
            Ok(())
        } else {
            Err(format!("The {part} offers {all:?}."))
        }
    })
    .await;
    field
        .select_option(SelectOption::Label(name.clone()), None)
        .await
        .unwrap_or_else(|failure| panic!("{name} could not be chosen as the {part}: {failure}"));
}

#[given(regex = r#"^"([^"]*)" is typed as the (winner|loser)'s score in the score dialog$"#)]
#[when(regex = r#"^"([^"]*)" is typed as the (winner|loser)'s score in the score dialog$"#)]
async fn is_typed_as_the_winners_score_in_the_score_dialog(
    world: &mut WebWorld,
    words: String,
    part: String,
) {
    dialog_of(world)
        .locator(format!("#field-{part}Score"))
        .fill(&words, None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be typed: {failure}"));
}

// The next time the dialog asks for the competition's players, answered as an error of the site's
// is, with no code of its own. Once only, as the dialog asks when it opens. The competition is not
// named: the dialog is the only page open, and so the only one to ask.
fn players_asked() -> Regex {
    Regex::new(r"/competitions/[^/]+/players$").expect("the pattern")
}

#[given("the competition's players are answered with a server error")]
async fn the_competitions_players_are_answered_with_a_server_error(world: &mut WebWorld) {
    answer_next_get(world, players_asked(), A_SERVER_ERROR, None).await;
}

#[given("the competition's players are answered with a reply that has none")]
async fn the_competitions_players_are_answered_with_a_reply_that_has_none(world: &mut WebWorld) {
    answer_next_get(world, players_asked(), AN_EMPTY_REPLY, None).await;
}

/// What lets the answer through, kept for the step that does, since the scenario has things to do
/// between the dialog asking and being answered.
#[derive(Default)]
struct LetThrough(Option<oneshot::Sender<()>>);

#[given("the competition's players are held back and then answered with a server error")]
async fn the_competitions_players_are_held_back(world: &mut WebWorld) {
    let (release, held_back) = oneshot::channel();
    world.keep(LetThrough(Some(release)));
    answer_next_get(world, players_asked(), A_SERVER_ERROR, Some(held_back)).await;
}

#[when("the players held back are let through")]
async fn the_players_held_back_are_let_through(world: &mut WebWorld) {
    let release = world
        .kept_mut::<LetThrough>()
        .0
        .take()
        .expect("No players were held back.");
    // Sent to an answer that has already gone, it is nothing to let through.
    let _ = release.send(());
}

#[given(expr = "{string} is offered as the {string}")]
#[then(expr = "{string} is offered as the {string}")]
async fn is_offered_as_the(world: &mut WebWorld, name: String, label: String) {
    offering(world, &label, &name).await;
}

#[then(expr = "{string} is not offered as the {string}")]
async fn is_not_offered_as_the(world: &mut WebWorld, name: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world, &label).await?;
        if all.is_empty() {
            Err("Nobody is offered yet.".to_owned())
        } else if all.contains(&name) {
            Err(format!("{label} offers {all:?}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(expr = "{string} is offered before {string} as the {string}")]
async fn is_offered_before_as_the(world: &mut WebWorld, one: String, other: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world, &label).await?;
        let first = all.iter().position(|each| *each == one);
        let second = all.iter().position(|each| *each == other);
        match (first, second) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("They are offered as {all:?}.")),
        }
    })
    .await;
}

#[then(expr = "the first choice offered as the {string} is nobody")]
async fn the_first_choice_offered_as_the_is_nobody(world: &mut WebWorld, label: String) {
    opened(world).await;
    assert_eq!(
        field_of(world, &label)
            .locator("option")
            .first()
            .get_attribute("value")
            .await
            .unwrap_or_else(|failure| panic!("The choices could not be read: {failure}")),
        Some(String::new())
    );
}

// Asked once the players have arrived, since until then the drop-down has no choice of nobody for
// want of having anything at all.
#[then(expr = "nobody is not offered as the {string}")]
async fn nobody_is_not_offered_as_the(world: &mut WebWorld, label: String) {
    {
        let world = &*world;
        eventually(world, || async {
            if offered(world, &label).await?.is_empty() {
                Err("No player has arrived yet.".to_owned())
            } else {
                Ok(())
            }
        })
        .await;
    }
    assert_eq!(
        field_of(world, &label)
            .locator(r#"option[value=""]"#)
            .count()
            .await
            .unwrap_or_else(|failure| panic!("The choices could not be read: {failure}")),
        0,
        "Nobody is offered as the {label}."
    );
}

async fn laid_out(found: &Locator) -> BoundingBox {
    attached(found).await;
    box_of(found, "It is not laid out.")
        .await
        .unwrap_or_else(|failure| panic!("{failure}"))
}

#[then(expr = "the score dialog says {string} between {string} and {string}")]
async fn the_score_dialog_says_between(
    world: &mut WebWorld,
    words: String,
    above: String,
    below: String,
) {
    let dialog = opened(world).await;
    let between = dialog.locator(".score-beat");
    let said = between
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The dialog could not be read: {failure}"));
    assert_eq!(said.trim(), words);
    let top = laid_out(&field_of(world, &above)).await;
    let middle = laid_out(&between).await;
    let bottom = laid_out(&field_of(world, &below)).await;
    assert!(
        top.y + top.height <= middle.y,
        "{words} is not below {above}."
    );
    assert!(
        middle.y + middle.height <= bottom.y,
        "{words} is not above {below}."
    );
}

// Side by side: on the one row, one beginning below where the other ends nowhere.
#[then(expr = "{string} is beside {string}")]
async fn is_beside(world: &mut WebWorld, one: String, other: String) {
    opened(world).await;
    let first = laid_out(&field_of(world, &one)).await;
    let second = laid_out(&field_of(world, &other)).await;
    assert!(
        first.y < second.y + second.height && second.y < first.y + first.height,
        "{one} is not beside {other}."
    );
}

#[then(expr = "{string} does not bring up a keypad of numbers")]
async fn does_not_bring_up_a_keypad_of_numbers(world: &mut WebWorld, label: String) {
    opened(world).await;
    let field = field_of(world, &label);
    let attribute = async |name: &str| {
        field
            .get_attribute(name)
            .await
            .unwrap_or_else(|failure| panic!("{label} could not be read: {failure}"))
    };
    let mode = attribute("inputmode").await.unwrap_or_default();
    assert!(
        !["numeric", "decimal"].contains(&mode.as_str()),
        "It brings up a keypad of numbers, by its mode {mode}."
    );
    assert_ne!(
        attribute("type").await.as_deref(),
        Some("number"),
        "It is a number field."
    );
}

async fn status_says(world: &WebWorld) -> Result<String, String> {
    read(
        status(world).inner_text().await,
        "What it says could not be read",
    )
}

#[then(expr = "the score dialog says the game {string} won against {string} was added")]
async fn the_score_dialog_says_the_game_won_against_was_added(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let said = status_says(world).await?;
        match (said.find(&winner), said.find(&loser)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("The dialog says {said}.")),
        }
    })
    .await;
}

#[then("the score dialog says no game was added")]
async fn the_score_dialog_says_no_game_was_added(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let said = status_says(world).await?;
        if said.trim().is_empty() {
            Ok(())
        } else {
            Err(format!("The dialog says {said}."))
        }
    })
    .await;
}

// A status is read out when what it says changes, without the reader being taken to it.
#[then("what the score dialog says about the game added is announced")]
async fn what_the_score_dialog_says_about_the_game_added_is_announced(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        if status_says(world).await?.trim().is_empty() {
            Err("The dialog says nothing.".to_owned())
        } else {
            Ok(())
        }
    })
    .await;
}

// The fields of the dialog by the words each is labelled with, in the order the reader comes to
// them, said as the feature says a list: "A", "B" and "C".
#[then(regex = r"^the fields of the score dialog are, in order, (.+)$")]
async fn the_fields_of_the_score_dialog_are_in_order(world: &mut WebWorld, said: String) {
    let expected: Vec<String> = Regex::new(r#""([^"]*)""#)
        .expect("the pattern")
        .captures_iter(&said)
        .map(|each| each[1].to_owned())
        .collect();
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let labels = trimmed(read(
            dialog_of(world)
                .locator(".field-label")
                .all_text_contents()
                .await,
            "The labels could not be read",
        )?);
        if labels == expected {
            Ok(())
        } else {
            Err(format!("The fields are {labels:?}."))
        }
    })
    .await;
}

// The players' names are what the manager typed, and nobody's language; they are offered in the
// dialog's choices, and filled into what it says once a game is added, inside its marks.
#[when("every word in the score dialog but the players' names is in the test locale")]
#[then("every word in the score dialog but the players' names is in the test locale")]
async fn every_word_in_the_score_dialog_but_the_players_names(world: &mut WebWorld) {
    opened(world).await;
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, OPEN, &["select option"]).await;
        none_stray(&stray, "the dialog")
    })
    .await;
}

// The question a score that says walkover is asked, which opens over the score dialog
// (`modal_dialogs/score_modal_dialog/`). Two dialogs are open while it is, so it is found by what
// only it has, and what is pressed in it is pressed in it alone: "Cancel" is on both.
const QUESTION: &str = "dialog[open]:has(.walkover-question)";

fn question_of(world: &WebWorld) -> Locator {
    world.page().locator(QUESTION)
}

async fn asked(world: &WebWorld) -> Locator {
    let question = question_of(world);
    question
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The walkover question is not open: {failure}"));
    question
}

// Given a moment, since it closes once what it was pressed for is done.
async fn gone(world: &WebWorld) {
    question_of(world)
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Detached)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The walkover question is still open: {failure}"));
}

#[then("the walkover question is open")]
async fn the_walkover_question_is_open(world: &mut WebWorld) {
    asked(world).await;
}

#[then("the walkover question is not open")]
async fn the_walkover_question_is_not_open(world: &mut WebWorld) {
    gone(world).await;
}

#[then(expr = "the walkover question names {string}")]
async fn the_walkover_question_names(world: &mut WebWorld, name: String) {
    let said = asked(world)
        .await
        .locator(".dialog-content")
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The question could not be read: {failure}"));
    assert!(said.contains(&name), "It says {said:?}.");
}

#[then(regex = r#"^the walkover question's (first|second|third) button is "([^"]*)"$"#)]
async fn the_walkover_questions_button_is(world: &mut WebWorld, place: String, words: String) {
    let which = match place.as_str() {
        "second" => 1,
        "third" => 2,
        _ => 0,
    };
    let said = asked(world)
        .await
        .locator(".dialog-buttons button")
        .nth(which)
        .inner_text()
        .await
        .unwrap_or_else(|failure| panic!("The question's button could not be read: {failure}"));
    assert_eq!(said.trim(), words);
}

// Pressed, and waited on until the question has gone, which it does once what was pressed is
// done, so that the next step reads what pressing it did.
#[when(expr = "{string} is pressed in the walkover question")]
async fn is_pressed_in_the_walkover_question(world: &mut WebWorld, words: String) {
    asked(world)
        .await
        .get_by_role(AriaRole::Button, Some(exact_role(&words)))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{words} could not be pressed: {failure}"));
    gone(world).await;
    // What it sent has been answered once the dialog beneath is not busy.
    dialog_of(world)
        .locator(r#"form[aria-busy="false"]"#)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The score dialog never settled: {failure}"));
}

#[when("every word in the walkover question but the player's name is in the test locale")]
#[then("every word in the walkover question but the player's name is in the test locale")]
async fn every_word_in_the_walkover_question_but_the_players_name(world: &mut WebWorld) {
    asked(world).await;
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, QUESTION, &[]).await;
        none_stray(&stray, "the question")
    })
    .await;
}

// Sent by its first button, as the dialog is sent as it is (player.steps.rs), but waited on until
// the question is asked rather than until a reply comes, since a score that says walkover sends
// nothing until the reader has chosen.
#[given("the score dialog is sent and asks about a walkover")]
#[when("the score dialog is sent and asks about a walkover")]
async fn the_score_dialog_is_sent_and_asks_about_a_walkover(world: &mut WebWorld) {
    dialog_of(world)
        .locator(r#"button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The score dialog could not be sent: {failure}"));
    asked(world).await;
}
