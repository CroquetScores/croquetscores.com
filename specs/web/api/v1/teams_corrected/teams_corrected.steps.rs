//! What a manager, or an app with their key, asks of the API for a tournament's teams and their
//! players, and what they correct in them and in its tests (`teams_corrected.feature`).
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_site_as_caller::{asked_as_caller, list_of};
use crate::api_v1_api_of_apps::{said_as_text, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::browsing::ids::part_of;
use crate::support::on_pages::world_ranking_players::world_ranking_player_id;
use crate::support::world::{MadeTeam, WebWorld};

// An id of the right kind that nothing was ever made with.
const NOBODY: &str = "00000000-0000-4000-8000-000000000001";

fn tournament_at(world: &WebWorld, tournament: &str) -> String {
    format!("/api/v1/tournaments/{}", bare(world, tournament))
}

// Where the website's own pages asked before the API was asked.
fn where_it_was(world: &WebWorld, tournament: &str) -> String {
    format!("/api/site/tournaments/{}", bare(world, tournament))
}

fn team_kept<'a>(world: &'a WebWorld, tournament: &str, team: &str) -> &'a MadeTeam {
    world
        .teams
        .get(&within(tournament, team))
        .unwrap_or_else(|| panic!("No team called {team} in {tournament}."))
}

fn team_part(world: &WebWorld, tournament: &str, team: &str) -> String {
    part_of(&team_kept(world, tournament, team).id).to_owned()
}

fn team_player_part(world: &WebWorld, tournament: &str, player: &str) -> String {
    let id = world
        .team_players
        .get(&within(tournament, player))
        .unwrap_or_else(|| panic!("No team player called {player}."));
    part_of(id).to_owned()
}

/// Whether the names listed hold `first` and `second`, `first` before.
fn in_order(names: &[Option<&str>], first: &str, second: &str) {
    let at = |name: &str| names.iter().position(|each| *each == Some(name));
    let (first_at, second_at) = (at(first), at(second));
    assert!(
        first_at.is_some() && second_at.is_some(),
        "{names:?} do not hold both {first} and {second}."
    );
    assert!(first_at < second_at, "{names:?}");
}

fn names_in(list: &[Value]) -> Vec<Option<&str>> {
    list.iter()
        .map(|each| each.get("name").and_then(Value::as_str))
        .collect()
}

// ---- The teams

fn teams_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "teams")
}

fn team_listed(world: &WebWorld, name: &str) -> Value {
    teams_of(world)
        .into_iter()
        .find(|each| each.get("name").and_then(Value::as_str) == Some(name))
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "the teams of the tournament {string} are asked for")]
async fn the_teams_of_the_tournament_are_asked_for(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/teams", tournament_at(world, &tournament));
    told(world, Method::GET, &path, None).await;
}

#[when(expr = "the teams of the tournament {string} are asked for at the address they were at")]
async fn the_teams_are_asked_for_where_they_were(world: &mut WebWorld, tournament: String) {
    let path = format!("{}/teams", where_it_was(world, &tournament));
    asked_as_caller(world, &path).await;
}

#[when("the teams of a tournament that is not there are listed")]
async fn the_teams_of_a_tournament_that_is_not_there_are_listed(world: &mut WebWorld) {
    let path = format!("/api/v1/tournaments/{NOBODY}/teams");
    told(world, Method::GET, &path, None).await;
}

#[then(expr = "the teams listed hold {string}")]
async fn the_teams_listed_hold(world: &mut WebWorld, name: String) {
    team_listed(world, &name);
}

#[then(expr = "the teams listed hold {string} before {string}")]
async fn the_teams_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    in_order(&names_in(&teams_of(world)), &first, &second);
}

#[then("no teams are listed")]
async fn no_teams_are_listed(world: &mut WebWorld) {
    assert_eq!(teams_of(world), Vec::<Value>::new());
}

#[then(expr = "the team {string} listed is known for short as {string}")]
async fn the_team_listed_is_known_for_short_as(
    world: &mut WebWorld,
    name: String,
    short_name: String,
) {
    assert_eq!(
        team_listed(world, &name).get("shortName"),
        Some(&Value::String(short_name))
    );
}

#[then(expr = "the team {string} listed is found at {string}")]
async fn the_team_listed_is_found_at(world: &mut WebWorld, name: String, slug: String) {
    assert_eq!(
        team_listed(world, &name).get("slug"),
        Some(&Value::String(slug))
    );
}

