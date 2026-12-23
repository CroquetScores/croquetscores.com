//! The public API's answers about a competition: its standings, its games and its players
//! (`standings.feature`, `games.feature`, `players.feature`), and the competition itself
//! (`competition.feature`), asked as an app asks: plain requests, with the key as a bearer token
//! when it has one. The steps of the players listed serve a tournament's players as well
//! (`tournament.feature`), whose answer lists them under the same name.
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::{tournament_id_of, within};
use crate::api_v1_api_of_apps::{
    answered, asked, bearer, said_as_text, scene_of, the_mark_it_gave, with_that_key,
};
use crate::support::browsing::ids::part_of;
use crate::support::world::WebWorld;

/// Which competition the last step read, so that the steps after it can say what ids it has.
struct Reading {
    tournament: String,
    competition: String,
}

fn id_of_competition(world: &WebWorld, tournament: &str, competition: &str) -> String {
    world
        .competitions
        .get(&within(tournament, competition))
        .cloned()
        .or_else(|| {
            world
                .tests
                .get(&within(tournament, competition))
                .map(|test| test.id.clone())
        })
        .unwrap_or_else(|| panic!("No competition called {competition} was made."))
}

fn path_of(
    world: &mut WebWorld,
    what: &str,
    tournament: &str,
    competition: &str,
    as_competition_of: Option<&str>,
) -> String {
    world.keep(Reading {
        tournament: tournament.to_owned(),
        competition: competition.to_owned(),
    });
    format!(
        "/api/v1/tournaments/{}/competitions/{}/{what}",
        part_of(&tournament_id_of(
            world,
            as_competition_of.unwrap_or(tournament)
        )),
        part_of(&id_of_competition(world, tournament, competition))
    )
}

/// What a scenario asked last, asked again with the mark the first full answer gave, since a 304
/// repeats none.
async fn asked_again_with_the_mark(world: &mut WebWorld, path: &str) {
    let mark = the_mark_it_gave(world);
    let mut headers = with_that_key(world);
    headers.push(("if-none-match".to_owned(), mark));
    asked(world, path, &headers).await;
}

#[given(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read with that key$"#
)]
#[when(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read with that key$"#
)]
async fn read_with_that_key(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
) {
    scene_of(world).earlier = None;
    let path = path_of(world, &what, &tournament, &competition, None);
    let headers = with_that_key(world);
    asked(world, &path, &headers).await;
}

#[given(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read with no key$"#
)]
#[when(regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read with no key$"#)]
async fn read_with_no_key(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
) {
    let path = path_of(world, &what, &tournament, &competition, None);
    asked(world, &path, &[]).await;
}

#[when(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read with the key "([^"]*)"$"#
)]
async fn read_with_the_key(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
    key: String,
) {
    let path = path_of(world, &what, &tournament, &competition, None);
    asked(world, &path, &bearer(&key)).await;
}

#[when(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read again with that key and the mark it gave$"#
)]
async fn read_again_with_the_mark(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
) {
    let path = path_of(world, &what, &tournament, &competition, None);
    asked_again_with_the_mark(world, &path).await;
}

#[when(
    regex = r"^the (standings|games|players) of a competition in a tournament there is not are read with that key$"
)]
async fn read_in_a_tournament_there_is_not(world: &mut WebWorld, what: String) {
    let headers = with_that_key(world);
    asked(
        world,
        &format!("/api/v1/tournaments/not-a-tournament/competitions/not-a-competition/{what}"),
        &headers,
    )
    .await;
}

#[when(
    regex = r#"^the (standings|games|players) of a competition there is not in "([^"]*)" are read with that key$"#
)]
async fn read_of_a_competition_there_is_not(
    world: &mut WebWorld,
    what: String,
    tournament: String,
) {
    let headers = with_that_key(world);
    let path = format!(
        "/api/v1/tournaments/{}/competitions/not-a-competition/{what}",
        part_of(&tournament_id_of(world, &tournament))
    );
    asked(world, &path, &headers).await;
}

