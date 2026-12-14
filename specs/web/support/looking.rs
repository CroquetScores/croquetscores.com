//! Pages read without a browser: asked for by address, as a reader who is not signed in asks, and
//! answered with what the site says. A redirect is not followed, so that a page that sends the
//! reader elsewhere, to sign in say, is not taken for the page it sent them to. The TypeScript
//! harness's was `specs/web/support/looking.ts`.
use cucumber::{then, when};

use super::http::client;
use super::world::{Looked, WebWorld};

/// Asks for the page at `address`, with what the scenario's reader says on every request, and
/// keeps what the site answered.
///
/// # Panics
///
/// Where the site does not answer.
pub async fn look(world: &mut WebWorld, address: &str) {
    let mut request = client().get(format!("{}{address}", world.base_url));
    for (name, value) in &world.extra_headers {
        request = request.header(name, value);
    }
    let response = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{address} was not answered: {failure}"));
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    world.looked = Some(Looked { body, status });
}

/// What the page last looked at says.
///
/// # Panics
///
/// Where no page was opened.
pub fn looked_at(world: &WebWorld) -> &str {
    &world.looked.as_ref().expect("No page was opened.").body
}

#[when(expr = "the help page {string} is looked at")]
async fn the_help_page_is_looked_at(world: &mut WebWorld, name: String) {
    look(world, &format!("/help/{name}")).await;
}

#[when(expr = "the page at {string} is looked at")]
async fn the_page_at_is_looked_at(world: &mut WebWorld, address: String) {
    look(world, &address).await;
}

#[then("the page is not found")]
async fn the_page_is_not_found(world: &mut WebWorld) {
    let looked = world.looked.as_ref().expect("No page was opened.");
    assert_eq!(looked.status, 404);
}

#[then("the page opens")]
async fn the_page_opens(world: &mut WebWorld) {
    let looked = world.looked.as_ref().expect("No page was opened.");
    assert_eq!(looked.status, 200);
}
