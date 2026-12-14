//! Read as a spreadsheet is, by its rows and the columns of each. The words for a line are shared
//! with the text file's (`rankings.steps.rs`); what is here is reading it, and what only a
//! spreadsheet has: the columns of a game. The TypeScript was
//! `specs/web/public/rankings-workbook/rankingsWorkbook.steps.ts`.
use cucumber::{then, when};

use crate::public_rankings_rankings::last_tournament_address;
use crate::public_rankings_the_file::{
    Cell, Row, keep_spreadsheet, request, rows_read, sheet_name_read,
};
use crate::support::world::WebWorld;

#[when(expr = "the spreadsheet at {string} is read")]
async fn the_spreadsheet_at_is_read(world: &mut WebWorld, path: String) {
    request(world, &path).await;
    keep_spreadsheet(world);
}

#[when("the spreadsheet of that tournament's rankings is read")]
async fn the_spreadsheet_of_that_tournaments_rankings_is_read(world: &mut WebWorld) {
    let address = last_tournament_address(world);
    request(world, &format!("/{address}/rankings")).await;
    keep_spreadsheet(world);
}

const PLACES: [&str; 3] = ["first", "second", "third"];

// A game is a row whose fourth column says "beat".
fn game_row<'a>(world: &'a WebWorld, which: &str) -> &'a Row {
    let at = PLACES.iter().position(|&each| each == which);
    rows_read(world)
        .iter()
        .filter(|cells| cells.get("D").is_some_and(|cell| cell.text == "beat"))
        .nth(at.unwrap_or(usize::MAX))
        .unwrap_or_else(|| panic!("The spreadsheet has no {which} game."))
}

fn text_in<'a>(row: &'a Row, column: &str) -> Option<&'a str> {
    row.get(column).map(|cell| cell.text.as_str())
}

// The columns of a game, by the words a scenario uses for each: the number, the winner's names,
// the loser's, and the score of each.
fn column_of(words: &str) -> &'static str {
    match words {
        "number" => "A",
        "winner's family name" => "B",
        "winner's first name" => "C",
        "loser's family name" => "E",
        "loser's first name" => "F",
        "winner's score" => "G",
        "loser's score" => "H",
        _ => panic!("A game has no column for the {words}."),
    }
}

#[then(
    regex = r#"^the (number|winner's family name|winner's first name|loser's family name|loser's first name|winner's score|loser's score)(?: in)? (?:the )?(first|second|third) game is "(.*)"$"#
)]
async fn the_column_of_the_game_is(
    world: &mut WebWorld,
    words: String,
    which: String,
    expected: String,
) {
    assert_eq!(
        text_in(game_row(world, &which), column_of(&words)),
        Some(expected.as_str())
    );
}

#[then(regex = r#"^the day of the (first|second|third) game is "(.*)"$"#)]
async fn the_day_of_the_game_is(world: &mut WebWorld, which: String, expected: String) {
    assert_eq!(
        text_in(game_row(world, &which), "I"),
        Some(expected.as_str())
    );
}

#[then(regex = r"^the day of the (first|second|third) game is a date$")]
async fn the_day_of_the_game_is_a_date(world: &mut WebWorld, which: String) {
    assert_eq!(
        game_row(world, &which).get("I").map(|cell| cell.date),
        Some(true)
    );
}

// A game has no day where it was read from the address with "rankings".
#[then(regex = r"^the (first|second|third) game has no day$")]
async fn the_game_has_no_day(world: &mut WebWorld, which: String) {
    assert_eq!(game_row(world, &which).get("I"), None::<&Cell>);
}

#[then(regex = r#"^the number of the (first|second|third) game is "(.*)"$"#)]
async fn the_number_of_the_game_is(world: &mut WebWorld, which: String, expected: String) {
    assert_eq!(
        text_in(game_row(world, &which), "A"),
        Some(expected.as_str())
    );
}

#[then(regex = r#"^the (first|second|third) game says "(.*)"$"#)]
async fn the_game_says(world: &mut WebWorld, which: String, expected: String) {
    assert_eq!(
        text_in(game_row(world, &which), "D"),
        Some(expected.as_str())
    );
}

// The line a heading or the third line is followed by, said by what it is.
#[then(regex = r"^the (\w+) line is the first game$")]
async fn the_line_is_the_first_game(world: &mut WebWorld, which: String) {
    let ordinals = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh",
    ];
    let row = ordinals
        .iter()
        .position(|&each| each == which)
        .and_then(|at| rows_read(world).get(at))
        .unwrap_or_else(|| panic!("The spreadsheet has no {which} line."));
    assert_eq!(text_in(row, "D"), Some("beat"));
    assert_eq!(text_in(row, "A"), Some("1"));
}

#[then(expr = "the sheet is called {string}")]
async fn the_sheet_is_called(world: &mut WebWorld, name: String) {
    assert_eq!(sheet_name_read(world), Some(name.as_str()));
}

#[then(expr = "the sheet is called by {int} characters")]
async fn the_sheet_is_called_by_characters(world: &mut WebWorld, length: usize) {
    assert_eq!(
        sheet_name_read(world).map(|name| name.encode_utf16().count()),
        Some(length)
    );
}
