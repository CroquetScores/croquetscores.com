//! The competitions, players and games a scenario says are already there, added by the site's own
//! control as the manager who made the tournament, and known by the names the scenario gave them.
//! What the site hands back is an id for each, which is all that is kept; the rest is what the
//! pages say. The TypeScript harness's was `specs/web/support/competitions.ts`.
use std::collections::HashMap;

use cucumber::given;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::control::{Method, a_second_after_setting_up, call};
use super::world::{MadeTeam, MadeTest, MadeTournament, WebWorld};

#[derive(Deserialize)]
struct Made {
    id: String,
}

/// What the site is told, and what it answers with the id of: the id where it made something,
/// and nothing where it only did what it was told.
///
/// # Panics
///
/// Where the site will not do it.
pub async fn made(what: &str, path: &str, body: Value) -> Option<String> {
    let answer = call(Method::Post, path, Some(body)).await;
    assert!(
        answer.status == 201 || answer.status == 200,
        "The site would not {what}: {} {}",
        answer.status,
        answer.body
    );
    (answer.status == 201).then(|| answer.json::<Made>().id)
}

// What was made, by the id the site gave it, which the TypeScript harness asserts is there by
// keeping it; a site that made nothing it can name is a failure here rather than a step later.
async fn made_id(what: &str, path: &str, body: Value) -> String {
    made(what, path, body)
        .await
        .unwrap_or_else(|| panic!("The site gave no id when told to {what}."))
}

/// The tournament the scenario made and called `name`.
///
/// # Panics
///
/// Where the scenario made none called that.
pub fn tournament_of<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

/// What `map` holds for `key`.
///
/// # Panics
///
/// Where it holds nothing, saying there is no `what`.
pub fn held(map: &HashMap<String, String>, key: &str, what: &str) -> String {
    map.get(key)
        .cloned()
        .unwrap_or_else(|| panic!("There is no {what}."))
}

/// A thing of a tournament is known by its name and the tournament's.
pub fn within(tournament: &str, name: &str) -> String {
    format!("{tournament}\u{0}{name}")
}

/// The id of the competition `competition` of `tournament`, a test among them.
///
/// # Panics
///
/// Where the scenario added none called that.
pub fn competition_id(world: &WebWorld, tournament: &str, competition: &str) -> String {
    if let Some(id) = world.competitions.get(&within(tournament, competition)) {
        return id.clone();
    }
    if let Some(test) = world.tests.get(&within(tournament, competition)) {
        return test.id.clone();
    }
    // Archiving gives a competition a number after its name, so that the name can be used again;
    // the one that was archived is the one it was called before.
    let unnumbered = regex::Regex::new(r" \(\d+\)$")
        .expect("the pattern")
        .replace(competition, "");
    if let Some(id) = world.competitions.get(&within(tournament, &unnumbered)) {
        return id.clone();
    }
    held(
        &world.competitions,
        &within(tournament, competition),
        &format!("competition called {competition} in {tournament}"),
    )
}

/// The id a game names `player` by: those entered in a block, and the team players of a test,
/// which has nobody entered.
///
/// # Panics
///
/// Where `player` is neither.
pub fn entered_id(world: &WebWorld, tournament: &str, competition: &str, player: &str) -> String {
    if world.tests.contains_key(&within(tournament, competition))
        && let Some(id) = world.team_players.get(&within(tournament, player))
    {
        return id.clone();
    }
    held(
        &world.entered,
        &within(&within(tournament, competition), player),
        &format!("{player} in {competition} of {tournament}"),
    )
}

/// `extra`'s fields after `body`'s, as a spread after them writes them.
fn spread(mut body: Map<String, Value>, extra: &Map<String, Value>) -> Value {
    for (name, value) in extra {
        body.insert(name.clone(), value.clone());
    }
    Value::Object(body)
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!("written as an object"),
    }
}

#[given(expr = "{string} has added the block {string} to {string}")]
async fn has_added_the_block_to(
    world: &mut WebWorld,
    manager: String,
    block: String,
    tournament: String,
) {
    let body = spread(
        object(json!({
            "manager": manager,
            "tournament": tournament_of(world, &tournament).id,
            "name": block,
        })),
        &world.of_the_next_block,
    );
    let id = made_id("add the block", "/tournaments/blocks", body).await;
    world.competitions.insert(within(&tournament, &block), id);
}