#[then(regex = r#"^the team "([^"]*)" listed plays in (a|no) test$"#)]
async fn the_team_listed_plays_in_a_test(world: &mut WebWorld, name: String, which: String) {
    assert_eq!(
        team_listed(world, &name).get("inATest"),
        Some(&Value::Bool(which == "a"))
    );
}

#[then(expr = "the team {string} listed flies a flag")]
async fn the_team_listed_flies_a_flag(world: &mut WebWorld, name: String) {
    assert!(team_listed(world, &name).get("flag").is_some());
}

#[then(expr = "the team {string} listed is archived")]
async fn the_team_listed_is_archived(world: &mut WebWorld, name: String) {
    assert_eq!(
        team_listed(world, &name).get("archived"),
        Some(&Value::Bool(true))
    );
}

// ---- Correcting a team

/// What the scenario said the team is to be called.
struct TeamCalled(String);

#[given(expr = "the team is to be called {string}")]
async fn the_team_is_to_be_called(world: &mut WebWorld, name: String) {
    world.keep(TeamCalled(name));
}

async fn correct_team(world: &mut WebWorld, at: &str, part: &str, called: &str, short_name: &str) {
    let mut rest = world.of_the_next_team.clone();
    let said = rest.remove("shortName");
    let name = world
        .kept::<TeamCalled>()
        .map_or_else(|| called.to_owned(), |TeamCalled(name)| name.clone());
    let mut body = Map::new();
    body.insert("name".to_owned(), Value::String(name));
    body.insert(
        "shortName".to_owned(),
        said.unwrap_or_else(|| Value::String(short_name.to_owned())),
    );
    body.extend(rest);
    told(
        world,
        Method::POST,
        &format!("{at}/teams/{part}/correct"),
        Some(Value::Object(body)),
    )
    .await;
}

#[given(expr = "the team {string} of {string} is corrected")]
#[when(expr = "the team {string} of {string} is corrected")]
async fn the_team_is_corrected(world: &mut WebWorld, team: String, tournament: String) {
    let part = team_part(world, &tournament, &team);
    let short_name = team_kept(world, &tournament, &team).short_name.clone();
    let at = tournament_at(world, &tournament);
    correct_team(world, &at, &part, &team, &short_name).await;
}

// As the website's own pages corrected it before the API did, with the method and address they
// used.
#[when(expr = "the team {string} of {string} is corrected at the address it was at")]
async fn the_team_is_corrected_where_it_was(
    world: &mut WebWorld,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/teams/{}",
        where_it_was(world, &tournament),
        team_part(world, &tournament, &team)
    );
    let short_name = team_kept(world, &tournament, &team).short_name.clone();
    told(
        world,
        Method::PUT,
        &path,
        Some(json!({ "name": team, "shortName": short_name })),
    )
    .await;
}

#[when(expr = "a team that is not there is corrected in {string}")]
async fn a_team_that_is_not_there_is_corrected(world: &mut WebWorld, tournament: String) {
    let at = tournament_at(world, &tournament);
    correct_team(world, &at, NOBODY, "Nobody", "NOB").await;
}

// ---- A team's players

fn team_players_of(world: &WebWorld) -> Vec<Value> {
    list_of(world, "players")
}

fn team_player_listed(world: &WebWorld, name: &str) -> Value {
    team_players_of(world)
        .into_iter()
        .find(|each| each.get("name").and_then(Value::as_str) == Some(name))
        .unwrap_or_else(|| panic!("\"{name}\" is not listed."))
}

#[when(expr = "the players of the team {string} of {string} are asked for")]
async fn the_players_of_the_team_are_asked_for(
    world: &mut WebWorld,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/teams/{}/players",
        tournament_at(world, &tournament),
        team_part(world, &tournament, &team)
    );
    told(world, Method::GET, &path, None).await;
}

#[when(
    expr = "the players of the team {string} of {string} are asked for at the address they were at"
)]
async fn the_players_of_the_team_are_asked_for_where_they_were(
    world: &mut WebWorld,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/teams/{}/players",
        where_it_was(world, &tournament),
        team_part(world, &tournament, &team)
    );
    asked_as_caller(world, &path).await;
}

#[when("the players of a team that is not there are asked for")]
async fn the_players_of_a_team_that_is_not_there_are_asked_for(world: &mut WebWorld) {
    let path = format!(
        "{}/teams/{NOBODY}/players",
        tournament_at(world, "Spring Tests")
    );
    told(world, Method::GET, &path, None).await;
}

#[when("the players of a team of a tournament that is not there are asked for")]
async fn the_players_of_a_team_of_a_tournament_that_is_not_there(world: &mut WebWorld) {
    let path = format!("/api/v1/tournaments/{NOBODY}/teams/{NOBODY}/players");
    told(world, Method::GET, &path, None).await;
}