#[when(
    regex = r#"^the (standings|games|players) of "([^"]*)" of "([^"]*)" are read as a competition of "([^"]*)"$"#
)]
async fn read_as_a_competition_of(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
    other: String,
) {
    let path = path_of(world, &what, &tournament, &competition, Some(&other));
    let headers = with_that_key(world);
    asked(world, &path, &headers).await;
}

// The competition the answer begins with, which the standings and the games each say first.
fn head<'a>(world: &'a WebWorld, what: &str) -> &'a Value {
    answered(world)
        .field("competition")
        .filter(|found| found.is_object())
        .unwrap_or_else(|| panic!("The {what} name no competition."))
}

/// What the competition the answer begins with says in `field`, where it says anything.
fn head_says<'a>(world: &'a WebWorld, what: &str, field: &str) -> Option<&'a Value> {
    head(world, what).get(field)
}

fn listed<'a>(world: &'a WebWorld, field: &str) -> &'a Vec<Value> {
    answered(world)
        .field(field)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("The API listed no {field}."))
}

fn both_of(world: &WebWorld) -> (String, String) {
    let found = world.kept::<Reading>().expect("No competition was read.");
    (found.tournament.clone(), found.competition.clone())
}

// The competition itself ---------------------------------------------------------

fn own_path(world: &mut WebWorld, tournament: &str, competition: &str) -> String {
    let path = path_of(world, "x", tournament, competition, None);
    path.strip_suffix("/x").unwrap_or(&path).to_owned()
}

#[given(expr = "the competition {string} of {string} is read with that key")]
#[when(expr = "the competition {string} of {string} is read with that key")]
async fn the_competition_is_read_with_that_key(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    scene_of(world).earlier = None;
    let path = own_path(world, &tournament, &competition);
    let headers = with_that_key(world);
    asked(world, &path, &headers).await;
}

#[when(expr = "the competition {string} of {string} is read with no key")]
async fn the_competition_is_read_with_no_key(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = own_path(world, &tournament, &competition);
    asked(world, &path, &[]).await;
}

#[when(expr = "the competition {string} of {string} is read with the key {string}")]
async fn the_competition_is_read_with_the_key(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    key: String,
) {
    let path = own_path(world, &tournament, &competition);
    asked(world, &path, &bearer(&key)).await;
}

#[when(
    expr = "the competition {string} of {string} is read again with that key and the mark it gave"
)]
async fn the_competition_is_read_again_with_the_mark(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = own_path(world, &tournament, &competition);
    asked_again_with_the_mark(world, &path).await;
}

#[when("a competition in a tournament there is not is read with that key")]
async fn a_competition_in_a_tournament_there_is_not_is_read(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(
        world,
        "/api/v1/tournaments/not-a-tournament/competitions/not-a-competition",
        &headers,
    )
    .await;
}

#[when(expr = "a competition there is not in {string} is read with that key")]
async fn a_competition_there_is_not_is_read(world: &mut WebWorld, tournament: String) {
    let headers = with_that_key(world);
    let path = format!(
        "/api/v1/tournaments/{}/competitions/not-a-competition",
        part_of(&tournament_id_of(world, &tournament))
    );
    asked(world, &path, &headers).await;
}

/// What the competition read says in `field`, where it says anything.
fn competition_read<'a>(world: &'a WebWorld, field: &str) -> Option<&'a Value> {
    answered(world).field(field)
}

#[then("the competition read says its id")]
async fn the_competition_read_says_its_id(world: &mut WebWorld) {
    let (tournament, competition) = both_of(world);
    assert_eq!(
        competition_read(world, "id"),
        Some(&Value::String(id_of_competition(
            world,
            &tournament,
            &competition
        )))
    );
}

