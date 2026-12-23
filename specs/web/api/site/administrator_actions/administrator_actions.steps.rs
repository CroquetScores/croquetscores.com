//! What an administrator asks of the website's own interface about a tournament, and about the
//! players a person asked to have their name taken off (`administrator_actions.feature`), asked as the admin's pages ask: a plain request with the
//! session the administrator holds, and the key the scenario chose to send where it is about a key
//! being no use.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{answered, bare, told};
use crate::support::running::control::encoded;
use crate::support::world::WebWorld;

fn address_of(world: &WebWorld, name: &str, action: &str) -> String {
    format!("/api/site/tournaments/{}/{action}", bare(world, name))
}

#[given(expr = "the notable status of the tournament {string} is removed from the website")]
#[when(expr = "the notable status of the tournament {string} is removed from the website")]
async fn the_notable_status_is_removed_from_the_website(world: &mut WebWorld, name: String) {
    let path = address_of(world, &name, "remove-notable-status");
    told(world, Method::POST, &path, None).await;
}

/// What the administrator has decided to send, kept beside the world rather than on it, which
/// every scenario in `specs/web` shares.
#[derive(Debug, Default)]
struct Judgement {
    message: String,
    archive: bool,
}

#[given(expr = "the words {string} are written to the managers")]
async fn the_words_are_written_to_the_managers(world: &mut WebWorld, words: String) {
    world.kept_mut::<Judgement>().message = words;
}

#[given("nothing is written to the managers")]
async fn nothing_is_written_to_the_managers(world: &mut WebWorld) {
    world.kept_mut::<Judgement>().message = String::new();
}

#[given(regex = r"^the tournament is (to be archived|not to be archived)$")]
async fn the_tournament_is_to_be_archived(world: &mut WebWorld, which: String) {
    world.kept_mut::<Judgement>().archive = which == "to be archived";
}

#[given(expr = "the tournament {string} is deleted from the website")]
#[when(expr = "the tournament {string} is deleted from the website")]
async fn the_tournament_is_deleted_from_the_website(world: &mut WebWorld, name: String) {
    let path = address_of(world, &name, "delete");
    let judgement = world.kept_mut::<Judgement>();
    let body = json!({ "message": judgement.message, "archive": judgement.archive });
    told(world, Method::POST, &path, Some(body)).await;
}

#[then("the tournament read says it is not national")]
async fn the_tournament_read_says_it_is_not_national(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(
        answer.field("national"),
        Some(&Value::Bool(false)),
        "{}",
        answer.body
    );
}

// The website's own interface says a refusal as `error`, where the public API says it as `code`,
// and says nothing of a key since it does not read one.
#[then("the website says the reader is not signed in")]
async fn the_website_says_the_reader_is_not_signed_in(world: &mut WebWorld) {
    let answer = answered(world);
    assert_eq!(answer.status, 401, "{}", answer.body);
    assert_eq!(
        answer.field("error"),
        Some(&json!("NotSignedIn")),
        "{}",
        answer.body
    );
}

#[then(expr = "the website refuses it with {string}")]
async fn the_website_refuses_it_with(world: &mut WebWorld, code: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 422, "{}", answer.body);
    assert_eq!(
        answer.field("error"),
        Some(&Value::String(code)),
        "{}",
        answer.body
    );
}

/// The players the last search for players to anonymise found, as the website answered them, kept
/// beside the world to be sent back as the ones chosen.
#[derive(Debug, Default)]
struct FoundToAnonymise(Vec<Value>);

/// The commentaries and notes the last search found, as the website answered them, kept beside the
/// world to be sent back as the ones chosen.
#[derive(Debug, Default)]
struct WritingFoundToAnonymise(Vec<Value>);

#[given(expr = "the players to anonymise have been searched for {string} on the website")]
#[when(expr = "the players to anonymise are searched for {string} on the website")]
async fn the_players_to_anonymise_are_searched_for(world: &mut WebWorld, text: String) {
    let path = format!("/api/site/players-to-anonymise?search={}", encoded(&text));
    let answer = told(world, Method::GET, &path, None).await;
    let found = answer
        .field("players")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    world.kept_mut::<FoundToAnonymise>().0 = found;
    let writing = answer
        .field("writing")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    world.kept_mut::<WritingFoundToAnonymise>().0 = writing;
}

// The commentaries and notes the website found, as it answered them.
fn writing_found(world: &WebWorld) -> Vec<Value> {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    answer
        .field("writing")
        .and_then(Value::as_array)
        .cloned()
        .expect("a list of commentaries and notes")
}

#[then(expr = "the website finds the commentary {string} to anonymise")]
async fn the_website_finds_the_commentary(world: &mut WebWorld, title: String) {
    let found = writing_found(world);
    assert!(
        found.iter().any(|written| {
            written.get("kind").and_then(Value::as_str) == Some("commentary")
                && written.get("title").and_then(Value::as_str) == Some(title.as_str())
        }),
        "{title} was not found: {found:?}"
    );
}

#[then("the website finds no commentary or note to anonymise")]
async fn the_website_finds_no_writing(world: &mut WebWorld) {
    let found = writing_found(world);
    assert!(found.is_empty(), "{found:?} were found");
}

// Every commentary and note the last search found, named as the website named them, sent with the
// name to take out of them where the scenario gave one, and without it where it did not.
async fn writing_anonymised(world: &mut WebWorld, name: Option<String>) {
    let chosen: Vec<Value> = world
        .kept_mut::<WritingFoundToAnonymise>()
        .0
        .iter()
        .map(|written| json!({ "kind": written.get("kind"), "id": written.get("id") }))
        .collect();
    assert!(!chosen.is_empty(), "nothing was found to anonymise");
    let mut body = anonymising(world, &[]);
    body["writing"] = Value::Array(chosen);
    if let Some(name) = name {
        body["name"] = Value::String(name);
    }
    told(
        world,
        Method::POST,
        "/api/site/players/anonymise",
        Some(body),
    )
    .await;
}

