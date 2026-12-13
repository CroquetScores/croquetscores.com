//! The score dialog over a test's page (`test_score.feature`). It is a competition's score dialog,
//! read by its steps (`score_modal_dialog.steps.rs`); these are what a test adds: its players
//! offered under their teams' names, and the games kept in it. The TypeScript is
//! `specs/web/admin/{year}/{sport}/{slug}/tests/{test-slug}/view/modal-dialogs/test-score/
//! test-score.steps.ts`.
use cucumber::{given, then};
use playwright_rs::Locator;
use playwright_rs::protocol::{WaitForOptions, WaitForState};
use regex::Regex;

use crate::admin_year_sport_slug_competitions_competition_slug_view_tabs_players_competition_players_tab::read;
use crate::support::kept::{games_of, kept_of, test_of};
use crate::support::marks::unmarked_within;
use crate::support::server_error::{A_SERVER_ERROR, answer_next_get};
use crate::support::tournament_page::eventually;
use crate::support::world::WebWorld;

const OPEN: &str = "dialog[open]";

// The next time the dialog asks for the test's teams, answered as an error of the site's is, with
// no code of its own. Once only, as the dialog asks when it opens. The test is not named, for the
// reason the competition's players are not (score_modal_dialog.steps.rs).
#[given("the test's teams are answered with a server error")]
async fn the_tests_teams_are_answered_with_a_server_error(world: &mut WebWorld) {
    let teams = Regex::new(r"/competitions/[^/]+/teams$").expect("the pattern");
    answer_next_get(world, teams, A_SERVER_ERROR, None).await;
}

fn field_of(world: &WebWorld, label: &str) -> Locator {
    world.page().locator(OPEN).get_by_label(label, true)
}

/// A player offered, and the team they are offered under.
#[derive(Debug)]
struct Offered {
    name: String,
    team: String,
}

// The players offered, each with the team they are offered under, once they have arrived, which
// takes a moment after the dialog opens.
async fn offered(world: &WebWorld, label: &str) -> Result<Vec<Offered>, String> {
    let options = field_of(world, label).locator(r#"option:not([value=""])"#);
    read(
        options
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
    let mut all = Vec::new();
    for option in read(options.all().await, "The choices could not be found")? {
        let name = read(option.inner_text().await, "A choice could not be read")?;
        // The group it is offered under.
        let team = read(
            option.locator("xpath=..").get_attribute("label").await,
            "A choice's group could not be read",
        )?;
        all.push(Offered {
            name: name.trim().to_owned(),
            team: team.unwrap_or_default(),
        });
    }
    Ok(all)
}

#[then(expr = "{string} is offered under {string} as the {string}")]
async fn is_offered_under_as_the(world: &mut WebWorld, name: String, team: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let all = offered(world, &label).await?;
        if all
            .iter()
            .any(|each| each.name == name && each.team == team)
        {
            Ok(())
        } else {
            Err(format!("They are offered as {all:?}."))
        }
    })
    .await;
}

#[then(expr = "{string} is offered after {string} as the {string}")]
async fn is_offered_after_as_the(world: &mut WebWorld, one: String, other: String, label: String) {
    let world = &*world;
    eventually(world, || async {
        let names: Vec<String> = offered(world, &label)
            .await?
            .into_iter()
            .map(|each| each.name)
            .collect();
        let place = |name: &str| names.iter().position(|each| each == name);
        match (place(&one), place(&other)) {
            (Some(one_at), Some(other_at)) if other_at < one_at => Ok(()),
            _ => Err(format!("They are offered as {names:?}.")),
        }
    })
    .await;
}

// The teams' names are what the manager typed, and so are the players'; the teams' name the
// groups the players are offered under, which is no text of the dialog's own.
#[then(
    "every word in the score dialog but the teams' and the players' names is in the test locale"
)]
async fn every_word_in_the_score_dialog_but_the_teams_and_the_players_names(world: &mut WebWorld) {
    world
        .page()
        .locator(OPEN)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No modal dialog is open: {failure}"));
    let world = &*world;
    eventually(world, || async {
        let stray = unmarked_within(world, OPEN, &["select option"]).await;
        if stray.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "Words in the dialog came from elsewhere: {stray:?}"
            ))
        }
    })
    .await;
}

// What was kept: the test's own stream, read back -------------------------------

/// A game kept in a test, by its players' names.
#[derive(Debug, PartialEq, Eq)]
struct GameOfTest {
    winner: String,
    loser: String,
    scores: String,
}

async fn games_of_test(world: &WebWorld, test: &str, name: &str) -> Vec<GameOfTest> {
    let tournament = kept_of(world, name).await;
    let found = test_of(&tournament, test);
    let players: Vec<_> = tournament
        .teams
        .iter()
        .flat_map(|team| team.players.iter())
        .collect();
    let name_of = |id: &str| {
        players
            .iter()
            .find(|player| player.id == id)
            .map_or_default(|player| player.name.clone())
    };
    games_of(&found.id)
        .await
        .into_iter()
        .map(|game| GameOfTest {
            winner: name_of(&game.winner),
            loser: name_of(&game.loser),
            scores: format!("{} to {}", game.winner_score, game.loser_score),
        })
        .collect()
}

#[then(
    expr = "the test {string} of {string} has the game of {string} beating {string} {int} to {int}"
)]
async fn the_test_has_the_game_of_beating(
    world: &mut WebWorld,
    test: String,
    name: String,
    winner: String,
    loser: String,
    winner_score: i64,
    loser_score: i64,
) {
    let world = &*world;
    let wanted = GameOfTest {
        winner,
        loser,
        scores: format!("{winner_score} to {loser_score}"),
    };
    eventually(world, || async {
        let games = games_of_test(world, &test, &name).await;
        if games.contains(&wanted) {
            Ok(())
        } else {
            Err(format!("{test} has {games:?}."))
        }
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "the test {string} of {string} has no games")]
async fn the_test_has_no_games(world: &mut WebWorld, test: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        let games = games_of_test(world, &test, &name).await;
        if games.is_empty() {
            Ok(())
        } else {
            Err(format!("{test} has {games:?}."))
        }
    })
    .await;
}
