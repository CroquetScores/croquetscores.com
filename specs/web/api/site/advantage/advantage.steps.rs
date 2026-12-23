//! What a manager sends the website's own interface about Advantage Golf Croquet, and what it
//! answers (`advantage.feature`): whether it is offered, and the competitions and tests that are
//! played as Advantage.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::{
    MANAGER, answered_of, asked, bare, made, scene_of, scene_read, tournament_id_of, within,
};
use crate::api_v1_api_of_apps::said_as_text;
use crate::support::already_there::tournaments::create_tournament;
use crate::support::running::control::{AccountToMake, ask, encoded, make_account, session_for};
use crate::support::running::site::site_told;
use crate::support::world::WebWorld;

/// What `object` holds, as a map, for a request that is said over it.
fn map_of(object: Value) -> Map<String, Value> {
    match object {
        Value::Object(map) => map,
        other => unreachable!("{other} was written as an object"),
    }
}

/// The first three letters of a team's name, as its short name, in capitals.
fn short_name(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

/// The day a tournament the scenario made starts, as its request said it.
fn day_of_the_start(world: &WebWorld, tournament: &str) -> String {
    let starts = world
        .tournaments
        .get(tournament)
        .and_then(|made| made.request.get("starts"));
    said_as_text(starts).chars().take(10).collect()
}

// The tournament a scenario made, as the manager of it, signed in.
#[given(expr = "a manager of a golf croquet tournament {string}, signed in")]
async fn a_manager_of_a_golf_croquet_tournament_signed_in(world: &mut WebWorld, name: String) {
    make_account(&AccountToMake {
        email_address: MANAGER.to_owned(),
        name: Some("Ollie Organiser".to_owned()),
        ..AccountToMake::default()
    })
    .await;
    world.api_session = Some(session_for(MANAGER).await);
    create_tournament(
        world,
        MANAGER,
        &name,
        None,
        &map_of(json!({ "sport": "gc" })),
    )
    .await;
    let id = bare(&tournament_id_of(world, &name), "tournament");
    let scene = scene_of(world);
    scene.usual.clone_from(&name);
    scene.set_tournament(&name, id);
}

#[given(
    expr = "a golf croquet teams tournament {string} with the teams {string} and {string}, managed by the signed-in reader"
)]
async fn a_golf_croquet_teams_tournament_with_the_teams(
    world: &mut WebWorld,
    name: String,
    first: String,
    second: String,
) {
    create_tournament(
        world,
        MANAGER,
        &name,
        None,
        &map_of(json!({ "sport": "gc", "format": "Teams" })),
    )
    .await;
    let tournament = tournament_id_of(world, &name);
    let id = bare(&tournament, "tournament");
    scene_of(world).set_tournament(&name, id);
    for team in [&first, &second] {
        let id = made(
            "add the team",
            "/tournaments/teams",
            json!({
                "manager": MANAGER,
                "tournament": tournament,
                "team": { "name": team, "shortName": short_name(team) },
            }),
        )
        .await;
        scene_of(world).teams.insert(within(&name, team), id);
    }
}

// The site is told what a deployment is told, and the scenario talks to it from then on. Told
// nothing is the site as it was started, which is told nothing.
#[given("the site is told Advantage Golf Croquet is offered")]
async fn the_site_is_told_advantage_golf_croquet_is_offered(world: &mut WebWorld) {
    world.base_url = site_told(&[("ADVANTAGE_GOLF_CROQUET", "true")])
        .await
        .base_url;
}

#[given("the site is told nothing about Advantage Golf Croquet")]
async fn the_site_is_told_nothing_about_advantage_golf_croquet(world: &mut WebWorld) {
    assert!(!world.base_url.is_empty(), "The scenario has no site.");
}

#[given("the site is no longer told Advantage Golf Croquet is offered")]
async fn the_site_is_no_longer_told_advantage_golf_croquet_is_offered(world: &mut WebWorld) {
    world.base_url = site_told(&[("ADVANTAGE_GOLF_CROQUET", "false")])
        .await
        .base_url;
}