#[then(expr = "the competition read says its name is {string}")]
async fn the_competition_read_says_its_name_is(world: &mut WebWorld, name: String) {
    assert_eq!(competition_read(world, "name"), Some(&Value::String(name)));
}

#[then(expr = "the competition read says its kind is {string}")]
async fn the_competition_read_says_its_kind_is(world: &mut WebWorld, kind: String) {
    assert_eq!(competition_read(world, "kind"), Some(&Value::String(kind)));
}

#[then(expr = "the competition read says its uri is {string}")]
async fn the_competition_read_says_its_uri_is(world: &mut WebWorld, uri: String) {
    assert_eq!(competition_read(world, "uri"), Some(&Value::String(uri)));
}

#[then(expr = "the competition read says its uri begins {string}")]
async fn the_competition_read_says_its_uri_begins(world: &mut WebWorld, start: String) {
    let uri = said_as_text(competition_read(world, "uri"));
    assert!(uri.starts_with(&start), "{uri}");
}

#[then(expr = "the competition read says it last changed at {string}")]
async fn the_competition_read_says_it_last_changed_at(world: &mut WebWorld, moment: String) {
    assert_eq!(
        competition_read(world, "changedAt"),
        Some(&Value::String(moment))
    );
}

#[then("the competition read says its href is its own address in the API")]
async fn the_competition_read_says_its_href(world: &mut WebWorld) {
    let (tournament, competition) = both_of(world);
    let own = own_path(world, &tournament, &competition);
    assert_eq!(competition_read(world, "href"), Some(&Value::String(own)));
}

#[then(
    regex = r"^the competition read says its (games|players|standings) are at its own address in the API$"
)]
async fn the_competition_read_says_where_its_part_is(world: &mut WebWorld, part: String) {
    let (tournament, competition) = both_of(world);
    let own = own_path(world, &tournament, &competition);
    assert_eq!(
        competition_read(world, &part),
        Some(&Value::String(format!("{own}/{part}")))
    );
}

#[then(expr = "the competition read says it is played in {int} round(s)")]
async fn the_competition_read_says_it_is_played_in_rounds(world: &mut WebWorld, rounds: i64) {
    assert_eq!(competition_read(world, "rounds"), Some(&json!(rounds)));
}

#[then(regex = r"^the competition read says no (standings|players|rounds)$")]
async fn the_competition_read_says_no(world: &mut WebWorld, part: String) {
    assert_eq!(competition_read(world, &part), None);
}

// What the answer begins with ---------------------------------------------------

#[then(regex = r#"^the (standings|games|players) are of the competition "([^"]*)", an? (\w+)$"#)]
async fn are_of_the_competition(world: &mut WebWorld, what: String, name: String, kind: String) {
    let (tournament, _) = both_of(world);
    assert_eq!(
        head_says(world, &what, "name"),
        Some(&Value::String(name.clone()))
    );
    assert_eq!(head_says(world, &what, "kind"), Some(&Value::String(kind)));
    assert_eq!(
        head_says(world, &what, "id"),
        Some(&Value::String(id_of_competition(world, &tournament, &name)))
    );
}

#[then(
    regex = r#"^the (standings|games|players) say where the API tells of the competition "([^"]*)"$"#
)]
async fn say_where_the_api_tells_of_the_competition(
    world: &mut WebWorld,
    what: String,
    name: String,
) {
    let (tournament, _) = both_of(world);
    let href = format!(
        "/api/v1/tournaments/{}/competitions/{}",
        part_of(&tournament_id_of(world, &tournament)),
        part_of(&id_of_competition(world, &tournament, &name))
    );
    assert_eq!(head_says(world, &what, "href"), Some(&Value::String(href)));
}

#[then(regex = r#"^the (standings|games|players) say the competition last changed at "([^"]*)"$"#)]
async fn say_the_competition_last_changed_at(world: &mut WebWorld, what: String, moment: String) {
    assert_eq!(
        head_says(world, &what, "changedAt"),
        Some(&Value::String(moment))
    );
}

