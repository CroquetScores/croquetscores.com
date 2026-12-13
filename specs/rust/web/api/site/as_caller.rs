//! What the features of the website's own interface share in asking it: a plain request as the
//! caller makes it, with the session they hold and the key they chose to send, either, both or
//! neither, from the website the specs serve. The TypeScript is `specs/web/api/site/asCaller.ts`.
use serde_json::Value;

use crate::api_v1_api_of_apps::{answered, asked, bearer, scene_of};
use crate::support::world::WebWorld;

/// Asks the website's interface for `path` as the scenario's caller asks it.
///
/// # Panics
///
/// Where the site does not answer, or answers something that is not JSON.
pub async fn asked_as_caller(world: &mut WebWorld, path: &str) {
    let scene = scene_of(world);
    let (session, sends) = (scene.session.clone(), scene.sends.clone());
    let mut headers = vec![(
        "x-forwarded-host".to_owned(),
        "croquetscores.com".to_owned(),
    )];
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