// Competitions already there, added by the control as the manager, with the rules the scenario
// says.
async fn added_block(world: &mut WebWorld, name: &str, rules: Option<Value>) {
    let usual = scene_read(world).usual.clone();
    let mut body = map_of(json!({
        "manager": MANAGER,
        "tournament": tournament_id_of(world, &usual),
        "name": name,
    }));
    if let Some(rules) = rules {
        body.insert("rules".to_owned(), rules);
    }
    let id = made("add the block", "/tournaments/blocks", Value::Object(body)).await;
    scene_of(world)
        .competitions
        .insert(within(&usual, name), id);
}

#[given(expr = "the block {string} has been added to the tournament")]
async fn the_block_has_been_added_to_the_tournament(world: &mut WebWorld, name: String) {
    added_block(world, &name, None).await;
}

#[given(expr = "the block {string} has been added to the tournament as Advantage")]
async fn the_block_has_been_added_to_the_tournament_as_advantage(
    world: &mut WebWorld,
    name: String,
) {
    added_block(world, &name, Some(json!({ "advantage": true }))).await;
}

// A score is kept in the block between two players entered in it, and what it was is of no
// matter: only that the block has one.
#[given(expr = "the block {string} has a game kept")]
async fn the_block_has_a_game_kept(world: &mut WebWorld, name: String) {
    let usual = scene_read(world).usual.clone();
    let tournament = tournament_id_of(world, &usual);
    let block = scene_read(world)
        .competitions
        .get(&within(&usual, &name))
        .unwrap_or_else(|| panic!("The tournament has no block {name}."))
        .clone();
    let mut entered = Vec::new();
    for player in ["Sam Someone", "Alex Another"] {
        let player_id = made(
            "add the player",
            "/tournaments/players",
            json!({ "manager": MANAGER, "tournament": tournament, "player": { "name": player } }),
        )
        .await;
        entered.push(
            made(
                "enter the player",
                "/competitions/players",
                json!({
                    "manager": MANAGER,
                    "tournament": tournament,
                    "competition": block,
                    "player": player_id,
                }),
            )
            .await,
        );
    }
    // As the block asks: hoops and targets in one that is Advantage, and points in one that is
    // not, since a score typed as points is refused there.
    let advantage = competitions_kept(world, &usual)
        .await
        .iter()
        .find(|each| each["id"] == block.as_str())
        .is_some_and(|found| found["rules"]["advantage"] == true);
    let mut body = map_of(json!({
        "manager": MANAGER,
        "tournament": tournament,
        "competition": block,
        "winner": entered[0],
        "loser": entered[1],
    }));
    let score = if advantage {
        json!({ "winnerHoops": 7, "winnerTarget": 7, "loserHoops": 3, "loserTarget": 7 })
    } else {
        json!({ "winnerScore": "7", "loserScore": "3" })
    };
    body.extend(map_of(score));
    made("add the game", "/competitions/games", Value::Object(body)).await;
}

#[given(expr = "the test between {string} and {string} has been added to {string}")]
async fn the_test_between_has_been_added_to(
    world: &mut WebWorld,
    first: String,
    second: String,
    tournament: String,
) {
    let scene = scene_read(world);
    let (Some(one), Some(other)) = (
        scene.teams.get(&within(&tournament, &first)).cloned(),
        scene.teams.get(&within(&tournament, &second)).cloned(),
    ) else {
        panic!("Teams not made.");
    };
    let day = day_of_the_start(world, &tournament);
    let id = made(
        "add the test",
        "/tournaments/tests",
        json!({
            "manager": MANAGER,
            "tournament": tournament_id_of(world, &tournament),
            "test": {
                "firstTeam": one,
                "secondTeam": other,
                "starts": day,
                "finishes": day,
                "expectedMatches": 1,
                "bestOf": 1,
            },
        }),
    )
    .await;
    scene_of(world).competitions.insert(
        within(
            &tournament,
            &format!("{} v {}", short_name(&first), short_name(&second)),
        ),
        id,
    );
}