#[given(expr = "the block is to be the best of {int}")]
async fn the_block_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world
        .of_the_next_block
        .insert("bestOf".to_owned(), json!(best_of));
}

#[given(expr = "the block is to go by the tie break {string}")]
async fn the_block_is_to_go_by_the_tie_break(world: &mut WebWorld, tie_break: String) {
    world
        .of_the_next_block
        .insert("tieBreak".to_owned(), json!(tie_break));
}

#[given(expr = "{string} has added the player {string} to {string}")]
async fn has_added_the_player_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "player": spread(object(json!({ "name": player })), &world.of_the_next_player),
    });
    let id = made_id("add the player", "/tournaments/players", body).await;
    world.players.insert(within(&tournament, &player), id);
}

#[given(expr = "{string} has entered the player {string} in {string} of {string}")]
async fn has_entered_the_player_in_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": held(
            &world.players,
            &within(&tournament, &player),
            &format!("player called {player} in {tournament}"),
        ),
    });
    let id = made_id("enter the player", "/competitions/players", body).await;
    world
        .entered
        .insert(within(&within(&tournament, &competition), &player), id);
}

// A game played before the scenario's own steps, entered as the tournament's manager, who created
// it. An Advantage game, said as the hoops each side made "of" its target.
#[given(
    regex = r#"^"([^"]*)" has beaten "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) in "([^"]*)" of "([^"]*)"$"#
)]
#[expect(clippy::too_many_arguments, reason = "a step takes each thing it says")]
async fn has_beaten_of_to_of_in_of(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament);
    let body = json!({
        "manager": found.manager,
        "tournament": found.id,
        "competition": competition_id(world, &tournament, &competition),
        "winner": entered_id(world, &tournament, &competition, &winner),
        "winnerHoops": winner_hoops,
        "winnerTarget": winner_target,
        "loser": entered_id(world, &tournament, &competition, &loser),
        "loserHoops": loser_hoops,
        "loserTarget": loser_target,
    });
    let id = made_id("add the game", "/competitions/games", body).await;
    world.games.insert(
        within(
            &within(&tournament, &competition),
            &format!("{winner}>{loser}"),
        ),
        id,
    );
}

#[given(regex = r#"^"([^"]*)" has beaten "([^"]*)" (\S+) to (\S+) in "([^"]*)" of "([^"]*)"$"#)]
async fn has_beaten_to_in_of(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament);
    let body = json!({
        "manager": found.manager,
        "tournament": found.id,
        "competition": competition_id(world, &tournament, &competition),
        "winner": entered_id(world, &tournament, &competition, &winner),
        "winnerScore": winner_score,
        "loser": entered_id(world, &tournament, &competition, &loser),
        "loserScore": loser_score,
    });
    let id = made_id("add the game", "/competitions/games", body).await;
    world.games.insert(
        within(
            &within(&tournament, &competition),
            &format!("{winner}>{loser}"),
        ),
        id,
    );
}

#[given(expr = "{string} has withdrawn the player {string} from {string} of {string}")]
async fn has_withdrawn_the_player_from_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": entered_id(world, &tournament, &competition, &player),
    });
    made(
        "withdraw the player",
        "/competitions/players/withdraw",
        body,
    )
    .await;
}

fn game_of(
    world: &WebWorld,
    tournament: &str,
    competition: &str,
    winner: &str,
    loser: &str,
) -> String {
    held(
        &world.games,
        &within(
            &within(tournament, competition),
            &format!("{winner}>{loser}"),
        ),
        &format!("game of {winner} beating {loser}"),
    )
}

#[given(
    expr = "{string} has withdrawn the score of {string} beating {string} in {string} of {string}"
)]
async fn has_withdrawn_the_score_of_beating_in_of(
    world: &mut WebWorld,
    manager: String,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "game": game_of(world, &tournament, &competition, &winner, &loser),
    });
    made("withdraw the score", "/competitions/games/withdraw", body).await;
}

// What the scenario says of the next block's rules, said as the dialog says them.
fn rules_of(world: &mut WebWorld, said: &Map<String, Value>) {
    let mut rules = match world.of_the_next_block.get("rules") {
        Some(Value::Object(before)) => before.clone(),
        _ => Map::new(),
    };
    for (name, value) in said {
        rules.insert(name.clone(), value.clone());
    }
    world
        .of_the_next_block
        .insert("rules".to_owned(), Value::Object(rules));
}

