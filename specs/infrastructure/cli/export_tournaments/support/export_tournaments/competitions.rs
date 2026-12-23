//! The steps of the features in `cli/export_tournaments/` that check what a file says of what was
//! played: the competitions, their games and their matches.

use crate::adding_competitions;

use super::file::said_of;
use crate::accounts::Accounts;
use cucumber::then;

/// The competition the file last read calls `name`, where it names one.
///
/// # Panics
///
/// As `said_of` does, where no file has been read or it says nothing of the competitions; and where
/// the competitions are not a list.
fn competition_found(world: &Accounts, name: &str) -> Option<serde_json::Value> {
    said_of(world, "competitions")
        .as_array()
        .expect("The competitions are not a list.")
        .iter()
        .find(|competition| competition["name"] == name)
        .cloned()
}

/// The competition the file last read calls `name`.
///
/// # Panics
///
/// As `competition_found` does, where no file has been read or its competitions are not a list; and
/// where the file does not name the competition.
fn competition_said(world: &Accounts, name: &str) -> serde_json::Value {
    competition_found(world, name)
        .unwrap_or_else(|| panic!("The file does not name the competition {name}."))
}

/// Checks the file last read does not name the competition `name`.
///
/// # Panics
///
/// Where it does; or, as `competition_found` does, where no folder for the export was made, no file
/// has been read, or it says nothing of the competitions or they are not a list.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file does not name the competition {string}")]
fn does_not_name_the_competition(world: &mut Accounts, name: String) {
    assert_eq!(competition_found(world, &name), None);
}

/// The one of `things` under `of` that `place` says, as "first".
///
/// # Panics
///
/// Where `thing` has no list under `of`; where `place` is not a place a scenario says, as
/// `adding_competitions::round_index` says; and where the list has nothing in that place.
pub(super) fn placed(thing: &serde_json::Value, of: &str, place: &str) -> serde_json::Value {
    let things = thing[of]
        .as_array()
        .unwrap_or_else(|| panic!("There is no list of {of}: {thing}"));
    things
        .get(adding_competitions::round_index(place))
        .cloned()
        .unwrap_or_else(|| panic!("There is no {place} of {of}: {thing}"))
}

/// The game of the competition the file last read calls `competition` that `place` says, as
/// "first".
///
/// # Panics
///
/// As `competition_said` and `placed` do: where the file last read does not name the competition,
/// or has no game in that place.
fn game_said(world: &Accounts, place: &str, competition: &str) -> serde_json::Value {
    placed(&competition_said(world, competition), "games", place)
}

/// The match of the competition the file last read calls `competition` that `place` says, as
/// "first".
///
/// # Panics
///
/// As `competition_said` and `placed` do: where the file last read does not name the competition,
/// or has no match in that place.
fn match_said(world: &Accounts, place: &str, competition: &str) -> serde_json::Value {
    placed(&competition_said(world, competition), "matches", place)
}

/// The names of the two a game or a match is between, in the order it has them.
///
/// # Panics
///
/// Where `thing` has no list of players.
pub(super) fn between(thing: &serde_json::Value) -> Vec<serde_json::Value> {
    let players = thing["players"].as_array().expect("its players");
    players.iter().map(|each| each["name"].clone()).collect()
}

/// What `game` says under `of` of the player it calls `name`.
///
/// # Panics
///
/// Where `game` has no list of players, or `name` did not play in it.
pub(super) fn said_of_side(game: &serde_json::Value, name: &str, of: &str) -> serde_json::Value {
    let players = game["players"].as_array().expect("its players");
    let player = players
        .iter()
        .find(|each| each["name"] == name)
        .unwrap_or_else(|| panic!("{name} did not play: {game}"));
    player[of].clone()
}

/// The id of the game the scenario played last.
///
/// # Panics
///
/// Where the scenario has no game.
pub(super) fn last_game(world: &Accounts) -> String {
    let game = world.tournaments.last_game.as_ref();
    game.expect("The scenario has no game.").to_string()
}

/// Checks the file last read names the competition `name`.
///
/// # Panics
///
/// As `competition_said` does: where no folder for the export was made, no file has been read, its
/// competitions are not a list, or it does not name the competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the file names the competition {string}")]
fn names_the_competition(world: &mut Accounts, name: String) {
    competition_said(world, &name);
}

