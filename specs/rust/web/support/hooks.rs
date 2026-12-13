//! What a module of the specs has done before or after every scenario, beyond what browser.rs
//! does for all of them. The TypeScript harness lets each module register a `Before` or an
//! `After` of its own; cucumber for Rust has one of each, for the runner, so each module's is
//! called from here in the order the TypeScript harness defines them. `AfterAll` is
//! [`after_all`], which the runner calls once its scenarios are over, before the site is stopped.
use super::world::WebWorld;

/// What modules do before each scenario, once the site has been told to forget and before its
/// browser is opened.
#[allow(clippy::unused_async)]
pub async fn before(_world: &mut WebWorld) {
    super::google_stand_in::before();
}

/// What modules do after each scenario, before its browser is closed.
#[allow(clippy::unused_async)]
pub async fn after(world: &mut WebWorld) {
    super::database_access::after().await;
    super::fake_world_rankings::after(world);
    crate::common_database_unavailable_database_unavailable::after().await;
}

/// What modules do once every scenario of the run is over, whether they passed or not, before the
/// browser and the site are stopped.
#[allow(clippy::unused_async)]
pub async fn after_all() {
    super::help_folders::after_all();
    super::route_hits::after_all();
    crate::common_database_unavailable_database_unavailable::after_all();
    crate::public_help_landing_page_help_landing_page::after_all();
    crate::api_site_help_search::after_all();
}
