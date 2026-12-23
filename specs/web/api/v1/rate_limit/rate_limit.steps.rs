//! The allowances the API holds each caller to (`rate_limit.feature`), asked as an app asks, from
//! addresses a scenario chooses. A key's allowance is changed as an administrator changes it, by
//! the interface the administrator's page uses.
use cucumber::{given, then, when};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api_v1_api_of_apps::{
    Headers, answered, as_if_from, asked, bearer, scene_of, with_that_key,
};
use crate::api_v1_permissions_permissions::{bare, permissions_of};
use crate::support::asking::http::client;
use crate::support::running::control::session_for;
use crate::support::world::WebWorld;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeyListed {
    id: String,
    owner: String,
    per_minute: u64,
    per_day: u64,
}

#[derive(Deserialize)]
struct KeysListed {
    keys: Vec<KeyListed>,
}

const ADMINISTRATOR: &str = "admin@example.com";

// Said as the administrator's page says it, from the same site and with its session, since the
// interface refuses a request that does not come from its own pages.
async fn as_administrator(
    world: &WebWorld,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> reqwest::Response {
    let mut request = client()
        .request(method, format!("{}/api/site{path}", world.base_url))
        .header(
            "cookie",
            format!("session={}", session_for(ADMINISTRATOR).await),
        )
        .header("sec-fetch-site", "same-origin");
    if let Some(body) = body {
        request = request
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("/api/site{path} was not answered: {failure}"))
}

/// What a key's allowance is changed to: a minute's, a day's, or either, the other left as it is.
#[derive(Clone, Copy, Default)]
struct Changes {
    per_minute: Option<u64>,
    per_day: Option<u64>,
}

async fn limit_of(world: &WebWorld, owner: &str, changes: Changes) {
    let listing = as_administrator(world, Method::GET, "/api-keys", None).await;
    assert_eq!(
        listing.status().as_u16(),
        200,
        "The administrator could not list keys."
    );
    let text = listing.text().await.unwrap_or_default();
    let KeysListed { keys } = serde_json::from_str(&text)
        .unwrap_or_else(|failure| panic!("The keys were listed as {text} ({failure})."));
    let theirs: Vec<&KeyListed> = keys.iter().filter(|each| each.owner == owner).collect();
    assert!(!theirs.is_empty(), "{owner} has no key.");
    for key in theirs {
        let answer = as_administrator(
            world,
            Method::POST,
            "/api-keys/limits",
            Some(json!({
                "keyId": key.id,
                "perMinute": changes.per_minute.unwrap_or(key.per_minute),
                "perDay": changes.per_day.unwrap_or(key.per_day),
            })),
        )
        .await;
        assert_eq!(
            answer.status().as_u16(),
            204,
            "The limits were not changed."
        );
    }
}

#[given(expr = "the key of {string} is limited to {int} a minute")]
async fn the_key_is_limited_a_minute(world: &mut WebWorld, owner: String, per_minute: u64) {
    let changes = Changes {
        per_minute: Some(per_minute),
        ..Changes::default()
    };
    limit_of(world, &owner, changes).await;
}

#[given(expr = "the key of {string} is limited to {int} a day")]
async fn the_key_is_limited_a_day(world: &mut WebWorld, owner: String, per_day: u64) {
    let changes = Changes {
        per_day: Some(per_day),
        ..Changes::default()
    };
    limit_of(world, &owner, changes).await;
}

async fn asked_times(
    world: &mut WebWorld,
    tournament: &str,
    times: u32,
    headers: &[(String, String)],
) {
    for _ in 0..times {
        let path = permissions_of(&bare(world, tournament));
        asked(world, &path, headers).await;
    }
}

#[given(expr = "the permissions in {string} have been asked {int} times with that key")]
async fn asked_times_with_that_key(world: &mut WebWorld, tournament: String, times: u32) {
    let headers = with_that_key(world);
    asked_times(world, &tournament, times, &headers).await;
}

#[given(expr = "the permissions in {string} have been asked {int} times with the key {string}")]
async fn asked_times_with_the_key(
    world: &mut WebWorld,
    tournament: String,
    times: u32,
    key: String,
) {
    asked_times(world, &tournament, times, &bearer(&key)).await;
}

#[given(expr = "the permissions in {string} have been asked {int} times with no key")]
async fn asked_times_with_no_key(world: &mut WebWorld, tournament: String, times: u32) {
    asked_times(world, &tournament, times, &[]).await;
}

#[given(expr = "the API has been asked for an address there is nothing at {int} times")]
async fn asked_for_nothing_times(world: &mut WebWorld, times: u32) {
    for _ in 0..times {
        let headers = with_that_key(world);
        asked(world, "/api/v1/nothing-here", &headers).await;
    }
}

// Read as JavaScript's Number reads a header, so that what is not a number is not one here either,
// and nothing but spaces is nought.
fn number_in(world: &WebWorld, header: &str) -> f64 {
    let said = answered(world)
        .header(header)
        .unwrap_or_else(|| panic!("The API sent no {header}."));
    let said = said.trim();
    if said.is_empty() {
        0.0
    } else {
        said.parse().unwrap_or(f64::NAN)
    }
}

#[then(expr = "the API says the allowance was {int}")]
async fn the_allowance_was(world: &mut WebWorld, allowance: u32) {
    assert_eq!(number_in(world, "ratelimit-limit"), f64::from(allowance));
}

#[then(expr = "the API says {int} are left")]
async fn are_left(world: &mut WebWorld, left: u32) {
    assert_eq!(number_in(world, "ratelimit-remaining"), f64::from(left));
}

#[then("the API says when the allowance is made again")]
async fn when_the_allowance_is_made_again(world: &mut WebWorld) {
    let reset = number_in(world, "ratelimit-reset");
    assert!(reset >= 0.0, "{reset}");
}

#[then("the API tells the caller to wait a number of seconds")]
async fn the_caller_is_told_to_wait(world: &mut WebWorld) {
    let wait = answered(world).header("retry-after").unwrap_or_default();
    assert!(
        !wait.is_empty() && wait.bytes().all(|byte| byte.is_ascii_digit()),
        "{wait}"
    );
}

/// The statuses the site's own interface answered, in the order it was asked.
struct Statuses(Vec<u16>);

// The website's own interface asks nothing of a key, so it is asked without one, and as often as
// the scenario says.
#[when(expr = "the site's own interface is asked {int} times")]
async fn the_sites_own_interface_is_asked(world: &mut WebWorld, times: u32) {
    let mut seen = Vec::new();
    for _ in 0..times {
        let mut request = client().get(format!("{}/api/site/api-keys", world.base_url));
        for (name, value) in as_if_from(world) {
            request = request.header(name, value);
        }
        let answer = request
            .send()
            .await
            .unwrap_or_else(|failure| panic!("/api/site/api-keys was not answered: {failure}"));
        seen.push(answer.status().as_u16());
        let _ = answer.bytes().await;
    }
    world.keep(Statuses(seen));
}

#[then("none of the answers was 429")]
async fn none_of_the_answers_was_429(world: &mut WebWorld) {
    let Some(Statuses(seen)) = world.kept::<Statuses>().filter(|kept| !kept.0.is_empty()) else {
        panic!("Nothing was asked.");
    };
    assert!(
        !seen.contains(&429),
        "Some were refused: {}.",
        seen.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    );
}

// What the website's own forms ask of the API as a reader signed in, which is the session and no
// key: the way the browser sends it. Each scenario's reader is the one it signed in, and asked as
// nobody where none was. An app signed in as a reader sends the key the scenario chose with it,
// where it chose one.
fn list_address(list: &str) -> &str {
    match list {
        "sports" => "/api/v1/tournaments/sports",
        "formats" => "/api/v1/tournaments/formats",
        "countries" => "/api/v1/countries",
        "tournaments" => "/api/v1/tournaments",
        "tournaments of 2026" => "/api/v1/tournaments?year=2026",
        "the tournament names" => "/api/v1/tournaments/names",
        "my tournaments of 2026" => "/api/v1/my/tournaments?year=2026",
        "my years" => "/api/v1/my/tournament-years",
        "whether Advantage is offered" => "/api/v1/advantage-golf-croquet",
        other => other,
    }
}

async fn asked_by_the_caller(world: &mut WebWorld, list: &str) {
    let scene = scene_of(world);
    let mut headers: Headers = match scene.session.clone() {
        None => Vec::new(),
        Some(session) => vec![
            ("cookie".to_owned(), format!("session={session}")),
            ("sec-fetch-site".to_owned(), "same-origin".to_owned()),
        ],
    };
    if let Some(key) = scene.sends.clone() {
        headers.extend(bearer(&key));
    }
    asked(world, list_address(list), &headers).await;
}

#[given(
    regex = r"^the (sports|formats|countries|tournaments|tournaments of 2026) have been asked (\d+) times by the caller$"
)]
async fn the_lists_have_been_asked_by_the_caller(world: &mut WebWorld, list: String, times: u32) {
    for _ in 0..times {
        asked_by_the_caller(world, &list).await;
    }
}

