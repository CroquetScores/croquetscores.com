//! The steps of the features in `cli/export_tournaments/` that check what a file the script wrote
//! says of its tournament.

use super::{export, export_mut};
use crate::accounts::Accounts;
use cucumber::{then, when};

/// What the file `name` of the folder says.
///
/// # Panics
///
/// Where the export was not stood up behind the world, or the file `name` of the folder cannot be
/// read.
pub(super) fn text_of(world: &Accounts, name: &str) -> String {
    std::fs::read_to_string(export(world).folder().join(name))
        .unwrap_or_else(|failure| panic!("{name} could not be read: {failure}"))
}

/// The text itself, and not what it says read as JSON, so that nothing is missed for being under a
/// name the scenario did not think to look at.
///
/// # Panics
///
/// Where the file says `words`; or, as `text_of` does, where no folder for the export was made or
/// the file cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} does not contain {string}")]
fn does_not_contain(world: &mut Accounts, name: String, words: String) {
    let text = text_of(world, &name);
    assert!(!text.contains(&words), "{name} says {words}: {text}");
}

/// Reads the file `name` of the folder as JSON, for the steps that ask what the file last read
/// says.
///
/// # Panics
///
/// Where the file is not JSON; or, as `text_of` does, where no folder for the export was made or
/// the file cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the file {string} is read")]
fn the_file_is_read(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    let said = serde_json::from_str(&text).unwrap_or_else(|failure| panic!("{name}: {failure}"));
    export_mut(world).read = Some(said);
}

/// Checks the file `name` of the folder is JSON.
///
/// # Panics
///
/// Where it is not; or, as `text_of` does, where no folder for the export was made or the file
/// cannot be read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file {string} is JSON")]
fn the_file_is_json(world: &mut Accounts, name: String) {
    let text = text_of(world, &name);
    serde_json::from_str::<serde_json::Value>(&text)
        .unwrap_or_else(|failure| panic!("{name}: {failure}"));
}

/// What the text given says with each id put in where the text names it: the ids are the site's
/// own and new each scenario, so the text says "the id" where the tournament's goes, and "the id
/// of" a player or a competition, by its name, or "the id of the last game", where theirs go.
///
/// # Panics
///
/// Where no tournament called `called` was created, nothing keeps tournaments, or nothing is kept
/// of the tournament.
async fn with_the_ids(world: &Accounts, given: &str, called: &str) -> String {
    let id = world.tournament_named(called);
    let tournament = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {called}."));
    let mut ids: Vec<(String, String)> = tournament
        .players()
        .into_iter()
        .map(|player| (player.name().to_string(), player.id().to_string()))
        .collect();
    for competition in tournament.competitions() {
        let reference = &competition.reference;
        ids.push((reference.name().to_string(), reference.id().to_string()));
    }
    if let Some(game) = &world.tournaments.last_game {
        ids.push(("the last game".to_owned(), game.to_string()));
    }
    // The longest name first, so that a name that starts another does not take its place; and
    // each of them before the tournament, since the words for their ids end with the words for
    // the tournament's.
    ids.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let mut text = given.to_owned();
    for (name, id) in ids {
        text = text.replace(&format!("the id of {name}"), &id);
    }
    text.replace("the id", id.value())
}

/// The whole of the file, to the letter, since a folder is the same whichever run wrote it: the
/// names in their order, two spaces a step in, and a new line at its end.
///
/// # Panics
///
/// Where the file says anything else; where the step has no text; where no folder for the export
/// was made or the file cannot be read; or, as `with_the_ids` does, where no tournament called
/// `called` was created, nothing keeps tournaments, or nothing is kept of the tournament.
#[then(expr = "the file {string} is, with the id the site keeps {string} by:")]
async fn the_file_is(
    world: &mut Accounts,
    name: String,
    called: String,
    step: &cucumber::gherkin::Step,
) {
    let given = step.docstring.as_ref().expect("the text of the file");
    let expected = with_the_ids(world, given.trim(), &called).await;
    assert_eq!(text_of(world, &name), format!("{expected}\n"));
}

