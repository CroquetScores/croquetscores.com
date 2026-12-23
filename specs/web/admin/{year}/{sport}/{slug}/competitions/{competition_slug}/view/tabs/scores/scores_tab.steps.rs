//! A competition's Scores tab (`scores_tab.feature`). A score is found by its winner and its
//! loser, and by its scores as well where the two played more than once, as the tab shows them.

// The steps, a module for each part.
#[path = "support/scores_tab/as_a_table.rs"]
mod as_a_table;
#[path = "support/scores_tab/laid_out.rs"]
mod laid_out;
#[path = "support/scores_tab/listed.rs"]
mod listed;
#[path = "support/scores_tab/options.rs"]
mod options;
#[path = "support/scores_tab/words_and_adding.rs"]
mod words_and_adding;

use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::{CompetitionTab, open_competition_tab};
use crate::support::browsing::page_reads::{nth, read};
use crate::support::on_pages::tournament_page::{eventually, tab_panel};
use crate::support::world::WebWorld;

#[given(regex = r#"^the scores of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
#[when(regex = r#"^the scores of "([^"]*)" in "([^"]*)" are open(?:ed)?$"#)]
async fn the_scores_of_in_are_open(world: &mut WebWorld, competition: String, name: String) {
    open_competition_tab(world, &competition, &name, CompetitionTab::Scores).await;
}

/// The lists of the tab, by the name each is listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum List {
    InUse,
    Archived,
}

impl List {
    fn name(self) -> &'static str {
        match self {
            Self::InUse => "in-use",
            Self::Archived => "archived",
        }
    }
}

// A table whose rows are its body's, as a competition's scores are and as a test's (view.feature
// beneath the test) are.
fn rows(world: &WebWorld, list: Option<List>) -> Locator {
    tab_panel(world).locator(match list {
        None => "[data-listed] > .listed-item".to_owned(),
        Some(list) => format!(r#"[data-listed="{}"] > .listed-item"#, list.name()),
    })
}

async fn part_of(row: &Locator, part: &str) -> Result<String, String> {
    Ok(read(
        row.locator(format!(".score-{part}")).inner_text().await,
        "The score could not be read",
    )?
    .trim()
    .to_owned())
}

// What a row says, as "Sam Someone 26 Alex Another 17".
async fn row_says(row: &Locator) -> Result<String, String> {
    Ok([
        part_of(row, "winner").await?,
        part_of(row, "winner-score").await?,
        part_of(row, "loser").await?,
        part_of(row, "loser-score").await?,
    ]
    .join(" "))
}

async fn said_in(world: &WebWorld, list: Option<List>) -> Result<Vec<String>, String> {
    let all = rows(world, list);
    let count = read(all.count().await, "The scores could not be counted")?;
    let mut found = Vec::with_capacity(count);
    for each in 0..count {
        found.push(row_says(&nth(&all, each)).await?);
    }
    Ok(found)
}

// Whether what a row says is the score of `winner` beating `loser`, and 26 to 17 where the
// scenario says the scores.
fn is_score(row: &str, winner: &str, loser: &str, scores: Option<&str>) -> bool {
    match scores {
        None => row.starts_with(&format!("{winner} ")) && row.contains(&format!(" {loser} ")),
        Some(scores) => {
            let (winner_score, loser_score) = scores.split_once(" to ").unwrap_or((scores, ""));
            row == format!("{winner} {winner_score} {loser} {loser_score}")
        }
    }
}

async fn row_of(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    scores: Option<&str>,
) -> Result<Locator, String> {
    let all = said_in(world, None).await?;
    let place = all
        .iter()
        .position(|row| is_score(row, winner, loser, scores))
        .ok_or_else(|| format!("The scores are {all:?}."))?;
    Ok(nth(&rows(world, None), place))
}

async fn place_in(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    list: Option<List>,
) -> Result<Option<usize>, String> {
    Ok(said_in(world, list)
        .await?
        .iter()
        .position(|row| is_score(row, winner, loser, None)))
}

// The scores a step names, as "26 to 17", or none where it names none.
fn scores_of(scores: &str) -> Option<&str> {
    (!scores.is_empty()).then_some(scores)
}

// The score of "([^"]*)" beating "([^"]*)", and its scores where they are said, in every step
// that finds a score so.
#[then(regex = r#"^the score of "([^"]*)" beating "([^"]*)"(?: (\S+ to \S+))? is listed$"#)]
async fn the_score_of_beating_is_listed(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    scores: String,
) {
    let world = &*world;
    eventually(world, || async {
        row_of(world, &winner, &loser, scores_of(&scores))
            .await
            .map(|_| ())
    })
    .await;
}
