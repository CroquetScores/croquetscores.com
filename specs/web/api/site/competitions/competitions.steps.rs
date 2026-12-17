//! What a manager or a scorer asks of the website's own interface for a tournament's
//! competitions, their players, their games and the teams of a test, and what a manager changes
//! in them (`competitions.feature`).
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::{asked_as_caller, list_of, listed_before, names_in};
use crate::api_v1_api_of_apps::{bare, told};
use crate::support::ids::part_of;
use crate::support::world::WebWorld;

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn competition_part(world: &WebWorld, tournament: &str, competition: &str) -> String {
    let id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."));
    part_of(id).to_owned()
}

fn competitions_at(world: &WebWorld, tournament: &str) -> String {
    format!(
        "/api/site/tournaments/{}/competitions",
        bare(world, tournament)
    )
}

fn not_there() -> String {
    format!("/api/site/tournaments/{NOBODY}")
}

// ---- The list

#[when(expr = "the competitions of {string} are asked for")]
async fn the_competitions_of_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = competitions_at(world, &tournament);
    asked_as_caller(world, &path).await;
}

#[when("the competitions of a tournament that is not there are asked for")]
async fn the_competitions_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    asked_as_caller(world, &format!("{}/competitions", not_there())).await;
}

fn competitions_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "competitions")
}

fn competition_listed(world: &WebWorld, name: &str) -> Value {
    let competitions = competitions_of(world);
    competitions
        .iter()
        .find(|each| each["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("\"{name}\" is not listed: {:?}", names_in(&competitions)))
}

#[then(expr = "the competitions listed hold {string}")]
async fn the_competitions_listed_hold(world: &mut WebWorld, name: String) {
    competition_listed(world, &name);
}

#[then(expr = "the competitions listed do not hold {string}")]
async fn the_competitions_listed_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !competitions_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is listed."
    );
}

#[then(expr = "the competitions listed hold {string} before {string}")]
async fn the_competitions_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    listed_before(&names_in(&competitions_of(world)), &first, &second);
}

#[then(expr = "the competition {string} listed is found at {string}")]
async fn the_competition_listed_is_found_at(world: &mut WebWorld, name: String, slug: String) {
    assert_eq!(
        competition_listed(world, &name)["slug"],
        Value::String(slug)
    );
}

#[then(expr = "the competition {string} listed is a {string}")]
async fn the_competition_listed_is_a(world: &mut WebWorld, name: String, kind: String) {
    assert_eq!(
        competition_listed(world, &name)["kind"],
        Value::String(kind)
    );
}

#[then(expr = "the competition {string} listed is archived")]
async fn the_competition_listed_is_archived(world: &mut WebWorld, name: String) {
    assert_eq!(
        competition_listed(world, &name)["archived"],
        Value::Bool(true)
    );
}

#[then(expr = "the competition {string} listed has matches that are the best of {int}")]
async fn the_competition_listed_has_matches_that_are_the_best_of(
    world: &mut WebWorld,
    name: String,
    best_of: i64,
) {
    assert_eq!(competition_listed(world, &name)["bestOf"], json!(best_of));
}

#[then(expr = "the competition {string} listed has each two players playing {int} matches")]
async fn the_competition_listed_has_each_two_players_playing(
    world: &mut WebWorld,
    name: String,
    rounds: i64,
) {
    assert_eq!(competition_listed(world, &name)["rounds"], json!(rounds));
}

// ---- The names

#[when(expr = "the names of competitions for {string} are asked for")]
async fn the_names_of_competitions_for_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = format!(
        "/api/site/tournaments/{}/competition-names",
        bare(world, &tournament)
    );
    asked_as_caller(world, &path).await;
}

#[then(expr = "the names offered hold {string}")]
async fn the_names_offered_hold(world: &mut WebWorld, name: String) {
    assert!(
        list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is not there."
    );
}

#[then(expr = "the names offered do not hold {string}")]
async fn the_names_offered_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !list_of(world, "names").contains(&Value::String(name.clone())),
        "\"{name}\" is there."
    );
}

#[then(expr = "the names offered hold {string} once")]
async fn the_names_offered_hold_once(world: &mut WebWorld, name: String) {
    let names = list_of(world, "names");
    assert_eq!(
        names.iter().filter(|each| **each == name.as_str()).count(),
        1,
        "{names:?}"
    );
}

// ---- Changing a competition

