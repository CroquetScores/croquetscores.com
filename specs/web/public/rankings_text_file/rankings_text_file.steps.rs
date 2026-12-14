//! Read as a text file is, by its lines. The words for a line are shared with the spreadsheet's
//! (`rankings.steps.rs`); what is here is reading it, and what only a text file has. The
//! TypeScript was `specs/web/public/rankings-text-file/rankingsTextFile.steps.ts`.
use cucumber::{then, when};

use crate::public_rankings_rankings::last_tournament_address;
use crate::public_rankings_the_file::{keep_text_file, lines_read, request, text_given};
use crate::support::world::WebWorld;

#[when(expr = "the text file at {string} is read")]
async fn the_text_file_at_is_read(world: &mut WebWorld, path: String) {
    request(world, &path).await;
    let text = text_given(world);
    keep_text_file(world, &text);
}

#[when("the text file of that tournament's rankings is read")]
async fn the_text_file_of_that_tournaments_rankings_is_read(world: &mut WebWorld) {
    let address = last_tournament_address(world);
    request(world, &format!("/{address}/rankings")).await;
    let text = text_given(world);
    keep_text_file(world, &text);
}

#[then("the file is empty")]
async fn the_file_is_empty(world: &mut WebWorld) {
    assert_eq!(text_given(world), "");
}

#[then(expr = "the file has no line {string}")]
async fn the_file_has_no_line(world: &mut WebWorld, text: String) {
    assert!(
        !lines_read(world)
            .iter()
            .any(|line| line.text.trim_end() == text),
        "The file has the line {text:?}."
    );
}