#[then(expr = "the team's players listed hold {string}")]
async fn the_teams_players_listed_hold(world: &mut WebWorld, name: String) {
    team_player_listed(world, &name);
}

#[then(expr = "the team's players listed do not hold {string}")]
async fn the_teams_players_listed_do_not_hold(world: &mut WebWorld, name: String) {
    assert!(
        !team_players_of(world)
            .iter()
            .any(|each| each.get("name").and_then(Value::as_str) == Some(name.as_str())),
        "\"{name}\" is listed."
    );
}

#[then(expr = "the team's players listed hold {string} before {string}")]
async fn the_teams_players_listed_hold_before(world: &mut WebWorld, first: String, second: String) {
    in_order(&names_in(&team_players_of(world)), &first, &second);
}

#[then(expr = "the team's player {string} listed has not played")]
async fn the_teams_player_listed_has_not_played(world: &mut WebWorld, name: String) {
    assert_eq!(
        team_player_listed(world, &name).get("hasPlayed"),
        Some(&Value::Bool(false))
    );
}

#[then(expr = "the team's player {string} listed is tied to the world ranking player {string}")]
async fn the_teams_player_listed_is_tied_to(world: &mut WebWorld, name: String, tied_to: String) {
    let id = world_ranking_player_id(&tied_to, None).await;
    let player = team_player_listed(world, &name);
    assert_eq!(
        player.get("worldRankingPlayerId"),
        Some(&Value::String(id)),
        "{player}"
    );
}

#[then(expr = "the team's player {string} listed is known to the world rankings as {string}")]
async fn the_teams_player_listed_is_known_to_the_world_rankings_as(
    world: &mut WebWorld,
    name: String,
    known: String,
) {
    assert_eq!(
        team_player_listed(world, &name).get("worldRankingName"),
        Some(&Value::String(known))
    );
}

// ---- Correcting a team's player

/// What the scenario said the team's player is to be called.
struct TeamPlayerCalled(String);

#[given(expr = "the team's player is to be called {string}")]
async fn the_teams_player_is_to_be_called(world: &mut WebWorld, name: String) {
    world.keep(TeamPlayerCalled(name));
}

async fn correct_team_player(
    world: &mut WebWorld,
    tournament: &str,
    team: &str,
    part: &str,
    called: &str,
) {
    let name = world
        .kept::<TeamPlayerCalled>()
        .map_or_else(|| called.to_owned(), |TeamPlayerCalled(name)| name.clone());
    let path = format!(
        "{}/teams/{}/players/{part}/correct",
        tournament_at(world, tournament),
        team_part(world, tournament, team)
    );
    told(world, Method::POST, &path, Some(json!({ "name": name }))).await;
}

#[given(expr = "the team's player {string} of {string} in {string} is corrected")]
#[when(expr = "the team's player {string} of {string} in {string} is corrected")]
async fn the_teams_player_is_corrected(
    world: &mut WebWorld,
    player: String,
    team: String,
    tournament: String,
) {
    let part = team_player_part(world, &tournament, &player);
    correct_team_player(world, &tournament, &team, &part, &player).await;
}

#[when(
    expr = "the team's player {string} of {string} in {string} is corrected at the address it was at"
)]
async fn the_teams_player_is_corrected_where_it_was(
    world: &mut WebWorld,
    player: String,
    team: String,
    tournament: String,
) {
    let path = format!(
        "{}/teams/{}/players/{}",
        where_it_was(world, &tournament),
        team_part(world, &tournament, &team),
        team_player_part(world, &tournament, &player)
    );
    told(world, Method::PUT, &path, Some(json!({ "name": player }))).await;
}

#[when(expr = "a team's player who is not there is corrected in {string} of {string}")]
async fn a_teams_player_who_is_not_there_is_corrected(
    world: &mut WebWorld,
    team: String,
    tournament: String,
) {
    correct_team_player(world, &tournament, &team, NOBODY, "Nobody").await;
}

// ---- Correcting a test

/// What the scenario said the test is to be changed to.
#[derive(Default)]
struct TestChange {
    expected_matches: Option<i64>,
    starts: Option<String>,
    finishes: Option<String>,
    between: Option<(String, String)>,
}

#[given(expr = "the test is to expect {int} matches")]
async fn the_test_is_to_expect_matches(world: &mut WebWorld, matches: i64) {
    world.kept_mut::<TestChange>().expected_matches = Some(matches);
}

