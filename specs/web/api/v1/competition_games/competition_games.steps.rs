//! A competition's games recorded and changed through the API (`competition_games.feature`), asked
//! as the website's page or an app asks: a plain request, signed in by a session, a key or neither,
//! as the scenario chose. The TypeScript was
//! `specs/web/api/v1/competition-games/competitionGames.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Map, Value, json};

use crate::api_site_advantage_api_scene::within;
use crate::api_v1_api_of_apps::{Answer, answered, said_as_text, scene_of, told};
use crate::api_v1_permissions_permissions::bare;
use crate::support::http::client;
use crate::support::ids::part_of;
use crate::support::world::WebWorld;

/// The competition `competition` of `tournament` in the API at `api`, each by the part of its id
/// after its kind.
///
/// # Panics
///
/// Where the scenario has no competition of that name in that tournament.
pub fn competition_at(world: &WebWorld, competition: &str, tournament: &str, api: &str) -> String {
    let id = world
        .competitions
        .get(&within(tournament, competition))
        .unwrap_or_else(|| panic!("No competition called {competition}."));
    format!(
        "{api}/tournaments/{}/competitions/{}",
        bare(world, tournament),
        part_of(id)
    )
}

fn player_of(world: &WebWorld, player: &str, competition: &str, tournament: &str) -> String {
    let id = world
        .entered
        .get(&within(&within(tournament, competition), player))
        .unwrap_or_else(|| panic!("{player} was not entered in {competition}."));
    part_of(id).to_owned()
}

/// Who won and who lost, and the scores, as the game is told to the API.
struct Recorded {
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
}

fn body_of(world: &WebWorld, game: &Recorded) -> Value {
    json!({
        "winner": player_of(world, &game.winner, &game.competition, &game.tournament),
        "loser": player_of(world, &game.loser, &game.competition, &game.tournament),
        "winnerScore": game.winner_score,
        "loserScore": game.loser_score,
    })
}

#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is recorded in "([^"]*)" of "([^"]*)"$"#
)]
#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is recorded in "([^"]*)" of "([^"]*)"$"#
)]
async fn the_game_is_recorded(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
) {
    let game = Recorded {
        winner,
        loser,
        winner_score,
        loser_score,
        competition,
        tournament,
    };
    let path = format!(
        "{}/games",
        competition_at(world, &game.competition, &game.tournament, "/api/v1")
    );
    let body = body_of(world, &game);
    let answer = told(world, Method::POST, &path, Some(body)).await;
    // Known by who beat whom, as the games a scenario says are already there are, so that what
    // asks about it can name it.
    if answer.status == 201 {
        world.games.insert(
            within(
                &within(&game.tournament, &game.competition),
                &format!("{}>{}", game.winner, game.loser),
            ),
            said_as_text(answer.field("id")),
        );
    }
}

#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is recorded in "([^"]*)" of "([^"]*)" at the address it was at$"#
)]
async fn the_game_is_recorded_at_the_address_it_was_at(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
) {
    let game = Recorded {
        winner,
        loser,
        winner_score,
        loser_score,
        competition,
        tournament,
    };
    let path = format!(
        "{}/games",
        competition_at(world, &game.competition, &game.tournament, "/api/site")
    );
    let body = body_of(world, &game);
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(expr = "a game with no winner is recorded in {string} of {string}")]
async fn a_game_with_no_winner_is_recorded(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    let path = format!(
        "{}/games",
        competition_at(world, &competition, &tournament, "/api/v1")
    );
    let body = json!({
        "loser": player_of(world, "Bob Bowler", &competition, &tournament),
        "winnerScore": "26",
        "loserScore": "10",
    });
    told(world, Method::POST, &path, Some(body)).await;
}

/// The game of `winner` beating `loser` in the API at `api`, by the part of its id after `game/`,
/// as a scenario knows it by who beat whom.
///
/// # Panics
///
/// Where the scenario knows no such game.
pub fn game_at(
    world: &WebWorld,
    winner: &str,
    loser: &str,
    competition: &str,
    tournament: &str,
    api: &str,
) -> String {
    let id = world
        .games
        .get(&within(
            &within(tournament, competition),
            &format!("{winner}>{loser}"),
        ))
        .unwrap_or_else(|| panic!("No game of {winner} beating {loser}."));
    format!(
        "{}/games/{}",
        competition_at(world, competition, tournament, api),
        part_of(id)
    )
}