#[given(expr = "the competition is said to have a maximum of {int} hoops")]
async fn the_competition_is_said_to_have_a_maximum_of_hoops(
    world: &mut WebWorld,
    maximum_hoops: i64,
) {
    rules_of(world, &object(json!({ "maximumHoops": maximum_hoops })));
}

#[given("the competition is said to have no maximum number of hoops")]
async fn the_competition_is_said_to_have_no_maximum_number_of_hoops(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "maximumHoops": null })));
}

#[given("the competition is to allow drawn results")]
async fn the_competition_is_to_allow_drawn_results(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "drawsAllowed": true })));
}

#[given("the competition is to be played as Advantage")]
async fn the_competition_is_to_be_played_as_advantage(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "advantage": true })));
}

#[given(
    regex = r#"^"([^"]*)" has moved the player "([^"]*)" in "([^"]*)" of "([^"]*)" (up|down)$"#
)]
async fn has_moved_the_player_in_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
    direction: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": entered_id(world, &tournament, &competition, &player),
        "direction": direction,
    });
    made("move the player", "/competitions/players/move", body).await;
}

#[given(
    expr = "{string} has archived the score of {string} beating {string} in {string} of {string}"
)]
async fn has_archived_the_score_of_beating_in_of(
    world: &mut WebWorld,
    manager: String,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "game": game_of(world, &tournament, &competition, &winner, &loser),
    });
    made("archive the score", "/competitions/games/archive", body).await;
}

#[given(expr = "{string} has archived the competition {string} in {string}")]
async fn has_archived_the_competition_in(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
    });
    made(
        "archive the competition",
        "/tournaments/competitions/archive",
        body,
    )
    .await;
}

// As many players as a scenario needs to fill a competition, when who they are is beside the
// point: each added to the tournament and entered, as its manager, called "Grid Player A", "Grid
// Player B" and so on.
#[given(expr = "{int} players have been entered in {string} of {string}")]
async fn players_have_been_entered_in_of(
    world: &mut WebWorld,
    count: u8,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament).clone();
    for at in 0..count {
        let name = format!("Grid Player {}", char::from(65 + at));
        let player = made_id(
            "add the player",
            "/tournaments/players",
            json!({
                "manager": found.manager,
                "tournament": found.id,
                "player": { "name": name },
            }),
        )
        .await;
        world
            .players
            .insert(within(&tournament, &name), player.clone());
        let entered = made_id(
            "enter the player",
            "/competitions/players",
            json!({
                "manager": found.manager,
                "tournament": found.id,
                "competition": competition_id(world, &tournament, &competition),
                "player": player,
            }),
        )
        .await;
        world
            .entered
            .insert(within(&within(&tournament, &competition), &name), entered);
    }
}

#[given(expr = "the player is to represent {string}")]
async fn the_player_is_to_represent(world: &mut WebWorld, representing: String) {
    world
        .of_the_next_player
        .insert("representing".to_owned(), json!(representing));
}

#[given(expr = "the player is to fly the flag {string}")]
async fn the_player_is_to_fly_the_flag(world: &mut WebWorld, flag: String) {
    world
        .of_the_next_player
        .insert("flag".to_owned(), json!(flag));
}

// The format the next tournament is played in, which is the standard one unless the scenario says
// otherwise.
#[given(expr = "the tournament is to be played in the format {string}")]
async fn the_tournament_is_to_be_played_in_the_format(world: &mut WebWorld, format: String) {
    world.of_the_next.insert("format".to_owned(), json!(format));
}

#[given(expr = "the team is to be known for short as {string}")]
async fn the_team_is_to_be_known_for_short_as(world: &mut WebWorld, short_name: String) {
    world
        .of_the_next_team
        .insert("shortName".to_owned(), json!(short_name));
}

#[given(expr = "the team is to fly the flag {string}")]
async fn the_team_is_to_fly_the_flag(world: &mut WebWorld, flag: String) {
    world
        .of_the_next_team
        .insert("flag".to_owned(), json!(flag));
}