// Standings ---------------------------------------------------------------------

fn standing_of<'a>(world: &'a WebWorld, name: &str) -> &'a Value {
    listed(world, "standings")
        .iter()
        .find(|each| each.get("name").and_then(Value::as_str) == Some(name))
        .unwrap_or_else(|| panic!("{name} is not in the standings."))
}

#[then(regex = r#"^the standings list "([^"]*)" and then "([^"]*)"$"#)]
async fn the_standings_list(world: &mut WebWorld, first: String, second: String) {
    let names: Vec<Value> = listed(world, "standings")
        .iter()
        .map(|each| each.get("name").cloned().unwrap_or(Value::Null))
        .collect();
    assert_eq!(names, [json!(first), json!(second)]);
}

// Each said as one step, by what it says and the field it reads.
#[then(
    regex = r#"^the standing of "([^"]*)" says (their place is|they have played|they have won|they have lost|their net games are|their net hoops are|they are) (-?\d+)( games| in the block's order)?$"#
)]
async fn the_standing_says(
    world: &mut WebWorld,
    name: String,
    said: String,
    value: i64,
    after: String,
) {
    let field = match (said.as_str(), after.as_str()) {
        ("their place is", "") => "position",
        ("they have played", "") => "played",
        ("they have won", "") => "won",
        ("they have lost", "") => "lost",
        ("they have won", " games") => "gamesWon",
        ("their net games are", "") => "netGames",
        ("their net hoops are", "") => "netHoops",
        ("they are", " in the block's order") => "displayOrder",
        _ => panic!("No step says the standing of {name} says {said} {value}{after}."),
    };
    assert_eq!(standing_of(world, &name).get(field), Some(&json!(value)));
}

#[then(expr = "the standing of {string} says a mark of itself")]
async fn the_standing_says_a_mark_of_itself(world: &mut WebWorld, name: String) {
    let mark = said_as_text(standing_of(world, &name).get("etag"));
    assert!(is_a_mark(&mark), "{mark}");
}

#[then(expr = "the standing of {string} says they have withdrawn")]
async fn the_standing_says_they_have_withdrawn(world: &mut WebWorld, name: String) {
    assert_eq!(
        standing_of(world, &name).get("withdrawn"),
        Some(&Value::Bool(true))
    );
}

#[then(expr = "the standing of {string} says they have no place")]
async fn the_standing_says_they_have_no_place(world: &mut WebWorld, name: String) {
    assert_eq!(
        standing_of(world, &name).get("position"),
        Some(&Value::Null)
    );
}

#[then(expr = "the standing of {string} says the place is shared")]
async fn the_standing_says_the_place_is_shared(world: &mut WebWorld, name: String) {
    assert_eq!(
        standing_of(world, &name).get("shared"),
        Some(&Value::Bool(true))
    );
}

#[then(expr = "the standing of {string} says nothing of matches lost")]
async fn the_standing_says_nothing_of_matches_lost(world: &mut WebWorld, name: String) {
    assert_eq!(standing_of(world, &name).get("lost"), None);
}

#[then(expr = "the standing of {string} says nothing of net games")]
async fn the_standing_says_nothing_of_net_games(world: &mut WebWorld, name: String) {
    assert_eq!(standing_of(world, &name).get("netGames"), None);
}

#[then(expr = "the standing of {string} says nothing of the block's order")]
async fn the_standing_says_nothing_of_the_blocks_order(world: &mut WebWorld, name: String) {
    assert_eq!(standing_of(world, &name).get("displayOrder"), None);
}

#[then(expr = "the standing of {string} names them by the id the tournament keeps them by")]
async fn the_standing_names_them_by_the_id(world: &mut WebWorld, name: String) {
    let (tournament, _) = both_of(world);
    let kept = world
        .players
        .get(&within(&tournament, &name))
        .map(|id| Value::String(id.clone()));
    assert_eq!(standing_of(world, &name).get("playerId").cloned(), kept);
}

