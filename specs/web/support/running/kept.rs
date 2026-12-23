//! What a tournament holds, as the site says it when asked by the test control, for the steps
//! that say what was kept and cannot say so from a page. Plain data: names, ids and the few facts
//! about each that a scenario says were kept.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer};

use super::super::world::WebWorld;
use super::control::{ask, encoded};

/// A player of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptPlayer {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it represents, where it represents anything.
    pub representing: Option<String>,
    /// Its handicap, where it has one.
    pub handicap: Option<String>,
    /// The flag it plays under, where it has one.
    pub flag: Option<String>,
    /// The name it is known by in the world rankings, where it is.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player it is tied to, where it is tied to one.
    pub world_ranking_player_id: Option<String>,
}

/// A player of a team, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptTeamPlayer {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The name it is known by in the world rankings, where it is.
    pub world_ranking_name: Option<String>,
    /// The site's id for the world ranking player it is tied to, where it is tied to one.
    pub world_ranking_player_id: Option<String>,
}

/// A team of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptTeam {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its short name.
    pub short_name: String,
    /// The flag it plays under, where it has one.
    pub flag: Option<String>,
    /// What its address calls it.
    pub slug: String,
    /// Its players.
    pub players: Vec<KeptTeamPlayer>,
}

/// The rules a competition is played to, as they are kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptRules {
    /// Whether games are played to handicap.
    pub handicap: bool,
    /// Whether a game may be drawn.
    pub draws_allowed: bool,
    /// Whether its games count towards the world rankings.
    pub world_rankings: bool,
    /// The most hoops a game is played to, where there is a most.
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
    /// A block, whose players each play the others.
    Block,
    /// A knockout.
    Knockout,
    /// A Swiss.
    Swiss,
    /// A test between teams.
    Test,
}

/// The knockout whose losers a knockout takes, and from which round.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptLosersOf {
    /// The knockout's id.
    pub competition_id: String,
    /// The round whose losers it takes.
    #[serde(deserialize_with = "whole")]
    pub round: i64,
}

/// A competition of a tournament, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptCompetition {
    /// What it is played to.
    pub rules: KeptRules,
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What its address calls it.
    pub slug: String,
    /// Where it comes among the tournament's competitions.
    #[serde(deserialize_with = "whole")]
    pub order: i64,
    /// What kind of competition it is.
    pub kind: KeptKind,
    /// How many places it plays for, where it says.
    #[serde(default, deserialize_with = "whole_or_none")]
    pub places: Option<i64>,
    /// How many matches each player is expected to play, where it says.
    #[serde(default, deserialize_with = "whole_or_none")]
    pub expected_matches: Option<i64>,
    /// How many games a match is the best of, where it says.
    #[serde(default, deserialize_with = "whole_or_none")]
    pub best_of: Option<i64>,
    /// The group it is in, where it is in one.
    pub group: Option<String>,
    /// How many rounds it has, where it says.
    #[serde(default, deserialize_with = "whole_or_none")]
    pub rounds: Option<i64>,
    /// How a tie is broken, where it says.
    pub tie_break: Option<String>,
    /// The rounds that are drawn, where it says.
    #[serde(default, deserialize_with = "wholes_or_none")]
    pub draw_rounds: Option<Vec<i64>>,
    /// The knockout whose losers it takes, where it takes any.
    pub losers_of: Option<KeptLosersOf>,
    /// When it starts, where it says.
    pub starts: Option<String>,
    /// When it finishes, where it says.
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
    /// Its id.
    pub id: String,
    /// Its format.
    pub format: String,
    /// The region it is in, where it is in one.
    pub region: Option<String>,
    /// Its subtitle, where it has one.
    pub subtitle: Option<String>,
    /// Whether it is national.
    pub national: bool,
    /// Whether it is international.
    pub international: bool,
    /// Whether its level tests are drawn.
    pub level_tests_drawn: bool,
    /// Its address on the site.
    pub address: String,
    /// Whether it is archived.
    pub archived: bool,
    /// The ids of its managers' accounts.
    pub managers: Vec<String>,
    /// Its players.
    pub players: Vec<KeptPlayer>,
    /// Its teams.
    pub teams: Vec<KeptTeam>,
    /// Its competitions.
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
    /// The id of the player who won.
    pub winner: String,
    /// The id of the player who lost.
    pub loser: String,
    /// What the winner scored.
    #[serde(deserialize_with = "whole")]
    pub winner_score: i64,
    /// What the loser scored.
    #[serde(deserialize_with = "whole")]
    pub loser_score: i64,
    /// The winner's score, as it is written.
    pub winner_written: String,
    /// The loser's score, as it is written.
    pub loser_written: String,
}

/// A player of a competition, as it is kept.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptCompetitionPlayer {
    /// Its id.
    pub id: String,
    /// The id of the tournament's player it is.
    pub tournament_player: String,
    /// Whether it has withdrawn.
    pub withdrawn: bool,
    /// Whether it is a bye.
    pub bye: bool,
    /// What it carries forward, by what it is carried forward for.
    #[serde(deserialize_with = "wholes_by_name")]
    pub carry_forward: HashMap<String, i64>,
}

/// What a competition holds: its players, and its games.
#[derive(Clone, Debug, Deserialize)]
pub struct CompetitionHeld {
    /// Its players.
    pub players: Vec<KeptCompetitionPlayer>,
    /// Its games.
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
    /// Its title.
    pub title: String,
    /// What it says, where it says anything.
    pub description: Option<String>,
    /// Whether it is deleted.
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
