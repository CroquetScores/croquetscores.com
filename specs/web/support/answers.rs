//! What the site answered a page opened or posted to with, so that a scenario can say a page is
//! not there. Kept where the pages read without a browser keep theirs (looking.rs), since "the
//! page is not found" is one step for both. The TypeScript harness's was
//! `specs/web/support/answers.ts`.
use serde_json::{Map, Value, json};
use url::Url;

use super::world::{Looked, WebWorld};

/// Keeps what the site answered this scenario's last opening or posting with.
pub fn answered_with(world: &mut WebWorld, status: u16) {
    world.looked = Some(Looked {
        body: String::new(),
        status,
    });
}

/// Opens `path` in the scenario's browser, keeping what it was answered with.
///
/// # Panics
///
/// Where the page will not open.
pub async fn open_and_keep_the_answer(world: &mut WebWorld, path: &str) {
    let response = world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
    if let Some(response) = response {
        answered_with(world, response.status());
    }
}

/// Posts `form` to `path` from the scenario's browser, and keeps what it was answered with.
/// Posted by the page rather than by a form on it, because the page with the form is the one that
/// is not there; and by the page rather than by a request of the test's own, because the session
/// cookie is Secure, which a browser sends to 127.0.0.1 and a plain request over http does not.
///
/// # Panics
///
/// Where the site's page will not open, or the page cannot post.
pub async fn post_and_keep_the_answer(world: &mut WebWorld, path: &str, form: &[(&str, &str)]) {
    let site = Url::parse(&world.base_url).expect("the site's address");
    let on = Url::parse(&world.page().url()).ok();
    if on.is_none_or(|on| on.origin() != site.origin()) {
        world
            .page()
            .goto(site.as_str(), None)
            .await
            .unwrap_or_else(|failure| panic!("The site would not open: {failure}"));
    }
    let form: Map<String, Value> = form
        .iter()
        .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
        .collect();
    let status: u16 = world
        .page()
        .evaluate(
            r#"async ({ path, form }) =>
              (
                await fetch(path, {
                  method: "POST",
                  body: new URLSearchParams(form),
                  redirect: "manual",
                })
              ).status"#,
            Some(&json!({ "path": path, "form": form })),
        )
        .await
        .unwrap_or_else(|failure| panic!("{path} could not be posted to: {failure}"));
    answered_with(world, status);
}