// Games -------------------------------------------------------------------------

fn is_a_mark(said: &str) -> bool {
    regex::Regex::new(r#"^"[^"]+"$"#)
        .expect("the pattern")
        .is_match(said)
}

// A game and the players of it, whether it is listed or is in a match.
fn every_game(world: &WebWorld) -> Vec<&Value> {
    if let Some(games) = answered(world).field("games").and_then(Value::as_array) {
        return games.iter().collect();
    }
    listed(world, "matches")
        .iter()
        .flat_map(|game| {
            game.get("games")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .collect()
}

fn name_of(side: Option<&Value>) -> Option<&Value> {
    side.and_then(|side| side.get("name"))
}

fn is_the_game(game: &Value, winner: &str, loser: &str) -> bool {
    name_of(game.get("winner")).and_then(Value::as_str) == Some(winner)
        && name_of(game.get("loser")).and_then(Value::as_str) == Some(loser)
}

fn game_of<'a>(world: &'a WebWorld, winner: &str, loser: &str) -> &'a Value {
    every_game(world)
        .into_iter()
        .find(|each| is_the_game(each, winner, loser))
        .unwrap_or_else(|| panic!("No game of {winner} beating {loser}."))
}

/// What the side `side` of the game of `winner` beating `loser` says in `field`.
fn side_says<'a>(
    world: &'a WebWorld,
    winner: &str,
    loser: &str,
    side: &str,
    field: &str,
) -> Option<&'a Value> {
    game_of(world, winner, loser)
        .get(side)
        .and_then(|side| side.get(field))
}

#[then(regex = r#"^the games listed are "([^"]*)"(?: and "([^"]*)")?$"#)]
async fn the_games_listed_are(world: &mut WebWorld, first: String, second: String) {
    let said = |each: &Value| {
        format!(
            "{} beating {}",
            said_as_text(name_of(each.get("winner"))),
            said_as_text(name_of(each.get("loser")))
        )
    };
    let found: Vec<String> = listed(world, "games").iter().map(said).collect();
    // A second left out arrives empty, as no name a scenario gives a game is.
    let wanted = if second.is_empty() {
        vec![first]
    } else {
        vec![first, second]
    };
    assert_eq!(found, wanted);
}

#[then("no games are listed")]
async fn no_games_are_listed(world: &mut WebWorld) {
    assert_eq!(listed(world, "games"), &Vec::<Value>::new());
}

#[then(expr = "the game of {string} beating {string} says its id")]
async fn the_game_says_its_id(world: &mut WebWorld, winner: String, loser: String) {
    let (tournament, competition) = both_of(world);
    let id = world
        .games
        .get(&within(
            &within(&tournament, &competition),
            &format!("{winner}>{loser}"),
        ))
        .cloned()
        .expect("No such game was added.");
    assert_eq!(
        game_of(world, &winner, &loser).get("id"),
        Some(&Value::String(id))
    );
}

#[then(expr = "the game of {string} beating {string} says the winner scored {string}")]
async fn the_game_says_the_winner_scored(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    score: String,
) {
    assert_eq!(
        side_says(world, &winner, &loser, "winner", "score"),
        Some(&Value::String(score))
    );
}

#[then(expr = "the game of {string} beating {string} says the loser scored {string}")]
async fn the_game_says_the_loser_scored(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    score: String,
) {
    assert_eq!(
        side_says(world, &winner, &loser, "loser", "score"),
        Some(&Value::String(score))
    );
}

