//! What the features of the website's own interface share in asking it: a plain request as the
//! caller makes it, with the session they hold and the key they chose to send, either, both or
//! neither, from the website the scenario serves, and what they share in reading the lists it answers
//! with. The readers of names are kept here once, for every steps file that uses them.
use serde_json::Value;

use crate::api_v1_api_of_apps::{answered, asked, bearer, scene_of};
use crate::support::world::WebWorld;

/// Asks the website's interface for `path` as the scenario's caller asks it.
///
/// # Panics
///
/// Where the site does not answer, or answers something that is not JSON.
pub async fn asked_as_caller(world: &mut WebWorld, path: &str) {
    // The website the scenario said the site is served as, so that one can ask the same address of
    // two websites; croquetscores.com where it said none.
    let host = world
        .extra_headers
        .get("x-forwarded-host")
        .cloned()
        .unwrap_or_else(|| "croquetscores.com".to_owned());
    let scene = scene_of(world);
    let (session, sends) = (scene.session.clone(), scene.sends.clone());
    let mut headers = vec![("x-forwarded-host".to_owned(), host)];
    if let Some(session) = session {
        headers.push(("cookie".to_owned(), format!("session={session}")));
    }
    if let Some(sends) = sends {
        headers.extend(bearer(&sends));
    }
    asked(world, path, &headers).await;
}

/// A list the answer holds, by the name it is held under.
///
/// # Panics
///
/// Where nothing has been asked, or the answer holds no list by that name.
pub fn list_of(world: &WebWorld, name: &str) -> Vec<Value> {
    answered(world)
        .field(name)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| panic!("The answer held no {name}."))
}

/// The names of what is listed, in the order they are listed, and an empty one for what has
/// no name.
pub fn names_in(listed: &[Value]) -> Vec<String> {
    listed
        .iter()
        .map(|each| each["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Checks that `first` and `second` are both among `names`, and that `first` comes before.
///
/// # Panics
///
/// Where either is not listed, or `first` does not come before.
pub fn listed_before(names: &[String], first: &str, second: &str) {
    let one = names.iter().position(|each| each == first);
    let other = names.iter().position(|each| each == second);
    let (Some(one), Some(other)) = (one, other) else {
        panic!("Both are not listed: {}", names.join(", "));
    };
    assert!(one < other, "\"{first}\" is not before \"{second}\".");
}