/// What the manager is about to change a competition to, kept beside the world rather than on
/// it, which every scenario in `specs/web` shares.
#[derive(Debug)]
struct Change {
    name: Option<String>,
    best_of: i64,
    rounds: i64,
    kind: Option<String>,
}

impl Default for Change {
    fn default() -> Self {
        Self {
            name: None,
            best_of: 1,
            rounds: 1,
            kind: None,
        }
    }
}

#[given(expr = "the competition is to be called {string}")]
async fn the_competition_is_to_be_called(world: &mut WebWorld, name: String) {
    world.kept_mut::<Change>().name = Some(name);
}

#[given(expr = "each match is to be the best of {int}")]
async fn each_match_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world.kept_mut::<Change>().best_of = best_of;
}

#[given(expr = "each two players are to play {int} matches")]
async fn each_two_players_are_to_play_matches(world: &mut WebWorld, rounds: i64) {
    world.kept_mut::<Change>().rounds = rounds;
}

async fn change(world: &mut WebWorld, tournament: &str, competition: &str, called: &str) {
    let change = world.kept_mut::<Change>();
    let body = json!({
        "kind": "block",
        "name": change.name.as_deref().unwrap_or(called),
        "bestOf": change.best_of,
        "rounds": change.rounds,
    });
    told(
        world,
        Method::PUT,
        &format!("{tournament}/{competition}"),
        Some(body),
    )
    .await;
}

#[given(regex = r"^the competition is to be made an? (block|knockout|Swiss)$")]
async fn the_competition_is_to_be_made_a(world: &mut WebWorld, kind: String) {
    world.kept_mut::<Change>().kind = Some(kind.to_lowercase());
}

// The body a change of kind sends, as the dialog sends it: a knockout with a draw of eight places,
// each round the best of 1, as adding one begins it, and a block or a Swiss as a change says it.
async fn change_kind(world: &mut WebWorld, tournament: &str, competition: &str, called: &str) {
    let change = world.kept_mut::<Change>();
    let name = change.name.as_deref().unwrap_or(called);
    let body = match change.kind.as_deref().unwrap_or("swiss") {
        "knockout" => json!({
            "kind": "knockout",
            "name": name,
            "places": 8,
            "rounds": [1, 1, 1],
        }),
        kind => json!({
            "kind": kind,
            "name": name,
            "bestOf": change.best_of,
            "rounds": change.rounds,
        }),
    };
    told(
        world,
        Method::PUT,
        &format!("{tournament}/{competition}/kind"),
        Some(body),
    )
    .await;
}

#[given(expr = "the kind of the competition {string} of {string} is changed")]
#[when(expr = "the kind of the competition {string} of {string} is changed")]
async fn the_kind_of_the_competition_of_is_changed(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = competitions_at(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    change_kind(world, &at, &part, &competition).await;
}

#[given(expr = "the competition {string} of {string} is changed")]
#[when(expr = "the competition {string} of {string} is changed")]
async fn the_competition_of_is_changed(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let at = competitions_at(world, &tournament);
    let part = competition_part(world, &tournament, &competition);
    change(world, &at, &part, &competition).await;
}

#[when("a competition that is not there is changed")]
async fn a_competition_that_is_not_there_is_changed(world: &mut WebWorld) {
    let at = competitions_at(world, "Spring Open");
    change(world, &at, NOBODY, "Nothing Here").await;
}

// ---- The players

fn players_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "players")
}

fn player_listed(world: &WebWorld, name: &str) -> Value {
    players_of(world)
        .into_iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "the players of {string} of {string} are asked for")]
async fn the_players_of_of_are_asked_for(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/{}/players",
        competitions_at(world, &tournament),
        competition_part(world, &tournament, &competition)
    );
    asked_as_caller(world, &path).await;
}

#[when("the players of a competition that is not there are asked for")]
async fn the_players_of_a_competition_that_is_not_there(world: &mut WebWorld) {
    let path = format!("{}/{NOBODY}/players", competitions_at(world, "Spring Open"));
    asked_as_caller(world, &path).await;
}

#[when("the players of a tournament that is not there are asked for")]
async fn the_players_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    let path = format!("{}/competitions/{NOBODY}/players", not_there());
    asked_as_caller(world, &path).await;
}

#[then(expr = "the players listed hold {string}")]
async fn the_players_listed_hold(world: &mut WebWorld, name: String) {
    player_listed(world, &name);
}

#[then(expr = "the players listed do not hold {string}")]
async fn the_players_listed_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !players_of(world)
            .iter()
            .any(|each| each["name"] == name.as_str()),
        "\"{name}\" is listed."
    );
}

