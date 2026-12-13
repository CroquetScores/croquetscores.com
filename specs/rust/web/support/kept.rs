//! What a tournament holds, as the site says it when asked by the test control, for the steps
//! that say what was kept and cannot say so from a page. Plain data: names, ids and the few facts
//! about each that a scenario says were kept. The TypeScript harness's is
//! `specs/web/support/kept.ts`.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer};

use super::control::{ask, encoded};
use super::world::WebWorld;

/// A player of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptPlayer {
    pub id: String,
    pub name: String,
    pub representing: Option<String>,
    pub handicap: Option<String>,
    pub flag: Option<String>,
    pub world_ranking_name: Option<String>,
}

/// A player of a team, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptTeamPlayer {
    pub id: String,
    pub name: String,
    pub world_ranking_name: Option<String>,
}

/// A team of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptTeam {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub flag: Option<String>,
    pub slug: String,
    pub players: Vec<KeptTeamPlayer>,
}

/// The rules a competition is played to, as they are kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptRules {
    pub handicap: bool,
    pub draws_allowed: bool,
    pub world_rankings: bool,
    #[serde(default, deserialize_with = "whole_or_none")]
    pub maximum_hoops: Option<i64>,
}

/// A number that is whole, however it is written: the site may write 13 as `13.0`, which is the
/// same number in JSON, and a scenario counts in whole numbers.
fn whole_of<E: serde::de::Error>(number: &serde_json::Number) -> Result<i64, E> {
    if let Some(whole) = number.as_i64() {
        return Ok(whole);
    }
    number
        .as_f64()
        .filter(|each| each.fract() == 0.0 && each.abs() < 9e15)
        .map(|each| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "whole, and well within what an i64 holds, as the filter says"
            )]
            let whole = each as i64;
            whole
        })
        .ok_or_else(|| E::custom(format!("{number} is not a whole number")))
}

fn whole<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    whole_of(&serde_json::Number::deserialize(deserializer)?)
}

fn whole_or_none<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    Option::<serde_json::Number>::deserialize(deserializer)?
        .as_ref()
        .map(whole_of)
        .transpose()
}

fn wholes_or_none<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<i64>>, D::Error> {
    Option::<Vec<serde_json::Number>>::deserialize(deserializer)?
        .map(|numbers| numbers.iter().map(whole_of).collect())
        .transpose()
}

fn wholes_by_name<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<String, i64>, D::Error> {
    HashMap::<String, serde_json::Number>::deserialize(deserializer)?
        .into_iter()
        .map(|(name, number)| Ok((name, whole_of(&number)?)))
        .collect()
}

/// The kind of competition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeptKind {
    Block,
    Knockout,
    Swiss,
    Test,
}

/// The knockout whose losers a knockout takes, and from which round.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptLosersOf {
    pub competition_id: String,
    #[serde(deserialize_with = "whole")]
    pub round: i64,
}

/// A competition of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptCompetition {
    pub rules: KeptRules,
    pub id: String,
    pub name: String,
    pub slug: String,
    #[serde(deserialize_with = "whole")]
    pub order: i64,
    pub kind: KeptKind,
    #[serde(default, deserialize_with = "whole_or_none")]
    pub places: Option<i64>,
    #[serde(default, deserialize_with = "whole_or_none")]
    pub expected_matches: Option<i64>,
    #[serde(default, deserialize_with = "whole_or_none")]
    pub best_of: Option<i64>,
    pub group: Option<String>,
    #[serde(default, deserialize_with = "whole_or_none")]
    pub rounds: Option<i64>,
    pub tie_break: Option<String>,
    #[serde(default, deserialize_with = "wholes_or_none")]
    pub draw_rounds: Option<Vec<i64>>,
    pub losers_of: Option<KeptLosersOf>,
    pub starts: Option<String>,
    pub finishes: Option<String>,
}