#[when(
    regex = r"^the (sports|formats|countries|tournaments|tournaments of 2026) are asked by the caller$"
)]
async fn the_lists_are_asked_by_the_caller(world: &mut WebWorld, list: String) {
    asked_by_the_caller(world, &list).await;
}

// What the website's admin asks for a tournament it manages, as a list is asked above.
fn managed_address(world: &WebWorld, list: &str, tournament: &str) -> String {
    format!("/api/v1/tournaments/{}/{list}", bare(world, tournament))
}

#[given(
    regex = r#"^the (notes|scorers|teams) of "([^"]*)" have been asked (\d+) times by the caller$"#
)]
async fn the_managed_have_been_asked_by_the_caller(
    world: &mut WebWorld,
    list: String,
    tournament: String,
    times: u32,
) {
    let address = managed_address(world, &list, &tournament);
    for _ in 0..times {
        asked_by_the_caller(world, &address).await;
    }
}

#[when(regex = r#"^the (notes|scorers|teams) of "([^"]*)" are asked by the caller$"#)]
async fn the_managed_are_asked_by_the_caller(
    world: &mut WebWorld,
    list: String,
    tournament: String,
) {
    let address = managed_address(world, &list, &tournament);
    asked_by_the_caller(world, &address).await;
}

// What a form or the admin asks for that is the reader's or the website's and no tournament's.
#[given(
    regex = r"^(the tournament names|my tournaments of 2026|my years) have been asked (\d+) times by the caller$"
)]
async fn the_readers_have_been_asked_by_the_caller(world: &mut WebWorld, what: String, times: u32) {
    for _ in 0..times {
        asked_by_the_caller(world, &what).await;
    }
}

