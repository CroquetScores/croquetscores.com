//! The steps of the features in `cli/export_tournaments/` that check what a file says of the teams
//! and the tests between them.

use super::competitions::{between, last_game, placed, said_of_side};
use super::export;
use super::file::said_of;
use crate::accounts::Accounts;
use cucumber::then;

/// The team the file last read calls `name`, where it names one.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the teams; and where the
/// teams are not a list.
fn team_found(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "teams")
        .as_array()
        .expect("The teams are not a list.")
        .iter()
        .find(|team| team["name"] == name)
        .cloned()
}

/// The team the file last read calls `name`.
///
/// # Panics
///
/// As `team_found` does, where no file has been read or its teams are not a list; and where the
/// file does not name the team.
fn team_said(world: &Accounts, name: &str) -> serde_json::Value {
    team_found(world, name).unwrap_or_else(|| panic!("The file does not name the team {name}."))
}

/// The player of the team `team` the file calls `name`, where it names one.
///
/// # Panics
///
/// As `team_said` does, where the file last read does not name the team; and where the team's
/// players are not a list.
fn team_player_found(world: &Accounts, team: &str, name: &str) -> Option<serde_json::Value> {
    team_said(world, team)["players"]
        .as_array()
        .expect("The team's players are not a list.")
        .iter()
        .find(|player| player["name"] == name)
        .cloned()
}

/// The player of the team `team` the file last read calls `name`.
///
/// # Panics
///
/// As `team_player_found` does, where the file last read does not name the team; and where it does
/// not name the player of the team.
fn team_player_said(world: &Accounts, team: &str, name: &str) -> serde_json::Value {
    team_player_found(world, team, name)
        .unwrap_or_else(|| panic!("The file does not name {name} of the team {team}."))
}

/// What the tournament keeps the player of the team `team` called `name` by.
///
/// # Panics
///
/// Where nothing keeps tournaments; where no tournament has a team called `team`; and where the
/// team has no player called `name`.
async fn team_player_kept(world: &Accounts, team: &str, name: &str) -> String {
    let kept = world
        .team_called(team)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {team}."));
    kept.players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The team {team} has no player called {name}."))
        .id()
        .to_string()
}

/// The test that `place` says, as "first", of the file last read.
///
/// # Panics
///
/// Where the export was not stood up behind the world or no file has been read; and, as `placed`
/// does, where the file has no list of tests or no test in that place.
fn test_said(world: &Accounts, place: &str) -> serde_json::Value {
    let read = export(world).read.clone().expect("No file has been read.");
    placed(&read, "tests", place)
}

/// The match that `place` says of the first test of the file last read.
///
/// # Panics
///
/// As `test_said` and `placed` do: where no file has been read, or it has no first test or no match
/// of it in that place.
fn match_of_test(world: &Accounts, place: &str) -> serde_json::Value {
    placed(&test_said(world, "first"), "matches", place)
}

/// The first game of the first match of the first test of the file last read.
///
/// # Panics
///
/// As `match_of_test` and `placed` do: where no file has been read, or it has no first test, or its
/// first match has no first game.
fn first_game_of_test(world: &Accounts) -> serde_json::Value {
    placed(&match_of_test(world, "first"), "games", "first")
}

/// Checks the file last read names the team `name`.
///
/// # Panics
///
/// As `team_said` does: where no folder for the export was made, no file has been read, it says
/// nothing of the teams or they are not a list, or it does not name the team.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the team {string}")]
fn names_the_team(world: &mut Accounts, name: String) {
    team_said(world, &name);
}

/// Checks the file last read does not name the team `name`.
///
/// # Panics
///
/// Where it does; or, as `team_found` does, where no folder for the export was made, no file has
/// been read, or it says nothing of the teams or they are not a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the team {string}")]
fn does_not_name_the_team(world: &mut Accounts, name: String) {
    assert_eq!(team_found(world, &name), None);
}

/// Checks the file last read says the team `name` is known for short as `short`.
///
/// # Panics
///
/// Where it says otherwise; or, as `team_said` does, where no folder for the export was made, no
/// file has been read, it says nothing of the teams or they are not a list, or it does not name the
/// team.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} is known for short as {string}")]
fn team_known_for_short(world: &mut Accounts, name: String, short: String) {
    assert_eq!(team_said(world, &name)["shortName"], short);
}

/// Checks the file last read names the player `name` of the team `team`.
///
/// # Panics
///
/// As `team_player_said` does: where no folder for the export was made, no file has been read, it
/// does not name the team, the team's players are not a list, or it does not name the player of the
/// team.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} has the player {string}")]
fn team_has_the_player(world: &mut Accounts, team: String, name: String) {
    team_player_said(world, &team, &name);
}

/// Checks the file last read does not name the player `name` of the team `team`.
///
/// # Panics
///
/// Where it does; or, as `team_player_found` does, where no folder for the export was made, no file
/// has been read, it does not name the team, or the team's players are not a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the team {string} does not have the player {string}")]
fn team_does_not_have_the_player(world: &mut Accounts, team: String, name: String) {
    assert_eq!(team_player_found(world, &team, &name), None);
}

