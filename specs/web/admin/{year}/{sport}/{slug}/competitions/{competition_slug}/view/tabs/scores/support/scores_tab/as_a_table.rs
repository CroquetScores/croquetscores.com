//! The steps of `scores_tab.feature`, in its `scores_tab.steps.rs`: the scores as a table.

use crate::support::browsing::page_reads::read;
use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::then;

use super::laid_out::table_of;
use super::options::{box_of, option_of};
use super::{List, rows};

#[then(regex = r"^the (scores in use are|archived scores are) a table$")]
async fn the_scores_are_a_table(world: &mut WebWorld, which: String) {
    let world = &*world;
    let list = if which == "scores in use are" {
        List::InUse
    } else {
        List::Archived
    };
    eventually(world, || async {
        match read(
            table_of(world, list).count().await,
            "The table could not be counted",
        )? {
            1 => Ok(()),
            count => Err(format!("There are {count} such tables.")),
        }
    })
    .await;
}

#[then("the first score listed is a row of the table")]
async fn the_first_score_listed_is_a_row_of_the_table(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        match read(
            row.locator("xpath=self::tr").count().await,
            "It could not be counted",
        )? {
            1 => Ok(()),
            _ => Err("It is not a row of a table.".to_owned()),
        }
    })
    .await;
}

#[then(expr = "the first score listed has {int} cells")]
async fn the_first_score_listed_has_cells(world: &mut WebWorld, cells: usize) {
    let world = &*world;
    eventually(world, || async {
        let count = read(
            rows(world, Some(List::InUse))
                .first()
                .locator("> td")
                .count()
                .await,
            "The cells could not be counted",
        )?;
        if count == cells {
            Ok(())
        } else {
            Err(format!("It has {count} cells."))
        }
    })
    .await;
}

#[then("the table of scores has no column headings")]
async fn the_table_of_scores_has_no_column_headings(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let table = table_of(world, List::InUse);
        if read(table.count().await, "The table could not be counted")? != 1 {
            return Err("There is no table of scores.".to_owned());
        }
        match read(
            table.locator("th").count().await,
            "The headings could not be counted",
        )? {
            0 => Ok(()),
            count => Err(format!("It has {count} column headings.")),
        }
    })
    .await;
}

// The word has a cell of its own, which is the one the reader is told it by.
#[then(expr = "the first score listed shows the word {string} in its own cell")]
async fn the_first_score_listed_shows_the_word_in_its_own_cell(
    world: &mut WebWorld,
    shown: String,
) {
    let world = &*world;
    eventually(world, || async {
        let cell = rows(world, Some(List::InUse))
            .first()
            .locator("> td.score-between");
        if read(cell.count().await, "The cell could not be counted")? != 1 {
            return Err("It has no cell of its own.".to_owned());
        }
        let said = read(cell.inner_text().await, "The cell could not be read")?;
        if said.trim() == shown {
            Ok(())
        } else {
            Err(format!("It says {said:?}."))
        }
    })
    .await;
}

// Drawn, and between the two it comes between, rather than hidden.
#[then("the word between the winner and the loser of the first score listed is drawn between them")]
async fn the_word_between_is_drawn_between_them(world: &mut WebWorld) {
    let world = &*world;
    eventually(world, || async {
        let row = rows(world, Some(List::InUse)).first();
        let score = box_of(&row.locator(".score-winner-score"), "One").await?;
        let between = box_of(&row.locator(".score-between"), "One").await?;
        let loser = box_of(&row.locator(".score-loser"), "One").await?;
        if between.width <= 1.0 {
            return Err("It is not drawn.".to_owned());
        }
        if score.x + score.width > between.x {
            return Err("It is not after the score.".to_owned());
        }
        if between.x + between.width > loser.x {
            return Err("It is not before the loser.".to_owned());
        }
        Ok(())
    })
    .await;
}

// Measured rather than looked for, since a picture can be in the button and still be drawn no
// wider than nothing, as Edit's and Archive's once were in the table's last column on a phone. Its
// outline is drawn on a square, so it is seen whole only as wide as it is tall, and a squeezed one
// is caught as well as one squeezed to nothing; and it is no smaller than the text beside it, the
// root font's size, so that it is still one a reader can make out.
#[then(
    regex = r#"^the picture on "([^"]*)" of the score of "([^"]*)" beating "([^"]*)" can be seen$"#
)]
async fn the_picture_on_of_the_score_of_beating_can_be_seen(
    world: &mut WebWorld,
    option: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let picture = option_of(world, &option, &winner, &loser, None)
            .await?
            .locator("svg");
        if read(picture.count().await, "The picture could not be counted")? != 1 {
            return Err("It has no picture.".to_owned());
        }
        let drawn = box_of(&picture, "It").await?;
        let text: f64 = read(
            world
                .page()
                .evaluate::<String>("getComputedStyle(document.documentElement).fontSize", ())
                .await,
            "The text's size could not be read",
        )?
        .trim_end_matches("px")
        .parse()
        .map_err(|failure| format!("The text's size is not a number: {failure}"))?;
        if (drawn.width - drawn.height).abs() >= 0.5 {
            return Err(format!(
                "It is {} pixels wide and {} tall.",
                drawn.width, drawn.height
            ));
        }
        if drawn.height < text {
            return Err(format!(
                "It is {} pixels tall, smaller than the {text} of the text.",
                drawn.height
            ));
        }
        Ok(())
    })
    .await;
}