// A team called for short by the first three letters of its name, until the scenario says
// otherwise.
#[given(expr = "{string} has added the team {string} to {string}")]
async fn has_added_the_team_to(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let short_name = world
        .of_the_next_team
        .get("shortName")
        .and_then(Value::as_str)
        .map_or_else(
            // The first three of its UTF-16 code units, as JavaScript's `slice` takes them.
            || {
                String::from_utf16_lossy(&team.encode_utf16().take(3).collect::<Vec<_>>())
                    .to_uppercase()
            },
            str::to_owned,
        );
    let mut details = world.of_the_next_team.clone();
    details.insert("name".to_owned(), json!(team));
    details.insert("shortName".to_owned(), json!(short_name));
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": details,
    });
    let id = made_id("add the team", "/tournaments/teams", body).await;
    world.of_the_next_team = Map::new();
    world
        .teams
        .insert(within(&tournament, &team), MadeTeam { id, short_name });
}

/// The team the scenario added to `tournament` and called `team`.
///
/// # Panics
///
/// Where it added none called that.
pub fn team_of(world: &WebWorld, tournament: &str, team: &str) -> MadeTeam {
    world
        .teams
        .get(&within(tournament, team))
        .cloned()
        .unwrap_or_else(|| panic!("There is no team called {team} in {tournament}."))
}

#[given(expr = "{string} has added the player {string} to the team {string} of {string}")]
async fn has_added_the_player_to_the_team_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    let mut details = object(json!({ "name": player }));
    if let Some(name) = world.of_the_next_player.get("worldRankingName") {
        details.insert("worldRankingName".to_owned(), name.clone());
    }
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": team_of(world, &tournament, &team).id,
        "player": details,
    });
    let id = made_id(
        "add the player to the team",
        "/tournaments/teams/players",
        body,
    )
    .await;
    world.team_players.insert(within(&tournament, &player), id);
}

#[given(expr = "{string} has archived the team {string} in {string}")]
async fn has_archived_the_team_in(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": team_of(world, &tournament, &team).id,
    });
    made("archive the team", "/tournaments/teams/archive", body).await;
}

#[given(expr = "the test is to be in the group {string}")]
async fn the_test_is_to_be_in_the_group(world: &mut WebWorld, group: String) {
    world
        .of_the_next_test
        .insert("group".to_owned(), json!(group));
}

/// What a value is as JavaScript's `String` writes it, where it is not already a string.
fn as_javascript_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".to_owned(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => other.to_string(),
    }
}

// A test between two teams, called by their short names, as "AUS v ENG": a match each, the best
// of 1, on the day the tournament starts.
#[given(expr = "{string} has added the test between {string} and {string} to {string}")]
async fn has_added_the_test_between_and_to(
    world: &mut WebWorld,
    manager: String,
    first: String,
    second: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament).clone();
    let day: String = as_javascript_string(found.request.get("starts"))
        .chars()
        .take(10)
        .collect();
    let one = team_of(world, &tournament, &first);
    let other = team_of(world, &tournament, &second);
    let mut request = object(json!({
        "firstTeam": one.id,
        "secondTeam": other.id,
        "starts": day,
        "finishes": day,
        "expectedMatches": 1,
        "bestOf": 1,
    }));
    for (name, value) in &world.of_the_next_test {
        request.insert(name.clone(), value.clone());
    }
    if let Some(rules) = world.of_the_next_block.get("rules") {
        request.insert("rules".to_owned(), rules.clone());
    }
    let body = json!({
        "manager": manager,
        "tournament": found.id,
        "test": request,
    });
    let id = made_id("add the test", "/tournaments/tests", body).await;
    world.tests.insert(
        within(
            &tournament,
            &format!("{} v {}", one.short_name, other.short_name),
        ),
        MadeTest { id, request },
    );
}

// The test changed by `change` to its request, told to the site, and kept as it now is.
async fn test_changed(
    world: &mut WebWorld,
    manager: &str,
    test: &str,
    tournament: &str,
    change: (&str, Value),
) {
    let found = world
        .tests
        .get(&within(tournament, test))
        .cloned()
        .unwrap_or_else(|| panic!("There is no test {test}."));
    let mut request = found.request.clone();
    request.insert(change.0.to_owned(), change.1);
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, tournament).id,
        "id": found.id,
        "test": request,
    });
    made("change the test", "/tournaments/tests/update", body).await;
    if let Some(kept) = world.tests.get_mut(&within(tournament, test)) {
        kept.request = request;
    }
}

#[given(expr = "{string} has given the test {string} of {string} {int} expected matches")]
async fn has_given_the_test_of_expected_matches(
    world: &mut WebWorld,
    manager: String,
    test: String,
    tournament: String,
    expected_matches: i64,
) {
    test_changed(
        world,
        &manager,
        &test,
        &tournament,
        ("expectedMatches", json!(expected_matches)),
    )
    .await;
}