#[then(expr = "the players listed hold {string} before {string}")]
async fn the_players_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    listed_before(&names_in(&players_of(world)), &first, &second);
}

#[then(regex = r#"^the player "([^"]*)" listed is (not )?withdrawn$"#)]
async fn the_player_listed_is_withdrawn(world: &mut WebWorld, name: String, not: String) {
    let player = player_listed(world, &name);
    assert_eq!(player["withdrawn"], Value::Bool(not.is_empty()), "{player}");
}

#[then(regex = r#"^the player "([^"]*)" listed has (no|a) game in use$"#)]
async fn the_player_listed_has_a_game_in_use(world: &mut WebWorld, name: String, which: String) {
    let player = player_listed(world, &name);
    assert_eq!(
        player["hasGamesInUse"],
        Value::Bool(which == "a"),
        "{player}"
    );
}

// ---- What is carried forward

/// What a feature calls a count that is carried forward, and what the website calls it.
const COUNTS: [(&str, &str); 7] = [
    ("match wins", "matchWins"),
    ("match losses", "matchLosses"),
    ("game wins", "gameWins"),
    ("game losses", "gameLosses"),
    ("hoops for", "hoopsFor"),
    ("hoops against", "hoopsAgainst"),
    ("net SF%", "netSf"),
];

fn count_called(said: &str) -> &'static str {
    COUNTS
        .iter()
        .find(|(name, _)| *name == said)
        .unwrap_or_else(|| panic!("The specs do not know the count {said}."))
        .1
}

/// What the manager is about to say, as it was typed, kept beside the world rather than on it,
/// which every scenario in `specs/web` shares.
#[derive(Debug, Default)]
struct ToSet(Map<String, Value>);

#[given(
    regex = r#"^the carry forward to set is "([^"]*)" for the (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
async fn the_carry_forward_to_set_is(world: &mut WebWorld, typed: String, count: String) {
    world
        .kept_mut::<ToSet>()
        .0
        .insert(count_called(&count).to_owned(), Value::String(typed));
}

#[given(expr = "the carry forward of {string} in {string} of {string} is changed")]
#[when(expr = "the carry forward of {string} in {string} of {string} is changed")]
async fn the_carry_forward_of_is_changed(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let entered = world
        .entered
        .get(&within(&within(&tournament, &competition), &player))
        .unwrap_or_else(|| panic!("{player} is not in {competition}."));
    let path = format!(
        "{}/{}/players/{}/carry-forward",
        competitions_at(world, &tournament),
        competition_part(world, &tournament, &competition),
        part_of(entered)
    );
    let body = world.kept_mut::<ToSet>().0.clone();
    told(world, Method::PUT, &path, Some(Value::Object(body))).await;
}

#[then(
    regex = r#"^the player "([^"]*)" listed carries (-?\d+) (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) forward$"#
)]
async fn the_player_listed_carries_forward(
    world: &mut WebWorld,
    name: String,
    count: i64,
    which: String,
) {
    let player = player_listed(world, &name);
    assert_eq!(
        player["carryForward"][count_called(&which)],
        json!(count),
        "{player}"
    );
}

#[then(
    regex = r#"^the player "([^"]*)" listed carries no (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) forward$"#
)]
async fn the_player_listed_carries_none_forward(world: &mut WebWorld, name: String, which: String) {
    let player = player_listed(world, &name);
    // Absent and null are both none.
    let carried = &player["carryForward"][count_called(&which)];
    assert!(carried.is_null(), "{carried}");
}

// ---- The games

fn games_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "games")
}

fn game_won_by(world: &WebWorld, winner: &str) -> Value {
    games_of(world)
        .into_iter()
        .find(|each| each["winner"] == winner)
        .unwrap_or_else(|| panic!("No game was won by {winner}."))
}

#[when(expr = "the games of {string} of {string} are asked for")]
async fn the_games_of_of_are_asked_for(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/{}/games",
        competitions_at(world, &tournament),
        competition_part(world, &tournament, &competition)
    );
    asked_as_caller(world, &path).await;
}

#[when("the games of a competition that is not there are asked for")]
async fn the_games_of_a_competition_that_is_not_there(world: &mut WebWorld) {
    let path = format!("{}/{NOBODY}/games", competitions_at(world, "Spring Open"));
    asked_as_caller(world, &path).await;
}