#[given(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is corrected to (\S+) to (\S+)$"#
)]
#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is corrected to (\S+) to (\S+)$"#
)]
async fn the_game_is_corrected(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
    winner_score: String,
    loser_score: String,
) {
    let path = format!(
        "{}/correct",
        game_at(world, &winner, &loser, &competition, &tournament, "/api/v1")
    );
    let body = json!({ "winnerScore": winner_score, "loserScore": loser_score });
    told(world, Method::POST, &path, Some(body)).await;
}

#[when(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" in "([^"]*)" of "([^"]*)" is corrected to (\S+) to (\S+) at the address it was at$"#
)]
async fn the_game_is_corrected_at_the_address_it_was_at(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
    winner_score: String,
    loser_score: String,
) {
    let path = format!(
        "{}/correct",
        game_at(
            world,
            &winner,
            &loser,
            &competition,
            &tournament,
            "/api/site"
        )
    );
    let body = json!({ "winnerScore": winner_score, "loserScore": loser_score });
    told(world, Method::POST, &path, Some(body)).await;
}

/// Asks for `what` of the competition `competition` of `tournament` as the website's own page
/// asks, with the session of the reader the scenario signed in, and keeps what it lists as the
/// answer the steps read: which is how a manager sees what the API was asked to change.
///
/// # Panics
///
/// Where the caller is not signed in, or the site will not list it, or lists it as what is not
/// JSON.
pub async fn competition_listed_to_the_caller(
    world: &mut WebWorld,
    competition: &str,
    tournament: &str,
    what: &str,
) {
    let session = scene_of(world)
        .session
        .clone()
        .expect("The caller is not signed in.");
    let path = format!(
        "{}/{what}",
        competition_at(world, competition, tournament, "/api/site")
    );
    let answer = client()
        .get(format!("{}{path}", world.base_url))
        .header("cookie", format!("session={session}"))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = answer.status().as_u16();
    assert_eq!(status, 200, "The site would not list the {what}.");
    let headers = answer.headers().clone();
    let text = answer.text().await.unwrap_or_default();
    let body: Value = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("{text} is not the {what} listed, as JSON ({failure})"));
    scene_of(world).answer = Some(Answer {
        status,
        headers,
        body,
    });
}

// What the website's own page lists of a competition's games, which is how a manager sees them.
#[when(expr = "the games of {string} in {string} are listed to the caller")]
async fn the_games_are_listed_to_the_caller(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
) {
    competition_listed_to_the_caller(world, &competition, &tournament, "games").await;
}

/// The games the website's own page listed last.
///
/// # Panics
///
/// Where what it answered listed none.
pub fn games_listed(world: &WebWorld) -> &Vec<Value> {
    answered(world)
        .field("games")
        .and_then(Value::as_array)
        .expect("The site listed no games.")
}

#[then("the API says the id of the game")]
async fn the_api_says_the_id_of_the_game(world: &mut WebWorld) {
    let id = said_as_text(answered(world).field("id"));
    assert!(id.starts_with("game/"), "{id}");
}

#[then("the site lists one game")]
async fn the_site_lists_one_game(world: &mut WebWorld) {
    assert_eq!(games_listed(world).len(), 1);
}

#[then(expr = "the site lists the game as {int} to {int}")]
async fn the_site_lists_the_game_as(world: &mut WebWorld, winner_score: i64, loser_score: i64) {
    let game = games_listed(world).first().and_then(Value::as_object);
    let field = |name: &str| {
        game.and_then(|game: &Map<String, Value>| game.get(name))
            .cloned()
    };
    assert_eq!(
        field("winnerScore"),
        Some(Value::String(winner_score.to_string()))
    );
    assert_eq!(
        field("loserScore"),
        Some(Value::String(loser_score.to_string()))
    );
}
