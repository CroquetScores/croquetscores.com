//! What an administrator asks of the website's own interface about a tournament
//! (`administrator_actions.feature`), asked as the admin's pages ask: a plain request with the
//! session the administrator holds, and the key the scenario chose to send where it is about a key
//! being no use. The TypeScript is
//! `specs/web/api/site/administrator-actions/administratorActions.steps.ts`.
use cucumber::{given, then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{answered, bare, told};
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
/// every scenario in `specs/rust/web` shares.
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