#[when("the games of a tournament that is not there are asked for")]
async fn the_games_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    let path = format!("{}/competitions/{NOBODY}/games", not_there());
    asked_as_caller(world, &path).await;
}

#[then(expr = "the game won by {string} is lost by {string}")]
async fn the_game_won_by_is_lost_by(world: &mut WebWorld, winner: String, loser: String) {
    assert_eq!(game_won_by(world, &winner)["loser"], Value::String(loser));
}

#[then(expr = "the game won by {string} was won with {string}")]
async fn the_game_won_by_was_won_with(world: &mut WebWorld, winner: String, score: String) {
    assert_eq!(
        game_won_by(world, &winner)["winnerScore"],
        Value::String(score)
    );
}

#[then(expr = "the game won by {string} was lost with {string}")]
async fn the_game_won_by_was_lost_with(world: &mut WebWorld, winner: String, score: String) {
    assert_eq!(
        game_won_by(world, &winner)["loserScore"],
        Value::String(score)
    );
}

#[then(regex = r#"^the game won by "([^"]*)" is (not )?archived$"#)]
async fn the_game_won_by_is_archived(world: &mut WebWorld, winner: String, not: String) {
    let game = game_won_by(world, &winner);
    assert_eq!(game["archived"], Value::Bool(not.is_empty()), "{game}");
}

#[then(expr = "the game won by {string} is withdrawn")]
async fn the_game_won_by_is_withdrawn(world: &mut WebWorld, winner: String) {
    let game = game_won_by(world, &winner);
    assert_eq!(game["withdrawn"], Value::Bool(true), "{game}");
}

#[then("the games listed are none")]
async fn the_games_listed_are_none(world: &mut WebWorld) {
    let games = games_of(world);
    assert!(games.is_empty(), "{games:?}");
}

// ---- The teams of a test

fn teams_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "teams")
}

#[when(expr = "the teams of the test {string} of {string} are asked for")]
async fn the_teams_of_the_test_of_are_asked_for(
    world: &mut WebWorld,
    test: String,
    tournament: String,
) {
    let kept = world
        .tests
        .get(&within(&tournament, &test))
        .unwrap_or_else(|| panic!("No test called {test}."));
    let path = format!(
        "{}/{}/teams",
        competitions_at(world, &tournament),
        part_of(&kept.id)
    );
    asked_as_caller(world, &path).await;
}

#[when(expr = "the teams of the competition {string} of {string} are asked for")]
async fn the_teams_of_the_competition_of_are_asked_for(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/{}/teams",
        competitions_at(world, &tournament),
        competition_part(world, &tournament, &competition)
    );
    asked_as_caller(world, &path).await;
}

#[when("the teams of a competition that is not there are asked for")]
async fn the_teams_of_a_competition_that_is_not_there(world: &mut WebWorld) {
    let path = format!("{}/{NOBODY}/teams", competitions_at(world, "Spring Tests"));
    asked_as_caller(world, &path).await;
}

/// The team listed first or second, or JSON's null where there is none, as reading past the end
/// of a list in JavaScript is undefined.
fn team(world: &WebWorld, which: &str) -> Value {
    let at = usize::from(which != "first");
    teams_of(world).get(at).cloned().unwrap_or(Value::Null)
}

#[then(regex = r#"^the (first|second) team is "([^"]*)"$"#)]
async fn the_team_is(world: &mut WebWorld, which: String, name: String) {
    let team = team(world, &which);
    assert_eq!(team.get("name"), Some(&Value::String(name)), "{team}");
}

#[then(regex = r#"^the (first|second) team is known for short as "([^"]*)"$"#)]
async fn the_team_is_known_for_short_as(world: &mut WebWorld, which: String, short_name: String) {
    let team = team(world, &which);
    assert_eq!(
        team.get("shortName"),
        Some(&Value::String(short_name)),
        "{team}"
    );
}

#[then(regex = r#"^the (first|second) team's players hold "([^"]*)"$"#)]
async fn the_teams_players_hold(world: &mut WebWorld, which: String, name: String) {
    let team = team(world, &which);
    assert!(
        team["players"]
            .as_array()
            .is_some_and(|players| players.iter().any(|each| each["name"] == name.as_str())),
        "{name} is not there."
    );
}

#[then(regex = r"^the (first|second) team's players hold nobody$")]
async fn the_teams_players_hold_nobody(world: &mut WebWorld, which: String) {
    let team = team(world, &which);
    assert_eq!(team.get("players"), Some(&json!([])), "{team}");
}