#[given(expr = "the player is to have the handicap {string}")]
async fn the_player_is_to_have_the_handicap(world: &mut WebWorld, handicap: String) {
    world
        .of_the_next_player
        .insert("handicap".to_owned(), json!(handicap));
}

fn player_in(world: &WebWorld, tournament: &str, player: &str) -> String {
    held(
        &world.players,
        &within(tournament, player),
        &format!("player called {player} in {tournament}"),
    )
}

#[given(expr = "{string} has archived the player {string} in {string}")]
async fn has_archived_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "player": player_in(world, &tournament, &player),
    });
    made("archive the player", "/tournaments/players/archive", body).await;
}

// A knockout of a number of places, each round the best of 1 unless the scenario says otherwise,
// for four places where it says nothing.
const ROUNDS_AT: [&str; 4] = ["first", "second", "third", "fourth"];

// Said as JavaScript sets an array's member past its end: what lies between is left empty, which
// is written as null.
fn say_round(world: &mut WebWorld, which: &str, games: i64) {
    let mut said = match world.of_the_next_knockout.get("rounds") {
        Some(Value::Array(rounds)) => rounds.clone(),
        _ => Vec::new(),
    };
    let at = ROUNDS_AT
        .iter()
        .position(|each| *each == which)
        .unwrap_or_else(|| panic!("There is no {which} round."));
    if said.len() <= at {
        said.resize(at + 1, Value::Null);
    }
    said[at] = json!(games);
    world
        .of_the_next_knockout
        .insert("rounds".to_owned(), Value::Array(said));
}

#[given(expr = "the knockout is to have a draw of {int} places")]
async fn the_knockout_is_to_have_a_draw_of_places(world: &mut WebWorld, places: i64) {
    world
        .of_the_next_knockout
        .insert("places".to_owned(), json!(places));
}

#[given(
    regex = r"^(?:the knockout's|its) (first|second|third|fourth) round is to be the best of (\d+)$"
)]
async fn the_knockouts_round_is_to_be_the_best_of(world: &mut WebWorld, which: String, games: i64) {
    say_round(world, &which, games);
}

#[given(expr = "{string} has added the knockout {string} to {string}")]
async fn has_added_the_knockout_to(
    world: &mut WebWorld,
    manager: String,
    knockout: String,
    tournament: String,
) {
    let places = world
        .of_the_next_knockout
        .get("places")
        .and_then(Value::as_i64)
        .unwrap_or(4);
    let said = match world.of_the_next_knockout.get("rounds") {
        Some(Value::Array(rounds)) => rounds.clone(),
        _ => Vec::new(),
    };
    // As many rounds as halvings of the draw, as `Array.from` makes as many as the whole of its
    // logarithm.
    let count = u64::try_from(places)
        .ok()
        .filter(|places| *places > 0)
        .map_or(0, u64::ilog2);
    let rounds: Vec<Value> = (0..count as usize)
        .map(|at| match said.get(at) {
            Some(games) if !games.is_null() => games.clone(),
            _ => json!(1),
        })
        .collect();
    let mut body = object(json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "name": knockout,
        "places": places,
        "rounds": rounds,
    }));
    if let Some(rules) = world.of_the_next_block.get("rules") {
        body.insert("rules".to_owned(), rules.clone());
    }
    let id = made_id(
        "add the knockout",
        "/tournaments/knockouts",
        Value::Object(body),
    )
    .await;
    world.of_the_next_knockout = Map::new();
    world
        .competitions
        .insert(within(&tournament, &knockout), id);
}

/// The id every bye is known by, which is no player's.
pub const BYE: &str = "tournament-player/00000000-0000-0000-0000-000000000000";

#[given(expr = "{string} has entered a bye in {string} of {string}")]
async fn has_entered_a_bye_in_of(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": BYE,
    });
    made("enter the bye", "/competitions/players", body).await;
}

#[given(expr = "{string} has added the Swiss {string} to {string}")]
async fn has_added_the_swiss_to(
    world: &mut WebWorld,
    manager: String,
    swiss: String,
    tournament: String,
) {
    let mut body = object(json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "name": swiss,
    }));
    if let Some(rules) = world.of_the_next_block.get("rules") {
        body.insert("rules".to_owned(), rules.clone());
    }
    let id = made_id("add the Swiss", "/tournaments/swisses", Value::Object(body)).await;
    world.competitions.insert(within(&tournament, &swiss), id);
}

