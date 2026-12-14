//! What a scenario has its browser, and its page reads, say on every request, kept on the world
//! so that a browser made again for scripting or for a reader who comes back says the same
//! (browser.rs). The TypeScript harness's was `specs/web/support/headers.ts`.
use super::world::WebWorld;

/// Has every request from here on carry `name`, in the browser if there is one.
///
/// # Panics
///
/// Where the browser will not be told.
pub async fn telling(world: &mut WebWorld, name: &str, value: &str) {
    world
        .extra_headers
        .insert(name.to_owned(), value.to_owned());
    if let Some(page) = &world.page {
        page.set_extra_http_headers(world.extra_headers.clone())
            .await
            .expect("the browser told what to say on every request");
    }
}