/// Checks the file last read says the world rankings know the player `name` of the team `team` as
/// `known_as`.
///
/// # Panics
///
/// Where it says otherwise; or, as `team_player_said` does, where no folder for the export was
/// made, no file has been read, or it does not name the team or the player of it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file says the world rankings know {string} of the team {string} as {string}")]
fn team_player_known_as(world: &mut Accounts, name: String, team: String, known_as: String) {
    assert_eq!(
        team_player_said(world, &team, &name)["worldRankingName"],
        known_as
    );
}

/// Checks the file last read names no player outside a team.
///
/// # Panics
///
/// Where it names some; or where no folder for the export was made, no file has been read.
#[then(expr = "the file does not name a player outside a team")]
fn no_player_outside_a_team(world: &mut Accounts) {
    let read = export(world).read.as_ref().expect("No file has been read.");
    assert_eq!(read.get("players"), None);
}

/// Checks the file last read says the id of the player `name` of the team `team` is the one the
/// tournament keeps them by.
///
/// # Panics
///
/// Where it says another; as `team_player_kept` does, where nothing keeps tournaments, no
/// tournament has a team called `team`, or the team has no player called `name`; or, as
/// `team_player_said` does, where no folder for the export was made, no file has been read, or it
/// does not name the team or the player of it.
#[then(
    expr = "the file says the id of the player {string} of the team {string} is the one the tournament keeps them by"
)]
async fn says_the_team_players_id(world: &mut Accounts, name: String, team: String) {
    let kept = team_player_kept(world, &team, &name).await;
    assert_eq!(team_player_said(world, &team, &name)["playerId"], kept);
}

/// Checks the `place` test of the file last read is between the teams `first` and `second`, in that
/// order.
///
/// # Panics
///
/// Where it is between others; or, as `test_said` does, where no folder for the export was made, no
/// file has been read, `place` is not a place a scenario says, or the file has no list of tests or
/// no test in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is between {string} and {string}")]
fn test_is_between(world: &mut Accounts, place: String, first: String, second: String) {
    assert_eq!(
        test_said(world, &place)["teams"],
        serde_json::json!([first, second])
    );
}

/// Checks the first team of the first test of the file last read is `name`.
///
/// # Panics
///
/// Where it is another; or, as `test_said` does, where no folder for the export was made, no file
/// has been read, the file has no list of tests or no test in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first team of the first test is {string}")]
fn first_team_of_the_test(world: &mut Accounts, name: String) {
    assert_eq!(test_said(world, "first")["teams"][0], name);
}

/// Checks the first test of the file last read says each match is the best of `best_of` games.
///
/// # Panics
///
/// Where it says otherwise; or, as `test_said` does, where no folder for the export was made, no
/// file has been read, the file has no list of tests or no test in that place.
#[then(expr = "the first test says each match is the best of {int}")]
fn test_is_the_best_of(world: &mut Accounts, best_of: u32) {
    assert_eq!(test_said(world, "first")["bestOf"], best_of);
}

/// Checks the `place` match of the first test of the file last read is between `first` and
/// `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_of_test` does, where no folder for the export was
/// made, no file has been read, `place` is not a place a scenario says, or the file has no first
/// test or the test no match in that place; or where the match has no list of players, as `between`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of the first test is between {string} and {string}")]
fn match_of_test_is_between(world: &mut Accounts, place: String, first: String, second: String) {
    assert_eq!(between(&match_of_test(world, &place)), [first, second]);
}

/// Checks the first match of the first test of the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `match_of_test` does, where no folder
/// for the export was made, no file has been read, or the file has no first test or the test no
/// first match.
#[then(expr = "the first match of the first test has {int} game(s)")]
fn match_of_test_has_games(world: &mut Accounts, count: usize) {
    let games = match_of_test(world, "first")["games"].clone();
    assert_eq!(games.as_array().expect("its games").len(), count);
}

/// Checks the player `name` scored `score` in the first game of the first match of the first test,
/// as the file last read says.
///
/// # Panics
///
/// Where it says another score; or, as `first_game_of_test` does, where no folder for the export
/// was made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game; or where `name` did not play in the game, as `said_of_side` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "in the first game of the first match of the first test {string} scored {int}")]
fn scored_in_test(world: &mut Accounts, name: String, score: u32) {
    let game = first_game_of_test(world);
    assert_eq!(said_of_side(&game, &name, "score"), score.to_string());
}

/// Checks the file last read says the id of the first test is the one the tournament keeps the
/// competition `name` by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says; or, as `test_said` does, where no folder for the export was
/// made, no file has been read, the file has no list of tests or no test in that place.
#[then(expr = "the file says the id of the first test is the one the tournament keeps {string} by")]
async fn says_the_tests_id(world: &mut Accounts, name: String) {
    let kept = world.competition_called(&name).await;
    assert_eq!(
        test_said(world, "first")["competitionId"],
        kept.reference.id().to_string()
    );
}