/// The end of the file, to the letter, from where its competitions start: the lines are given as
/// the file has them, two spaces in, which the feature's own layout takes off the first of them.
///
/// # Panics
///
/// Where the end of the file says anything else, or the file says nothing of its competitions;
/// where the step has no text; where no folder for the export was made or the file cannot be read;
/// or, as `with_the_ids` does, where no tournament called `called` was created, nothing keeps
/// tournaments, or nothing is kept of the tournament.
#[then(
    expr = "the file {string} says of its competitions, with the ids the site keeps {string} by:"
)]
async fn says_of_its_competitions(
    world: &mut Accounts,
    name: String,
    called: String,
    step: &cucumber::gherkin::Step,
) {
    let given = step.docstring.as_ref().expect("the end of the file");
    let expected = with_the_ids(world, given.trim(), &called).await;
    let text = text_of(world, &name);
    let from = text
        .find("\"competitions\"")
        .unwrap_or_else(|| panic!("{name} says nothing of its competitions: {text}"));
    assert_eq!(text[from..], format!("{expected}\n"));
}

/// What the file last read says under `name`.
///
/// # Panics
///
/// Where the export was not stood up behind the world, no file has been read, or the file says
/// nothing under `name`.
pub(super) fn said_of(world: &Accounts, name: &str) -> serde_json::Value {
    let read = export(world).read.as_ref().expect("No file has been read.");
    read.get(name)
        .cloned()
        .unwrap_or_else(|| panic!("The file says nothing of {name}: {read}"))
}

/// Checks the file last read says the tournament's name is `name`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the tournament's name is {string}")]
fn says_the_name(world: &mut Accounts, name: String) {
    assert_eq!(said_of(world, "name"), name);
}

/// Checks the file last read says the sport is `sport`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `sport`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the sport is {string}")]
fn says_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(said_of(world, "sport"), sport);
}

/// Checks the file last read says the first day is `day`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `firstDay`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the first day is {string}")]
fn says_the_first_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "firstDay"), day);
}

/// Checks the file last read says the last day is `day`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `lastDay`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the last day is {string}")]
fn says_the_last_day(world: &mut Accounts, day: String) {
    assert_eq!(said_of(world, "lastDay"), day);
}

/// Checks the file last read says the country is `country`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `country`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the country is {string}")]
fn says_the_country(world: &mut Accounts, country: String) {
    assert_eq!(said_of(world, "country"), country);
}

/// Checks the file last read says the region is `region`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `region`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the region is {string}")]
fn says_the_region(world: &mut Accounts, region: String) {
    assert_eq!(said_of(world, "region"), region);
}

/// Checks the file last read says the layout is version `layout`.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `layout`.
#[then(expr = "the file says the layout is version {int}")]
fn says_the_layout(world: &mut Accounts, layout: u32) {
    assert_eq!(said_of(world, "layout"), layout);
}

/// Checks the file last read says the tournament's id is the one the site keeps the tournament
/// `name` by.
///
/// # Panics
///
/// Where it says another; where no tournament called `name` was created; or, as `said_of` does,
/// where no folder for the export was made, no file has been read, or it says no id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the tournament's id is the one the site keeps {string} by")]
fn says_the_id(world: &mut Accounts, name: String) {
    let id = world.tournament_named(&name);
    assert_eq!(said_of(world, "tournamentId"), id.value());
}

/// Checks the file last read says the tournament is, or is not, national or international, as the
/// step says.
///
/// # Panics
///
/// Where it says otherwise; or, as `said_of` does, where no folder for the export was made, no file
/// has been read, or it says nothing under `level`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the file says the tournament is (not )?(national|international)$")]
fn says_whether(world: &mut Accounts, not: String, level: String) {
    assert_eq!(said_of(world, &level), not.is_empty());
}