// What a request says of Advantage: yes, no, or nothing at all.
fn saying(said: &str) -> Map<String, Value> {
    match said {
        "it is Advantage" => map_of(json!({ "advantage": true })),
        "it is not Advantage" => map_of(json!({ "advantage": false })),
        _ => Map::new(),
    }
}

// A competition added by a request, as the competition dialog sends it.
#[when(
    regex = r#"^a request as "([^"]*)" adds the (block|knockout|Swiss) "([^"]*)" saying (it is Advantage|it is not Advantage|nothing of Advantage)$"#
)]
async fn a_request_adds_the_competition(
    world: &mut WebWorld,
    host: String,
    kind: String,
    name: String,
    said: String,
) {
    let scene = scene_read(world);
    let tournament = scene.tournament(&scene.usual).to_owned();
    let shape = match kind.as_str() {
        "knockout" => json!({ "kind": "knockout", "places": 4, "rounds": [1, 1] }),
        "Swiss" => json!({ "kind": "swiss", "bestOf": 1 }),
        _ => json!({ "kind": "block", "bestOf": 1, "rounds": 1 }),
    };
    let mut body = map_of(json!({ "name": name }));
    body.extend(map_of(shape));
    body.extend(saying(&said));
    asked(
        world,
        &host,
        Method::POST,
        &format!("/api/v1/tournaments/{tournament}/competitions"),
        Some(Value::Object(body)),
    )
    .await;
}

// A competition changed by a request: its kind is said, as the dialog says it, and its name is
// what it was unless the request calls it something else.
#[when(
    regex = r#"^a request as "([^"]*)" changes the block "([^"]*)" saying (it is Advantage|it is not Advantage)(?: and calling it "([^"]*)")?$"#
)]
async fn a_request_changes_the_block(
    world: &mut WebWorld,
    host: String,
    name: String,
    said: String,
    calling: String,
) {
    let scene = scene_read(world);
    let block = scene
        .competitions
        .get(&within(&scene.usual, &name))
        .unwrap_or_else(|| panic!("The tournament has no block {name}."))
        .clone();
    let tournament = scene.tournament(&scene.usual).to_owned();
    // A group that matched nothing arrives empty, which no name the feature gives is.
    let called = if calling.is_empty() { name } else { calling };
    let mut body = map_of(json!({ "kind": "block", "name": called, "bestOf": 1, "rounds": 1 }));
    body.extend(saying(&said));
    asked(
        world,
        &host,
        Method::POST,
        &format!(
            "/api/v1/tournaments/{tournament}/competitions/{}/change",
            bare(&block, "competition")
        ),
        Some(Value::Object(body)),
    )
    .await;
}

fn test_body(world: &WebWorld, tournament: &str, first: &str, second: &str, said: &str) -> Value {
    let scene = scene_read(world);
    let team = |name: &str| {
        let id = scene
            .teams
            .get(&within(tournament, name))
            .unwrap_or_else(|| panic!("No team called {name} was made."));
        bare(id, "team")
    };
    let day = day_of_the_start(world, tournament);
    let mut body = map_of(json!({
        "firstTeam": team(first),
        "secondTeam": team(second),
        "starts": day,
        "finishes": day,
        "expectedMatches": 1,
        "bestOf": 1,
        "group": "",
    }));
    body.extend(saying(said));
    Value::Object(body)
}

#[when(
    regex = r#"^a request as "([^"]*)" adds the test between "([^"]*)" and "([^"]*)" saying (it is Advantage)$"#
)]
async fn a_request_adds_the_test_between(
    world: &mut WebWorld,
    host: String,
    first: String,
    second: String,
    said: String,
) {
    let scene = scene_read(world);
    let tournament = scene.last_tournament();
    let id = scene.tournament(&tournament).to_owned();
    let body = test_body(world, &tournament, &first, &second, &said);
    asked(
        world,
        &host,
        Method::POST,
        &format!("/api/v1/tournaments/{id}/tests"),
        Some(body),
    )
    .await;
}