fn kept_player_id(world: &WebWorld, name: &str) -> Option<String> {
    let (tournament, _) = both_of(world);
    world
        .players
        .get(&within(&tournament, name))
        .or_else(|| world.team_players.get(&within(&tournament, name)))
        .cloned()
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" names the (winner|loser) by the id the tournament keeps them by$"#
)]
async fn the_game_names_the_side_by_the_id(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    side: String,
) {
    let who = if side == "winner" { &winner } else { &loser };
    assert_eq!(
        side_says(world, &winner, &loser, &side, "playerId").cloned(),
        kept_player_id(world, who).map(Value::String)
    );
}

#[then(expr = "the game of {string} beating {string} says a mark of itself")]
async fn the_game_says_a_mark_of_itself(world: &mut WebWorld, winner: String, loser: String) {
    let mark = said_as_text(game_of(world, &winner, &loser).get("etag"));
    assert!(is_a_mark(&mark), "{mark}");
}

// Each said as one step, by the field it reads and what that field holds.
#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" says it was (not drawn|drawn|withdrawn|played in no round)$"#
)]
async fn the_game_says_it_was(world: &mut WebWorld, winner: String, loser: String, said: String) {
    let (field, value) = match said.as_str() {
        "not drawn" => ("drawn", Value::Bool(false)),
        "drawn" => ("drawn", Value::Bool(true)),
        "withdrawn" => ("withdrawn", Value::Bool(true)),
        "played in no round" => ("round", Value::Null),
        _ => unreachable!("the step's pattern allows no other"),
    };
    assert_eq!(game_of(world, &winner, &loser).get(field), Some(&value));
}

#[then(expr = "the game of {string} beating {string} says it was played in round {int}")]
async fn the_game_says_it_was_played_in_round(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    round: i64,
) {
    assert_eq!(
        game_of(world, &winner, &loser).get("round"),
        Some(&json!(round))
    );
}

#[then(expr = "the game of {string} beating {string} says it last changed at {string}")]
async fn the_game_says_it_last_changed_at(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    moment: String,
) {
    assert_eq!(
        game_of(world, &winner, &loser).get("changedAt"),
        Some(&Value::String(moment))
    );
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" says its players (can|cannot) be changed$"#
)]
async fn the_game_says_its_players_can_be_changed(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    can: String,
) {
    assert_eq!(
        game_of(world, &winner, &loser).get("playersChangeable"),
        Some(&Value::Bool(can == "can"))
    );
}

#[then(
    expr = "the game of {string} beating {string} says nothing of whether its players can be changed"
)]
async fn the_game_says_nothing_of_its_players_changing(
    world: &mut WebWorld,
    winner: String,
    loser: String,
) {
    assert_eq!(
        game_of(world, &winner, &loser).get("playersChangeable"),
        None
    );
}

#[when(
    regex = r#"^the (standings|games|players) of "([^"]*)" in "([^"]*)" are read again with that key and the date it gave$"#
)]
async fn read_again_with_the_date(
    world: &mut WebWorld,
    what: String,
    competition: String,
    tournament: String,
) {
    let date = answered(world)
        .header("last-modified")
        .expect("The API gave no date.")
        .to_owned();
    let path = path_of(world, &what, &tournament, &competition, None);
    let mut headers = with_that_key(world);
    headers.push(("if-modified-since".to_owned(), date));
    asked(world, &path, &headers).await;
}

// Each said as one step, by the request header the answer names.
#[then(regex = r"^the API says the answer differs by the (key|session) it is asked with$")]
async fn the_answer_differs_by(world: &mut WebWorld, by: String) {
    let header = if by == "key" {
        "authorization"
    } else {
        "cookie"
    };
    let vary = answered(world).header("vary").unwrap_or_default();
    assert!(vary.to_lowercase().contains(header), "{vary}");
}

// A test's matches ---------------------------------------------------------------

fn match_between<'a>(world: &'a WebWorld, one: &str, other: &str) -> &'a Value {
    listed(world, "matches")
        .iter()
        .find(|found| {
            let names: Vec<Option<&str>> = found
                .get("players")
                .and_then(Value::as_array)
                .map_or_else(Vec::new, |players| {
                    players
                        .iter()
                        .map(|each| each.get("name").and_then(Value::as_str))
                        .collect()
                });
            names.first() == Some(&Some(one)) && names.get(1) == Some(&Some(other))
        })
        .unwrap_or_else(|| panic!("No match between {one} and {other}."))
}