#[given(expr = "the tournament is to be for the sport {string}")]
async fn the_tournament_is_to_be_for_the_sport(world: &mut WebWorld, sport: String) {
    world.of_the_next.insert("sport".to_owned(), json!(sport));
}

#[given(expr = "{string} has given the team {string} of {string} the short name {string}")]
async fn has_given_the_team_of_the_short_name(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
    short_name: String,
) {
    let found = team_of(world, &tournament, &team);
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "team": found.id,
        "details": { "name": team, "shortName": short_name },
    });
    made("change the team", "/tournaments/teams/update", body).await;
    if let Some(kept) = world.teams.get_mut(&within(&tournament, &team)) {
        kept.short_name = short_name;
    }
}

#[given(expr = "{string} has given the test {string} of {string} matches each the best of {int}")]
async fn has_given_the_test_of_matches_each_the_best_of(
    world: &mut WebWorld,
    manager: String,
    test: String,
    tournament: String,
    best_of: i64,
) {
    test_changed(
        world,
        &manager,
        &test,
        &tournament,
        ("bestOf", json!(best_of)),
    )
    .await;
}

async fn world_ranking_name_changed(
    world: &WebWorld,
    manager: &str,
    player: &str,
    tournament: &str,
    name: &str,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, tournament).id,
        "player": player_in(world, tournament, player),
        "name": name,
    });
    made(
        "change the name",
        "/tournaments/players/world-ranking-name",
        body,
    )
    .await;
}

#[given(
    expr = "{string} has changed the world ranking name of the player {string} in {string} to {string}"
)]
async fn has_changed_the_world_ranking_name_of_the_player_in_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    name: String,
) {
    world_ranking_name_changed(world, &manager, &player, &tournament, &name).await;
}

// What the next manager note says, until the scenario says something else.
#[given(expr = "the manager note is to say {string}")]
async fn the_manager_note_is_to_say(world: &mut WebWorld, description: String) {
    world.note_says = description;
}

#[given(expr = "{string} has added the manager note {string} to {string}")]
async fn has_added_the_manager_note_to(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "title": title,
        "description": world.note_says,
    });
    let id = made_id("add the note", "/tournaments/notes", body).await;
    world.notes.insert(within(&tournament, &title), id);
}

fn note_in(world: &WebWorld, tournament: &str, title: &str) -> String {
    held(
        &world.notes,
        &within(tournament, title),
        &format!("note called {title} in {tournament}"),
    )
}

#[given(expr = "{string} has edited the manager note {string} of {string} to {string}")]
async fn has_edited_the_manager_note_of_to(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
    to: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "note": note_in(world, &tournament, &title),
        "title": to,
        "description": world.note_says,
    });
    made("edit the note", "/tournaments/notes/edit", body).await;
    let note = note_in(world, &tournament, &title);
    world.notes.insert(within(&tournament, &to), note);
}

#[given(expr = "{string} has deleted the manager note {string} of {string}")]
async fn has_deleted_the_manager_note_of(
    world: &mut WebWorld,
    manager: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "note": note_in(world, &tournament, &title),
    });
    made("delete the note", "/tournaments/notes/delete", body).await;
}

// The commentaries and comments a scenario says are there, known by their titles and their
// words.
#[given(expr = "{string} has started the commentary {string} on {string}")]
async fn has_started_the_commentary_on(
    world: &mut WebWorld,
    account: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "title": title,
    });
    let id = made_id("start the commentary", "/tournaments/commentaries", body).await;
    world.commentaries.insert(within(&tournament, &title), id);
}

fn commentary_in(world: &WebWorld, tournament: &str, title: &str) -> String {
    held(
        &world.commentaries,
        &within(tournament, title),
        &format!("commentary called {title} in {tournament}"),
    )
}

// A scenario cannot write a line break inside a step's quotes, so it writes "\\n", which is sent
// as the line break it stands for.
fn lines(text: &str) -> String {
    text.replace("\\n", "\n")
}

#[given(expr = "{string} has added the comment {string} to {string} of {string}")]
async fn has_added_the_comment_to_of(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "text": lines(&text),
    });
    let id = made_id("add the comment", "/commentaries/comments", body).await;
    world
        .comments
        .insert(within(&within(&tournament, &title), &text), id);
}