#[given(expr = "the test is to start on {string} and finish on {string}")]
async fn the_test_is_to_start_and_finish_on(
    world: &mut WebWorld,
    starts: String,
    finishes: String,
) {
    let change = world.kept_mut::<TestChange>();
    change.starts = Some(starts);
    change.finishes = Some(finishes);
}

#[given(expr = "the test is to be between {string} and {string}")]
async fn the_test_is_to_be_between(world: &mut WebWorld, first: String, second: String) {
    world.kept_mut::<TestChange>().between = Some((first, second));
}

async fn correct_test(
    world: &mut WebWorld,
    tournament: &str,
    path: &str,
    request: Map<String, Value>,
) {
    let change = world.kept_mut::<TestChange>();
    let (expected_matches, starts, finishes, between) = (
        change.expected_matches,
        change.starts.clone(),
        change.finishes.clone(),
        change.between.clone(),
    );
    let mut body = request;
    if let Some(expected_matches) = expected_matches {
        body.insert("expectedMatches".to_owned(), json!(expected_matches));
    }
    if let Some(starts) = starts {
        body.insert("starts".to_owned(), Value::String(starts));
    }
    if let Some(finishes) = finishes {
        body.insert("finishes".to_owned(), Value::String(finishes));
    }
    if let Some((first, second)) = between {
        body.insert(
            "firstTeam".to_owned(),
            Value::String(team_part(world, tournament, &first)),
        );
        body.insert(
            "secondTeam".to_owned(),
            Value::String(team_part(world, tournament, &second)),
        );
    }
    told(world, Method::POST, path, Some(Value::Object(body))).await;
}

// The test as it was added, with each team named by the part of its id after the slash, and the
// part of the test's own id.
fn test_as_added(world: &WebWorld, tournament: &str, test: &str) -> (String, Map<String, Value>) {
    let kept = world
        .tests
        .get(&within(tournament, test))
        .cloned()
        .unwrap_or_else(|| panic!("No test called {test}."));
    let mut request = kept.request;
    for side in ["firstTeam", "secondTeam"] {
        let id = said_as_text(request.get(side));
        request.insert(side.to_owned(), Value::String(part_of(&id).to_owned()));
    }
    (part_of(&kept.id).to_owned(), request)
}

#[given(expr = "the test {string} of {string} is corrected")]
#[when(expr = "the test {string} of {string} is corrected")]
async fn the_test_is_corrected(world: &mut WebWorld, test: String, tournament: String) {
    let (part, request) = test_as_added(world, &tournament, &test);
    let path = format!("{}/tests/{part}/correct", tournament_at(world, &tournament));
    correct_test(world, &tournament, &path, request).await;
}

#[when(expr = "the test {string} of {string} is corrected at the address it was at")]
async fn the_test_is_corrected_where_it_was(
    world: &mut WebWorld,
    test: String,
    tournament: String,
) {
    let (part, request) = test_as_added(world, &tournament, &test);
    let path = format!("{}/tests/{part}", where_it_was(world, &tournament));
    told(world, Method::PUT, &path, Some(Value::Object(request))).await;
}

#[when(expr = "a test that is not there is corrected in {string}")]
async fn a_test_that_is_not_there_is_corrected(world: &mut WebWorld, tournament: String) {
    let request = json!({
        "firstTeam": team_part(world, &tournament, "Australia"),
        "secondTeam": team_part(world, &tournament, "England"),
        "starts": "2026-10-03",
        "finishes": "2026-10-03",
        "expectedMatches": 1,
        "bestOf": 1,
    });
    let Value::Object(request) = request else {
        unreachable!("written as an object")
    };
    let path = format!(
        "{}/tests/{NOBODY}/correct",
        tournament_at(world, &tournament)
    );
    correct_test(world, &tournament, &path, request).await;
}

#[then(expr = "the test between {string} and {string} listed expects {int} matches")]
async fn the_test_listed_expects_matches(
    world: &mut WebWorld,
    first: String,
    second: String,
    matches: i64,
) {
    let team_named = |each: &Value, at: usize| {
        each.get("teams")
            .and_then(Value::as_array)
            .and_then(|teams| teams.get(at))
            .and_then(|team| team.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let found = list_of(world, "competitions")
        .into_iter()
        .find(|each| {
            each.get("kind").and_then(Value::as_str) == Some("test")
                && team_named(each, 0).as_deref() == Some(first.as_str())
                && team_named(each, 1).as_deref() == Some(second.as_str())
        })
        .expect("That test is not listed.");
    assert_eq!(found.get("expectedMatches"), Some(&json!(matches)));
}