#[given(
    expr = "the commentaries and notes found are anonymised from the website, with the name {string}"
)]
async fn the_writing_found_is_anonymised(world: &mut WebWorld, name: String) {
    writing_anonymised(world, Some(name)).await;
    let answer = answered(world);
    assert_eq!(answer.status, 204, "{}", answer.body);
}

#[when("the commentaries and notes found are anonymised from the website, with no name")]
async fn the_writing_found_is_anonymised_unnamed(world: &mut WebWorld) {
    writing_anonymised(world, None).await;
}

// What the website found, by the name each player has in their tournament.
fn names_found(world: &WebWorld) -> Vec<String> {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    answer
        .field("players")
        .and_then(Value::as_array)
        .expect("a list of players")
        .iter()
        .filter_map(|player| player.get("name").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

#[then(expr = "the website finds the player {string} to anonymise")]
async fn the_website_finds_the_player_to_anonymise(world: &mut WebWorld, name: String) {
    let found = names_found(world);
    assert!(found.contains(&name), "{name} was not found: {found:?}");
}

// The players the website found, as it answered them.
fn players_found(world: &WebWorld) -> Vec<Value> {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    answer
        .field("players")
        .and_then(Value::as_array)
        .cloned()
        .expect("a list of players")
}

#[then(expr = "the website finds the player {string} to anonymise by its {string} side")]
async fn the_website_finds_the_player_by_its_side(
    world: &mut WebWorld,
    name: String,
    side: String,
) {
    let found = players_found(world);
    let player = found
        .iter()
        .find(|player| player.get("name").and_then(Value::as_str) == Some(name.as_str()))
        .unwrap_or_else(|| panic!("{name} was not found: {found:?}"));
    assert_eq!(
        player.get("side").and_then(Value::as_str),
        Some(side.as_str())
    );
}

// A pair with one side anonymised is called the anonymous name, then the pair's id, beside the
// partner's name.
#[then(expr = "the website finds a pair to anonymise that keeps {string}")]
async fn the_website_finds_a_pair_that_keeps(world: &mut WebWorld, partner: String) {
    let found = players_found(world);
    let kept = found.iter().any(|player| {
        let name = player
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let id = player
            .get("playerId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let anonymous = format!(
            "Anonymised Player {}",
            id.split_once('/').map_or(id, |(_, uuid)| uuid)
        );
        name == format!("{anonymous} & {partner}") || name == format!("{partner} & {anonymous}")
    });
    assert!(kept, "No pair keeps {partner}: {found:?}");
}

#[then("the website finds no player to anonymise")]
async fn the_website_finds_no_player_to_anonymise(world: &mut WebWorld) {
    let found = names_found(world);
    assert!(found.is_empty(), "{found:?} were found");
}

/// The comment an anonymising is sent with, kept beside the world; none is sent where the scenario
/// gave none.
#[derive(Debug, Default)]
struct CommentToSend(Option<String>);

#[given(expr = "the comment to send is {string}")]
async fn the_comment_to_send_is(world: &mut WebWorld, comment: String) {
    world.kept_mut::<CommentToSend>().0 = Some(comment);
}

// What is sent to anonymise `chosen`: the comment is left out where the scenario gave none, so
// that a request without one is sent as a caller that forgot it would send it.
fn anonymising(world: &mut WebWorld, chosen: &[Value]) -> Value {
    let mut body = json!({ "players": chosen });
    if let Some(comment) = world.kept_mut::<CommentToSend>().0.clone() {
        body["comment"] = Value::String(comment);
    }
    body
}

// Every player the last search found, named as the website named them.
#[given("the players found are anonymised from the website")]
#[when("the players found are anonymised from the website")]
async fn the_players_found_are_anonymised(world: &mut WebWorld) {
    let chosen: Vec<Value> = world
        .kept_mut::<FoundToAnonymise>()
        .0
        .iter()
        .map(|player| {
            json!({
                "tournament": player.get("tournamentId"),
                "team": player.get("teamId"),
                "player": player.get("playerId"),
                "side": player.get("side"),
            })
        })
        .collect();
    assert!(!chosen.is_empty(), "nobody was found to anonymise");
    let body = anonymising(world, &chosen);
    told(
        world,
        Method::POST,
        "/api/site/players/anonymise",
        Some(body),
    )
    .await;
}

#[when("nobody is anonymised from the website")]
async fn nobody_is_anonymised(world: &mut WebWorld) {
    let body = anonymising(world, &[]);
    told(
        world,
        Method::POST,
        "/api/site/players/anonymise",
        Some(body),
    )
    .await;
}

#[when("the anonymisings done are read from the website")]
async fn the_anonymisings_done_are_read(world: &mut WebWorld) {
    told(world, Method::GET, "/api/site/anonymisings", None).await;
}

#[then(expr = "the website answers an anonymising with the comment {string}")]
async fn the_website_answers_an_anonymising(world: &mut WebWorld, comment: String) {
    let answer = answered(world);
    assert_eq!(answer.status, 200, "{}", answer.body);
    let comments: Vec<&str> = answer
        .field("anonymisings")
        .and_then(Value::as_array)
        .expect("a list of anonymisings")
        .iter()
        .filter_map(|anonymising| anonymising.get("comment").and_then(Value::as_str))
        .collect();
    assert_eq!(comments, [comment.as_str()]);
}