/// What a tournament holds. Only what a step reads: the rest of the site's answer is let go.
#[derive(Clone, Debug, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the site's answer, as it is written, where each is a fact of its own"
)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub id: String,
    pub format: String,
    pub region: Option<String>,
    pub subtitle: Option<String>,
    pub national: bool,
    pub international: bool,
    pub level_tests_drawn: bool,
    pub address: String,
    pub archived: bool,
    pub managers: Vec<String>,
    pub players: Vec<KeptPlayer>,
    pub teams: Vec<KeptTeam>,
    pub competitions: Vec<KeptCompetition>,
}

/// What the tournament the scenario calls `name` holds now.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`, or the site will not say.
pub async fn kept_of(world: &WebWorld, name: &str) -> Kept {
    let made = world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    let answer = ask(&format!("/tournaments/kept?id={}", encoded(&made.id))).await;
    assert_eq!(
        answer.status, 200,
        "The site would not say what {name} holds."
    );
    answer.json()
}

/// The test of the tournament called `test`, the first of them where there are two.
///
/// # Panics
///
/// Where the tournament has no test called `test`.
pub fn test_of<'a>(kept: &'a Kept, test: &str) -> &'a KeptCompetition {
    kept.competitions
        .iter()
        .filter(|each| each.kind == KeptKind::Test && each.name == test)
        .min_by_key(|each| each.order)
        .unwrap_or_else(|| panic!("The tournament has no test {test}."))
}

/// What the tournament called `name` holds, which the scenario made through a page and so never
/// knew the id of. Asked again for a while, since the site tells of it by name a moment after it
/// is kept.
///
/// # Panics
///
/// Where no tournament is called `name` after five seconds.
pub async fn kept_called(_world: &WebWorld, name: &str) -> Kept {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let answer = ask(&format!("/tournaments/kept?name={}", encoded(name))).await;
        if answer.status == 200 {
            return answer.json();
        }
        assert!(
            Instant::now() <= until,
            "No tournament is called {name}: the site answered {}.",
            answer.status
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A game of a competition, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptGame {
    pub winner: String,
    pub loser: String,
    #[serde(deserialize_with = "whole")]
    pub winner_score: i64,
    #[serde(deserialize_with = "whole")]
    pub loser_score: i64,
    pub winner_written: String,
    pub loser_written: String,
}

/// A player of a competition, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptCompetitionPlayer {
    pub id: String,
    pub tournament_player: String,
    pub withdrawn: bool,
    pub bye: bool,
    #[serde(deserialize_with = "wholes_by_name")]
    pub carry_forward: HashMap<String, i64>,
}

/// What a competition holds: its players, and its games.
#[derive(Clone, Debug, Deserialize)]
pub struct CompetitionHeld {
    pub players: Vec<KeptCompetitionPlayer>,
    pub games: Vec<KeptGame>,
}

/// What the competition with this id holds: its players, and its games by their ids.
///
/// # Panics
///
/// Where the site will not say.
pub async fn competition_held(id: &str) -> CompetitionHeld {
    let answer = ask(&format!("/competitions/kept?id={}", encoded(id))).await;
    assert_eq!(
        answer.status, 200,
        "The site would not say what the competition holds."
    );
    answer.json()
}

/// The games the competition with this id holds.
///
/// # Panics
///
/// Where the site will not say.
pub async fn games_of(id: &str) -> Vec<KeptGame> {
    competition_held(id).await.games
}

/// The day, as the date is written to the day, of a moment told as plain data.
pub fn day_of(moment: Option<&str>) -> String {
    moment.unwrap_or_default().chars().take(10).collect()
}

/// A manager note, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptNote {
    pub title: String,
    pub description: Option<String>,
    pub deleted: bool,
}

/// The notes the tournament called `name` holds.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`, or the site will not say.
pub async fn notes_of(world: &WebWorld, name: &str) -> Vec<KeptNote> {
    let Kept { id, .. } = kept_of(world, name).await;
    let answer = ask(&format!("/tournaments/notes/kept?id={}", encoded(&id))).await;
    assert_eq!(
        answer.status, 200,
        "The site would not say what the notes hold."
    );
    answer.json()
}