/// Checks the first game of the first match of the first test of the file last read gives the
/// player `name` of the team `team` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; as `team_player_kept` does, where nothing keeps tournaments, no
/// tournament has a team called `team`, or the team has no player called `name`; or, as
/// `first_game_of_test` does, where no folder for the export was made, no file has been read, or
/// the file has no first test, the test no first match, or the match no first game, or `name` did
/// not play in the game, as `said_of_side` says.
#[then(
    expr = "in the first game of the first match of the first test the id of {string} of the team {string} is the one the tournament keeps them by"
)]
async fn test_game_says_the_players_id(world: &mut Accounts, name: String, team: String) {
    let kept = team_player_kept(world, &team, &name).await;
    let game = first_game_of_test(world);
    assert_eq!(said_of_side(&game, &name, "playerId"), kept);
}

/// Checks the first game of the first match of the first test of the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `first_game_of_test` does, where no folder for the export was
/// made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game, or the game has no list of players, as `between` says.
#[then(
    expr = "the first game of the first match of the first test is between {string} and {string}"
)]
fn test_game_is_between(world: &mut Accounts, first: String, second: String) {
    assert_eq!(between(&first_game_of_test(world)), [first, second]);
}

/// Checks the first game of the first match of the first test of the file last read has the id the
/// competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as
/// `first_game_of_test` does, where no folder for the export was made, no file has been read, or
/// the file has no first test, the test no first match, or the match no first game.
#[then(
    expr = "the first game of the first match of the first test has the id the competition keeps its last game by"
)]
fn test_game_has_the_id(world: &mut Accounts) {
    assert_eq!(first_game_of_test(world)["gameId"], last_game(world));
}

/// Checks the first game of the first match of the first test of the file last read is not
/// withdrawn.
///
/// # Panics
///
/// Where it is, or does not say; or, as `first_game_of_test` does, where no folder for the export
/// was made, no file has been read, or the file has no first test, the test no first match, or the
/// match no first game.
#[then(expr = "the first game of the first match of the first test is not withdrawn")]
fn test_game_not_withdrawn(world: &mut Accounts) {
    assert_eq!(first_game_of_test(world)["withdrawn"], false);
}

/// Checks the `place` test of the file last read is in the group `group`.
///
/// # Panics
///
/// Where it is in another, or in none; or, as `test_said` does, where no folder for the export was
/// made, no file has been read, `place` is not a place a scenario says, or the file has no list of
/// tests or no test in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is in the group {string}")]
fn test_in_the_group(world: &mut Accounts, place: String, group: String) {
    assert_eq!(test_said(world, &place)["group"], group);
}

/// Checks the `place` test of the file last read is in no group.
///
/// # Panics
///
/// Where it is in one; or, as `test_said` does, where no folder for the export was made, no file
/// has been read, `place` is not a place a scenario says, or the file has no list of tests or no
/// test in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} test is in no group")]
fn test_in_no_group(world: &mut Accounts, place: String) {
    assert!(test_said(world, &place)["group"].is_null());
}

/// Checks the file last read has `count` tests.
///
/// # Panics
///
/// Where it has another number; or, as `said_of` does, where no folder for the export was made, no
/// file has been read, or it says nothing of the tests; or where the tests are not a list.
#[then(expr = "the file has {int} tests")]
fn has_tests(world: &mut Accounts, count: usize) {
    let tests = said_of(world, "tests");
    assert_eq!(
        tests.as_array().expect("The tests are not a list.").len(),
        count
    );
}

/// Not in any of the words the summary of the teams says it in, wherever in the file.
///
/// # Panics
///
/// Where the file says one of them; or where no folder for the export was made, no file has been
/// read.
#[then(expr = "the file does not say how the teams stand")]
fn does_not_say_how_the_teams_stand(world: &mut Accounts) {
    let read = export(world).read.as_ref().expect("No file has been read.");
    let text = read.to_string();
    for word in ["standing", "ranked", "testsWon", "matchesWon"] {
        assert!(!text.contains(word), "The file says {word}.");
    }
}

/// Checks the file read says no flag. Looked for under every key of the file, as a flag could be
/// said of a team, of a team's player or of a player in a game.
///
/// # Panics
///
/// Where it says one under any key, where no folder for the export was made, or where no file has
/// been read.
#[then(expr = "the file says no flag")]
fn says_no_flag(world: &mut Accounts) {
    fn has_flag(said: &serde_json::Value) -> bool {
        match said {
            serde_json::Value::Object(keys) => keys
                .iter()
                .any(|(key, value)| key == "flag" || has_flag(value)),
            serde_json::Value::Array(items) => items.iter().any(has_flag),
            _ => false,
        }
    }
    let read = export(world).read.as_ref().expect("No file has been read.");
    assert!(!has_flag(read), "The file says a flag: {read}");
}
