//! The public API's answer to what a key may do in a tournament (`permissions.feature`), asked as
//! an app asks: plain requests, with the key as a bearer token. A key is made as its owner makes
//! one, by the page that makes them, so that nothing of the site's code is named here. Asked with
//! whatever the caller holds, it goes with the session of the reader signed in, and the key the
//! caller sends, as the routes that change something are asked (`writer.feature`).
use cucumber::{then, when};
use reqwest::Method;
use serde_json::{Value, json};

use crate::api_site_advantage_api_scene::tournament_id_of;
use crate::api_v1_api_of_apps::{
    Answer, answered, asked, bearer, key_made, scene_of, told, with_that_key,
};
use crate::support::asking::http::client;
use crate::support::world::WebWorld;

/// Where the API says what a key may do in the tournament the address names by the part of its id
/// after `tournament/`.
pub fn permissions_of(tournament: &str) -> String {
    format!("/api/v1/tournaments/{tournament}/permissions")
}

/// The tournament the scenario calls `name`, by the part of its id after `tournament/`, as the
/// API's addresses name it.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`.
pub fn bare(world: &WebWorld, name: &str) -> String {
    let id = tournament_id_of(world, name);
    id.strip_prefix("tournament/").unwrap_or(&id).to_owned()
}

/// Asks for `path` as the website's own page asks, with the session of the reader the scenario
/// signed in, and keeps what it lists as the answer the steps read: which is how a manager sees
/// what the API was asked to change.
///
/// # Panics
///
/// Where the site will not list it, or lists it as what is not JSON.
pub async fn listed_to_the_caller(world: &mut WebWorld, path: &str, refused: &str) {
    let session = scene_of(world).session.clone().unwrap_or_default();
    let answer = client()
        .get(format!("{}{path}", world.base_url))
        .header("cookie", format!("session={session}"))
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    assert_eq!(answer.status().as_u16(), 200, "{refused}");
    let status = answer.status().as_u16();
    let headers = answer.headers().clone();
    let text = answer.text().await.unwrap_or_default();
    let body: Value = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("{path} answered {text}, not JSON ({failure})"));
    scene_of(world).answer = Some(Answer {
        status,
        headers,
        body,
    });
}

#[when(expr = "the permissions in {string} are asked with no key")]
async fn asked_with_no_key(world: &mut WebWorld, tournament: String) {
    let path = permissions_of(&bare(world, &tournament));
    asked(world, &path, &[]).await;
}

#[when(expr = "the permissions in {string} are asked with that key")]
async fn asked_with_that_key(world: &mut WebWorld, tournament: String) {
    let path = permissions_of(&bare(world, &tournament));
    let headers = with_that_key(world);
    asked(world, &path, &headers).await;
}

#[when(expr = "the permissions in {string} are asked with that key in the address")]
async fn asked_with_that_key_in_the_address(world: &mut WebWorld, tournament: String) {
    let path = format!(
        "{}?key={}",
        permissions_of(&bare(world, &tournament)),
        key_made(world)
    );
    asked(world, &path, &[]).await;
}

#[when(expr = "the permissions in {string} are asked with the key {string}")]
async fn asked_with_the_key(world: &mut WebWorld, tournament: String, key: String) {
    let path = permissions_of(&bare(world, &tournament));
    asked(world, &path, &bearer(&key)).await;
}

#[when("the permissions in a tournament there is not are asked with that key")]
async fn asked_of_no_tournament_with_that_key(world: &mut WebWorld) {
    let headers = with_that_key(world);
    asked(world, &permissions_of("not-a-tournament"), &headers).await;
}

#[when(expr = "the permissions in a tournament there is not are asked with the key {string}")]
async fn asked_of_no_tournament_with_the_key(world: &mut WebWorld, key: String) {
    asked(world, &permissions_of("not-a-tournament"), &bearer(&key)).await;
}

#[when(expr = "the permissions in {string} are asked")]
async fn asked_by_the_caller(world: &mut WebWorld, tournament: String) {
    let path = permissions_of(&bare(world, &tournament));
    told(world, Method::GET, &path, None).await;
}

#[when("the permissions in a tournament there is not are asked")]
async fn asked_of_no_tournament_by_the_caller(world: &mut WebWorld) {
    told(
        world,
        Method::GET,
        &permissions_of("not-a-tournament"),
        None,
    )
    .await;
}

#[then(expr = "the API says the part is {string}")]
async fn the_api_says_the_part_is(world: &mut WebWorld, part: String) {
    assert_eq!(answered(world).field("part"), Some(&json!(part)));
}

#[then("the API says the key may write")]
async fn the_key_may_write(world: &mut WebWorld) {
    assert_eq!(answered(world).field("mayWrite"), Some(&json!(true)));
}

#[then("the API says the key may not write")]
async fn the_key_may_not_write(world: &mut WebWorld) {
    assert_eq!(answered(world).field("mayWrite"), Some(&json!(false)));
}

#[then("the API says the key may read")]
async fn the_key_may_read(world: &mut WebWorld) {
    assert_eq!(answered(world).field("mayRead"), Some(&json!(true)));
}