#[when(regex = r#"^a request as "([^"]*)" changes the test "([^"]*)" saying (it is Advantage)$"#)]
async fn a_request_changes_the_test(
    world: &mut WebWorld,
    host: String,
    name: String,
    said: String,
) {
    let scene = scene_read(world);
    let tournament = scene.last_tournament();
    let (first, second) = name
        .split_once(" v ")
        .unwrap_or_else(|| panic!("{name} is not said as one team v another."));
    // The test is between the teams whose short names are in its name.
    let prefix = format!("{tournament}\u{0}");
    let team_called = |short: &str| -> String {
        scene
            .teams
            .keys()
            .filter_map(|key| key.strip_prefix(&prefix))
            .find(|team| short_name(team) == short)
            .unwrap_or_else(|| panic!("No team of {tournament} is known for short as {short}."))
            .to_owned()
    };
    let (first, second) = (team_called(first), team_called(second));
    let test = scene
        .competitions
        .get(&within(&tournament, &name))
        .unwrap_or_else(|| panic!("The tournament has no test {name}."))
        .clone();
    let id = scene.tournament(&tournament).to_owned();
    let body = test_body(world, &tournament, &first, &second, &said);
    asked(
        world,
        &host,
        Method::POST,
        &format!(
            "/api/v1/tournaments/{id}/tests/{}/correct",
            bare(&test, "competition")
        ),
        Some(body),
    )
    .await;
}

#[when(regex = r#"^a request as "([^"]*)" asks whether Advantage is offered$"#)]
async fn a_request_asks_whether_advantage_is_offered(world: &mut WebWorld, host: String) {
    asked(
        world,
        &host,
        Method::GET,
        "/api/v1/advantage-golf-croquet",
        None,
    )
    .await;
}

// Where the website's own pages asked before the API was asked.
#[when(
    regex = r#"^a request as "([^"]*)" asks whether Advantage is offered at the address it was at$"#
)]
async fn a_request_asks_whether_advantage_is_offered_where_it_was(
    world: &mut WebWorld,
    host: String,
) {
    asked(world, &host, Method::GET, "/advantage-golf-croquet", None).await;
}

#[when(regex = r#"^a request as "([^"]*)" lists the tournament's competitions$"#)]
async fn a_request_lists_the_tournaments_competitions(world: &mut WebWorld, host: String) {
    let scene = scene_read(world);
    let tournament = scene.tournament(&scene.usual).to_owned();
    asked(
        world,
        &host,
        Method::GET,
        &format!("/tournaments/{tournament}/competitions"),
        None,
    )
    .await;
}

#[then("the request is answered as done")]
async fn the_request_is_answered_as_done(world: &mut WebWorld) {
    let answer = answered_of(world);
    assert!(
        answer.status == 201 || answer.status == 204,
        "The request was answered {}: {}",
        answer.status,
        answer.shown()
    );
}

#[then("the request is answered as not found")]
async fn the_request_is_answered_as_not_found(world: &mut WebWorld) {
    let answer = answered_of(world);
    assert_eq!(answer.status, 404, "{}", answer.shown());
}

#[then(expr = "the request is refused with {string}")]
async fn the_request_is_refused_with(world: &mut WebWorld, code: String) {
    let answer = answered_of(world);
    assert_eq!(answer.status, 422, "{}", answer.shown());
    // Said as `code` by the public API and as `error` by the website's own.
    let said = answer
        .field("code")
        .filter(|code| !code.is_null())
        .or_else(|| answer.field("error"));
    assert_eq!(said, Some(&Value::String(code)), "{}", answer.shown());
}

