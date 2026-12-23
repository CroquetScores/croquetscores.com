//! What these scenarios send the API, as the admin's dialogs send it, and what it answers: plain
//! requests with the session the manager holds and the website they are said to be for, since
//! which website a request is for is the host it was addressed to
//! (`advantage_golf_croquet.feature`). No browser is needed.
use std::collections::HashMap;

use reqwest::Method;
use serde_json::Value;

use crate::api_v1_api_of_apps::next_address;
use crate::support::asking::http::client;
use crate::support::running::control::{self, call};
use crate::support::world::WebWorld;

/// The manager every scenario of these signs in as.
pub const MANAGER: &str = "manager@example.com";

/// What the API answered: its status, and its body where it said anything.
#[derive(Clone, Debug)]
pub struct Answered {
    /// The status it answered with.
    pub status: u16,
    /// Its body read as JSON, where it said anything.
    pub body: Option<Value>,
}

impl Answered {
    /// The body, for a message that shows it, or nothing where the API said nothing.
    pub fn shown(&self) -> String {
        self.body
            .as_ref()
            .map_or_else(String::new, Value::to_string)
    }

    /// The field `name` of the body, where it has one.
    pub fn field(&self, name: &str) -> Option<&Value> {
        self.body.as_ref().and_then(|body| body.get(name))
    }
}

/// What the scenario has made and what the last request was answered with, kept here rather than
/// on the world, which every scenario in `specs/web` shares.
#[derive(Debug, Default)]
pub struct Scene {
    /// The tournaments made, by name, as the API names them: the part of the id after
    /// `tournament/`. In the order they were made, since a step means the last.
    pub tournaments: Vec<(String, String)>,
    /// The competitions made, by tournament and name: the whole id.
    pub competitions: HashMap<String, String>,
    /// The teams made, by tournament and name: the whole id.
    pub teams: HashMap<String, String>,
    /// The tournament a step means when it says "the tournament".
    pub usual: String,
    /// What the last request was answered with.
    pub answered: Option<Answered>,
}

impl Scene {
    /// The tournament made and called `name`, as the API names it.
    ///
    /// # Panics
    ///
    /// Where none was made by that name.
    pub fn tournament(&self, name: &str) -> &str {
        self.tournaments
            .iter()
            .find(|(made, _)| made == name)
            .unwrap_or_else(|| panic!("No tournament called {name} was made."))
            .1
            .as_str()
    }

    /// Keeps the tournament called `name` as the API names it, after any made before.
    pub fn set_tournament(&mut self, name: &str, id: String) {
        self.tournaments.retain(|(made, _)| made != name);
        self.tournaments.push((name.to_owned(), id));
    }

    /// The name of the tournament made last.
    ///
    /// # Panics
    ///
    /// Where none was made.
    pub fn last_tournament(&self) -> String {
        self.tournaments
            .last()
            .map(|(name, _)| name.clone())
            .expect("No tournament was made.")
    }
}

/// What the scenario keeps of the API, made empty the first time it is asked for.
pub fn scene_of(world: &mut WebWorld) -> &mut Scene {
    world.kept_mut::<Scene>()
}

/// What the scenario keeps of the API, without making it.
///
/// # Panics
///
/// Where nothing has been made or asked.
pub fn scene_read(world: &WebWorld) -> &Scene {
    world
        .kept::<Scene>()
        .expect("Nothing has been made or asked of the API.")
}

/// `name` within `tournament`, as what is made in a tournament is kept.
pub fn within(tournament: &str, name: &str) -> String {
    format!("{tournament}\u{0}{name}")
}

/// What is after `kind/` in `id`.
///
/// # Panics
///
/// Where `id` is not one of that kind.
pub fn bare(id: &str, kind: &str) -> String {
    id.strip_prefix(&format!("{kind}/"))
        .unwrap_or_else(|| panic!("{id} is not a {kind} id."))
        .to_owned()
}

/// The whole id of the tournament the scenario made and called `name`.
///
/// # Panics
///
/// Where none was made by that name.
pub fn tournament_id_of(world: &WebWorld, name: &str) -> String {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was made."))
        .id
        .clone()
}

/// What the control is told, and what it answers with the id of.
///
/// # Panics
///
/// Where the site will not do `what`.
pub async fn made(what: &str, path: &str, body: Value) -> String {
    let answer = call(control::Method::Post, path, Some(body)).await;
    assert_eq!(
        answer.status, 201,
        "The site would not {what}: {} {}",
        answer.status, answer.body
    );
    let said: Value = answer.json();
    said["id"]
        .as_str()
        .unwrap_or_else(|| panic!("The site said no id: {said}"))
        .to_owned()
}

/// The API, asked as the manager, for the website `host`. The site trusts the proxy in front of it
/// for the host a reader typed, which is how a request says which website it is for, and says it
/// comes from its own pages, as the admin's requests do.
///
/// # Panics
///
/// Where the site does not answer, or answers something that is not JSON.
pub async fn asked(
    world: &mut WebWorld,
    host: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) {
    // An address under /api is already whole, as a route that has moved from /api/site to
    // /api/v1 is asked at where it is now.
    let whole = if path.starts_with("/api/") {
        path.to_owned()
    } else {
        format!("/api/site{path}")
    };
    let mut request = client()
        .request(method, format!("{}{whole}", world.base_url))
        .header("x-forwarded-host", host)
        .header("sec-fetch-site", "same-origin");
    // The API counts a caller with no key by their address, so each request comes from one of its
    // own, and what one scenario asked is not counted against the next.
    if whole.starts_with("/api/v1/") {
        request = request.header("x-forwarded-for", next_address());
    }
    if let Some(session) = &world.api_session {
        request = request.header("cookie", format!("session={session}"));
    }
    if let Some(body) = body {
        request = request
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{whole} was not answered: {failure}"));
    let status = answer.status().as_u16();
    let text = answer.text().await.unwrap_or_default();
    let body = if text.is_empty() {
        None
    } else {
        Some(
            serde_json::from_str(&text)
                .unwrap_or_else(|failure| panic!("{whole} answered {text}, not JSON ({failure})")),
        )
    };
    scene_of(world).answered = Some(Answered { status, body });
}

/// What the API last answered.
///
/// # Panics
///
/// Where nothing has been asked of it.
pub fn answered_of(world: &WebWorld) -> &Answered {
    world
        .kept::<Scene>()
        .and_then(|scene| scene.answered.as_ref())
        .expect("Nothing has been asked of the API.")
}