#[when(regex = r"^(the tournament names|my tournaments of 2026|my years) are asked by the caller$")]
async fn the_readers_are_asked_by_the_caller(world: &mut WebWorld, what: String) {
    asked_by_the_caller(world, &what).await;
}

#[given(expr = "the competition names of {string} have been asked {int} times by the caller")]
async fn the_competition_names_have_been_asked_by_the_caller(
    world: &mut WebWorld,
    tournament: String,
    times: u32,
) {
    let address = managed_address(world, "competition-names", &tournament);
    for _ in 0..times {
        asked_by_the_caller(world, &address).await;
    }
}

#[when(expr = "the competition names of {string} are asked by the caller")]
async fn the_competition_names_are_asked_by_the_caller(world: &mut WebWorld, tournament: String) {
    let address = managed_address(world, "competition-names", &tournament);
    asked_by_the_caller(world, &address).await;
}

#[given(expr = "whether Advantage is offered has been asked {int} times by the caller")]
async fn whether_advantage_is_offered_has_been_asked(world: &mut WebWorld, times: u32) {
    for _ in 0..times {
        asked_by_the_caller(world, "whether Advantage is offered").await;
    }
}

#[when("whether Advantage is offered is asked by the caller")]
async fn whether_advantage_is_offered_is_asked(world: &mut WebWorld) {
    asked_by_the_caller(world, "whether Advantage is offered").await;
}