/// Checks the file last read says the id of the competition `name` is the one the tournament keeps
/// it by.
///
/// # Panics
///
/// Where it says another; where the tournament looked at has no competition called `name`, as
/// `Accounts::competition_called` says; or, as `competition_said` does, where no folder for the
/// export was made, no file has been read, or it does not name the competition.
#[then(
    expr = "the file says the id of the competition {string} is the one the tournament keeps it by"
)]
async fn says_the_competitions_id(world: &mut Accounts, name: String) {
    let kept = world.competition_called(&name).await;
    assert_eq!(
        competition_said(world, &name)["competitionId"],
        kept.reference.id().to_string()
    );
}

/// Checks the file last read gives the competitions `first` and `second` ids of their own.
///
/// # Panics
///
/// Where they are the same; or, as `competition_said` does, where no folder for the export was
/// made, no file has been read, or it does not name either competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the ids of the competitions {string} and {string} differ")]
fn competition_ids_differ(world: &mut Accounts, first: String, second: String) {
    assert_ne!(
        competition_said(world, &first)["competitionId"],
        competition_said(world, &second)["competitionId"]
    );
}

/// Checks the file last read says the competition `name` is of the kind `kind`.
///
/// # Panics
///
/// Where it says another; or, as `competition_said` does, where no folder for the export was made,
/// no file has been read, or it does not name the competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the file says "([^"]*)" is a (block|knockout|Swiss)$"#)]
fn says_the_kind(world: &mut Accounts, name: String, kind: String) {
    assert_eq!(competition_said(world, &name)["kind"], kind.to_lowercase());
}

/// Checks the `place` game of the competition `competition` in the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `game_said` does, where no folder for the export was made, no
/// file has been read, it does not name the competition, or the competition has no game in that
/// place, `place` is not a place a scenario says, or the game has no list of players, as `between`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of {string} is between {string} and {string}")]
fn game_is_between(
    world: &mut Accounts,
    place: String,
    competition: String,
    first: String,
    second: String,
) {
    assert_eq!(
        between(&game_said(world, &place, &competition)),
        [first, second]
    );
}

/// Checks the first game of the competition `competition` in the file last read has the id the
/// competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as `game_said`
/// does, where no folder for the export was made, no file has been read, it does not name the
/// competition, or the competition has no game in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game of {string} has the id the competition keeps its last game by")]
fn game_has_the_id(world: &mut Accounts, competition: String) {
    assert_eq!(
        game_said(world, "first", &competition)["gameId"],
        last_game(world)
    );
}

/// Checks the first and second games of the competition `competition` in the file last read have
/// ids of their own.
///
/// # Panics
///
/// Where they are the same; or, as `game_said` does, where no folder for the export was made, no
/// file has been read, it does not name the competition, or the competition has no game in that
/// place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the ids of the first and second games of {string} differ")]
fn game_ids_differ(world: &mut Accounts, competition: String) {
    assert_ne!(
        game_said(world, "first", &competition)["gameId"],
        game_said(world, "second", &competition)["gameId"]
    );
}

/// Checks the first game of the competition `competition` in the file last read gives the player
/// `name` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `game_said` does, where no folder for the
/// export was made, no file has been read, it does not name the competition, or the competition has
/// no game in that place, or `name` did not play in the game, as `said_of_side` says.
#[then(
    expr = "in the first game of {string} the id of {string} is the one the tournament keeps them by"
)]
async fn game_says_the_players_id(world: &mut Accounts, competition: String, name: String) {
    let kept = world.tournament_player_called(&name).await;
    let game = game_said(world, "first", &competition);
    assert_eq!(said_of_side(&game, &name, "playerId"), kept.to_string());
}

/// Checks the player `name` scored `score` in the first game of the competition `competition`, as
/// the file last read says.
///
/// # Panics
///
/// Where it says another score; or, as `game_said` does, where no folder for the export was made,
/// no file has been read, it does not name the competition, or the competition has no game in that
/// place, or `name` did not play in the game, as `said_of_side` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "in the first game of {string} {string} scored {int}")]
fn game_says_the_score(world: &mut Accounts, competition: String, name: String, score: u32) {
    let game = game_said(world, "first", &competition);
    assert_eq!(said_of_side(&game, &name, "score"), score.to_string());
}