#[then(expr = "the match between {string} and {string} says a mark of itself")]
async fn the_match_says_a_mark_of_itself(world: &mut WebWorld, one: String, other: String) {
    let mark = said_as_text(match_between(world, &one, &other).get("etag"));
    assert!(is_a_mark(&mark), "{mark}");
}

#[then(expr = "the answer lists a match between {string} and {string}")]
async fn the_answer_lists_a_match_between(world: &mut WebWorld, one: String, other: String) {
    match_between(world, &one, &other);
}

#[then(expr = "the match between {string} and {string} has the game of {string} beating {string}")]
async fn the_match_has_the_game(
    world: &mut WebWorld,
    one: String,
    other: String,
    winner: String,
    loser: String,
) {
    let games = match_between(world, &one, &other)
        .get("games")
        .and_then(Value::as_array)
        .expect("The match lists no games.");
    assert!(
        games.iter().any(|each| is_the_game(each, &winner, &loser)),
        "The match has no game of {winner} beating {loser}."
    );
}

#[then(expr = "the game of {string} beating {string} in the match says the winner scored {string}")]
async fn the_game_in_the_match_says_the_winner_scored(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    score: String,
) {
    assert_eq!(
        side_says(world, &winner, &loser, "winner", "score"),
        Some(&Value::String(score))
    );
}

// The players -----------------------------------------------------------------------------------

/// The player or bye the players read listed in the place `ordinal`, the first being "first".
fn player_listed<'a>(world: &'a WebWorld, ordinal: &str) -> &'a Value {
    let index = match ordinal {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        "fourth" => 3,
        "fifth" => 4,
        _ => unreachable!("the step's pattern allows no other"),
    };
    listed(world, "players")
        .get(index)
        .unwrap_or_else(|| panic!("The API listed no {ordinal} player."))
}

#[then(
    regex = r#"^the (first|second|third|fourth|fifth) player the API lists is (a bye|"[^"]*")$"#
)]
async fn the_player_the_api_lists_is(world: &mut WebWorld, ordinal: String, who: String) {
    let player = player_listed(world, &ordinal);
    if who == "a bye" {
        assert_eq!(player.get("bye"), Some(&Value::Bool(true)), "{player}");
    } else {
        let name = who.trim_matches('"').to_owned();
        assert_eq!(player.get("name"), Some(&Value::String(name)), "{player}");
    }
}

// A competition's players say their place as `place`, and a tournament's, listed in the
// tournament's order, as `position` (tournament.feature), the name that was settled for it first.
// A tournament's answer is told from a competition's by the competitions it lists.
#[then(expr = "the player {string} the API lists says the place {int}")]
async fn the_player_the_api_lists_says_the_place(world: &mut WebWorld, name: String, place: u64) {
    let field = if answered(world).field("competitions").is_some() {
        "position"
    } else {
        "place"
    };
    let player = listed(world, "players")
        .iter()
        .find(|player| player.get("name") == Some(&Value::String(name.clone())))
        .unwrap_or_else(|| panic!("The API listed no player {name}."));
    assert_eq!(player.get(field), Some(&json!(place)), "{player}");
}

// An order is a whole number, and it is what names a bye to the actions on its players.
#[then("the bye the API lists says its order")]
async fn the_bye_the_api_lists_says_its_order(world: &mut WebWorld) {
    let bye = listed(world, "players")
        .iter()
        .find(|player| player.get("bye") == Some(&Value::Bool(true)))
        .expect("The API listed no bye.");
    assert!(
        bye.get("order").is_some_and(Value::is_i64),
        "The bye says no order: {bye}"
    );
}