fn comment_in(world: &WebWorld, tournament: &str, title: &str, text: &str) -> String {
    held(
        &world.comments,
        &within(&within(tournament, title), text),
        &format!("comment {text} in {title} of {tournament}"),
    )
}

#[given(expr = "{string} has edited the comment {string} in {string} of {string} to {string}")]
async fn has_edited_the_comment_in_of_to(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
    to: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "comment": comment_in(world, &tournament, &title, &text),
        "text": lines(&to),
        "at": a_second_after_setting_up(),
    });
    made("edit the comment", "/commentaries/comments/edit", body).await;
    let comment = comment_in(world, &tournament, &title, &text);
    world
        .comments
        .insert(within(&within(&tournament, &title), &to), comment);
}

#[given(expr = "{string} has deleted the comment {string} in {string} of {string}")]
async fn has_deleted_the_comment_in_of(
    world: &mut WebWorld,
    account: String,
    text: String,
    title: String,
    tournament: String,
) {
    let body = json!({
        "manager": account,
        "tournament": tournament_of(world, &tournament).id,
        "commentary": commentary_in(world, &tournament, &title),
        "comment": comment_in(world, &tournament, &title, &text),
    });
    made("delete the comment", "/commentaries/comments/delete", body).await;
}

#[given(expr = "{string} has restored the competition {string} in {string}")]
async fn has_restored_the_competition_in(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
    });
    made(
        "restore the competition",
        "/tournaments/competitions/restore",
        body,
    )
    .await;
}

#[given(regex = r#"^(\d+) players are called "([^"]*)" followed by a number in "([^"]*)"$"#)]
async fn players_are_called_followed_by_a_number_in(
    world: &mut WebWorld,
    count: usize,
    name: String,
    of: String,
) {
    let found = tournament_of(world, &of).clone();
    for number in 1..=count {
        let called = format!("{name} {number}");
        let id = made_id(
            "add the player",
            "/tournaments/players",
            json!({
                "manager": "organiser@example.com",
                "tournament": found.id,
                "player": { "name": called },
            }),
        )
        .await;
        world.players.insert(within(&of, &called), id);
    }
}

#[given("nothing is said of how the competition is played and counted")]
async fn nothing_is_said_of_how_the_competition_is_played_and_counted(world: &mut WebWorld) {
    world.of_the_next_block.remove("rules");
}

#[given("the competition is to be played under handicap")]
async fn the_competition_is_to_be_played_under_handicap(world: &mut WebWorld) {
    rules_of(world, &object(json!({ "handicap": true })));
}

#[given(expr = "{string} has changed the world ranking name of {string} in {string} to {string}")]
async fn has_changed_the_world_ranking_name_of_in_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    name: String,
) {
    world_ranking_name_changed(world, &manager, &player, &tournament, &name).await;
}

#[given(expr = "the block is to be played in {int} rounds")]
async fn the_block_is_to_be_played_in_rounds(world: &mut WebWorld, rounds: i64) {
    world
        .of_the_next_block
        .insert("rounds".to_owned(), json!(rounds));
}

#[given(regex = r"^the competition is said (not )?to count towards the world rankings$")]
async fn the_competition_is_said_to_count_towards_the_world_rankings(
    world: &mut WebWorld,
    not: String,
) {
    rules_of(world, &object(json!({ "worldRankings": not.is_empty() })));
}

#[given(expr = "the test is to start on {string}")]
async fn the_test_is_to_start_on(world: &mut WebWorld, starts: String) {
    world
        .of_the_next_test
        .insert("starts".to_owned(), json!(starts));
}

#[given(expr = "the test is to finish on {string}")]
async fn the_test_is_to_finish_on(world: &mut WebWorld, finishes: String) {
    world
        .of_the_next_test
        .insert("finishes".to_owned(), json!(finishes));
}

#[given(expr = "the test is to be expected to have {int} matches")]
async fn the_test_is_to_be_expected_to_have_matches(world: &mut WebWorld, expected_matches: i64) {
    world
        .of_the_next_test
        .insert("expectedMatches".to_owned(), json!(expected_matches));
}

#[given(expr = "each match of the test is to be the best of {int}")]
async fn each_match_of_the_test_is_to_be_the_best_of(world: &mut WebWorld, best_of: i64) {
    world
        .of_the_next_test
        .insert("bestOf".to_owned(), json!(best_of));
}