#[then(regex = r"^the answer is that it is (offered|not offered)$")]
async fn the_answer_is_that_it_is(world: &mut WebWorld, which: String) {
    let answer = answered_of(world);
    assert_eq!(answer.status, 200, "{}", answer.shown());
    assert_eq!(
        answer.field("offered"),
        Some(&Value::Bool(which == "offered")),
        "{}",
        answer.shown()
    );
}

/// The competitions the tournament the scenario calls `tournament` holds now, as the site keeps
/// them. Read as plain JSON rather than by `support::running::kept`, whose reading of a
/// competition's rules takes the most hoops to be a whole number, which the site writes as `13.0`,
/// and refuses the whole tournament for it; nothing here reads the most hoops.
///
/// # Panics
///
/// Where the scenario made no tournament called `tournament`, or the site will not say.
async fn competitions_kept(world: &WebWorld, tournament: &str) -> Vec<Value> {
    let id = tournament_id_of(world, tournament);
    let answer = ask(&format!("/tournaments/kept?id={}", encoded(&id))).await;
    assert_eq!(
        answer.status, 200,
        "The site would not say what {tournament} holds."
    );
    let kept: Value = answer.json();
    kept["competitions"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("The site said no competitions of {tournament}: {kept}"))
}

// What the tournament holds, from the site and not from the answer to a request, since a refused
// request is meant to have kept nothing.
async fn competition_named(world: &WebWorld, tournament: &str, name: &str) -> Option<Value> {
    competitions_kept(world, tournament)
        .await
        .into_iter()
        .find(|each| each["name"] == name)
}

#[then(regex = r#"^the tournament has the competition "([^"]*)"$"#)]
async fn the_tournament_has_the_competition(world: &mut WebWorld, name: String) {
    let usual = scene_read(world).usual.clone();
    assert!(
        competition_named(world, &usual, &name).await.is_some(),
        "The tournament has no competition {name}."
    );
}

#[then(regex = r#"^the tournament has no competition "([^"]*)"$"#)]
async fn the_tournament_has_no_competition(world: &mut WebWorld, name: String) {
    let usual = scene_read(world).usual.clone();
    let found = competition_named(world, &usual, &name).await;
    assert!(found.is_none(), "The tournament has {found:?}.");
}

#[then(regex = r#"^the tournament "([^"]*)" has no competition "([^"]*)"$"#)]
async fn the_named_tournament_has_no_competition(
    world: &mut WebWorld,
    tournament: String,
    name: String,
) {
    let found = competition_named(world, &tournament, &name).await;
    assert!(found.is_none(), "{tournament} has {found:?}.");
}

#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?Advantage$"#)]
async fn the_tournaments_competition_is_advantage(world: &mut WebWorld, name: String, not: String) {
    let usual = scene_read(world).usual.clone();
    let found = competition_named(world, &usual, &name)
        .await
        .unwrap_or_else(|| panic!("The tournament has no competition {name}."));
    assert_eq!(
        found["rules"]["advantage"],
        Value::Bool(not.is_empty()),
        "{found}"
    );
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" is (not )?Advantage$"#)]
async fn the_competition_of_is_advantage(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    not: String,
) {
    let found = competition_named(world, &tournament, &name)
        .await
        .unwrap_or_else(|| panic!("{tournament} has no competition {name}."));
    assert_eq!(
        found["rules"]["advantage"],
        Value::Bool(not.is_empty()),
        "{found}"
    );
}

#[then(regex = r#"^the list says the competition "([^"]*)" is (not )?Advantage$"#)]
async fn the_list_says_the_competition_is_advantage(
    world: &mut WebWorld,
    name: String,
    not: String,
) {
    let answer = answered_of(world);
    assert_eq!(answer.status, 200, "{}", answer.shown());
    let listed = answer
        .field("competitions")
        .and_then(Value::as_array)
        .and_then(|competitions| {
            competitions
                .iter()
                .find(|each| each["name"] == name.as_str())
        })
        .unwrap_or_else(|| panic!("The list has no competition {name}."));
    assert_eq!(listed["advantage"], Value::Bool(not.is_empty()), "{listed}");
}