/// Checks the first game of the competition `competition` in the file last read is, or is not,
/// withdrawn or drawn, as the step says.
///
/// # Panics
///
/// Where it is otherwise; or, as `game_said` does, where no folder for the export was made, no file
/// has been read, it does not name the competition, or the competition has no game in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the first game of "([^"]*)" is (not )?(withdrawn|drawn)$"#)]
fn game_is(world: &mut Accounts, competition: String, not: String, which: String) {
    assert_eq!(
        game_said(world, "first", &competition)[which.as_str()],
        not.is_empty()
    );
}

/// Checks the competition `competition` in the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `competition_said` does, where no
/// folder for the export was made, no file has been read, or it does not name the competition.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "{string} has {int} game")]
fn has_games(world: &mut Accounts, competition: String, count: usize) {
    let said = competition_said(world, &competition);
    assert_eq!(said["games"].as_array().expect("its games").len(), count);
}

/// Checks the `place` match of the competition `competition` in the file last read is between
/// `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_said` does, where no folder for the export was made,
/// no file has been read, or it does not name the competition, `place` is not a place a scenario
/// says, or the competition has no match in that place; or where the match has no list of players,
/// as `between` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of {string} is between {string} and {string}")]
fn match_is_between(
    world: &mut Accounts,
    place: String,
    competition: String,
    first: String,
    second: String,
) {
    assert_eq!(
        between(&match_said(world, &place, &competition)),
        [first, second]
    );
}

/// Checks the second game of the first match of the competition `competition` in the file last read
/// is between `first` and `second`, in that order.
///
/// # Panics
///
/// Where it is between others; or, as `match_said` and `placed` do, where no folder for the export
/// was made, no file has been read, or it does not name the competition, the competition has no
/// first match, or the match no second game; or where the game has no list of players, as `between`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second game of the first match of {string} is between {string} and {string}")]
fn game_of_match_is_between(
    world: &mut Accounts,
    competition: String,
    first: String,
    second: String,
) {
    let game = placed(&match_said(world, "first", &competition), "games", "second");
    assert_eq!(between(&game), [first, second]);
}

/// Checks the first game of the first match of the competition `competition` in the file last read
/// has the id the competition keeps its last game by.
///
/// # Panics
///
/// Where it has another; where the scenario has no game, as `last_game` says; or, as `match_said`
/// and `placed` do, where no folder for the export was made, no file has been read, or it does not
/// name the competition, the competition has no first match, or the match no first game.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first game of the first match of {string} has the id the competition keeps its last game by"
)]
fn game_of_match_has_the_id(world: &mut Accounts, competition: String) {
    let game = placed(&match_said(world, "first", &competition), "games", "first");
    assert_eq!(game["gameId"], last_game(world));
}

/// Checks the first game of the first match of the competition `competition` in the file last read
/// gives the player `name` the id the tournament keeps them by.
///
/// # Panics
///
/// Where it gives another; where the tournament looked at has no player called `name`, as
/// `Accounts::tournament_player_called` says; or, as `match_said`, `placed` and `said_of_side` do,
/// where no folder for the export was made, no file has been read, or it does not name the
/// competition, the competition has no first match, the match no first game, or `name` did not play
/// in it.
#[then(
    expr = "in the first game of the first match of {string} the id of {string} is the one the tournament keeps them by"
)]
async fn game_of_match_says_the_players_id(
    world: &mut Accounts,
    competition: String,
    name: String,
) {
    let kept = world.tournament_player_called(&name).await;
    let game = placed(&match_said(world, "first", &competition), "games", "first");
    assert_eq!(said_of_side(&game, &name, "playerId"), kept.to_string());
}

/// Checks the first match of the competition `competition` in the file last read has `count` games.
///
/// # Panics
///
/// Where it has another number, or no list of games; or, as `match_said` does, where no folder for
/// the export was made, no file has been read, or it does not name the competition, or the
/// competition has no first match.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first match of {string} has {int} games")]
fn match_has_games(world: &mut Accounts, competition: String, count: usize) {
    let said = match_said(world, "first", &competition);
    assert_eq!(said["games"].as_array().expect("its games").len(), count);
}
