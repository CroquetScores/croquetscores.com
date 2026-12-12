//! The countries the world rankings' lists name, for a site with the test control, as the
//! `listedCountries` of `server.ts` is for the TypeScript site: none until a scenario says which,
//! since what the lists in the repository name changes as they are kept up, and a scenario about a
//! tournament in a country the lists do not name must not start passing or failing as they change.
//!
//! Part of the test control, and guarded as it is: made by the composition root only for a site
//! given a token (server.rs), and told only by the control's own routes, which answer only to the
//! token (`test_control.rs`). A site given no token reads the lists in the repository.

// Held to pedantic Clippy, and to documenting and debugging every public item, a module at a
// time until the whole crate is (#1498's conventions).
#![warn(clippy::pedantic, missing_docs, missing_debug_implementations)]

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use croquetscores_application::world_ranking_countries::WorldRankingCountries;
use croquetscores_application::world_ranking_lists::WorldRankingSport;
use croquetscores_domain::tournaments::value_objects::countries::Countries;
use serde_json::Value;

use crate::test_control::{body_of, refused};

/// The countries a scenario has said the lists name, by the code of each, for each sport.
///
/// Shared between the site, which asks it, and the control, which tells it, so what it is told is
/// held behind a lock.
#[derive(Debug, Default)]
pub struct ListedCountries {
    listed: Mutex<HashMap<WorldRankingSport, HashSet<String>>>,
}

impl ListedCountries {
    /// The list of `sport` said to name the country whose code is `code`.
    pub fn list(&self, sport: WorldRankingSport, code: &str) {
        self.lock()
            .entry(sport)
            .or_default()
            .insert(code.to_owned());
    }

    /// Every list said to name nothing again, as the site does when it forgets what it kept.
    pub fn reset(&self) {
        self.lock().clear();
    }

    // A lock poisoned by a panic elsewhere still holds whole values, since none is written halfway,
    // so it is read rather than passed on as a second panic, as the stand-in's is.
    fn lock(&self) -> MutexGuard<'_, HashMap<WorldRankingSport, HashSet<String>>> {
        self.listed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl WorldRankingCountries for ListedCountries {
    fn countries_of(&self, sport: WorldRankingSport) -> HashSet<String> {
        self.lock().get(&sport).cloned().unwrap_or_default()
    }
}

/// The control's route that says a list names a country, beneath the control's prefix, which the
/// control puts among its own (`test_control.rs`), so that it answers only to its token.
///
/// # Panics
///
/// Never in practice: only where a route it adds is at an address already on the router, as
/// `Router::route` says, and no two of the site's routes share one.
pub(crate) fn routes(listed: &Arc<ListedCountries>) -> Router {
    let listing = Arc::clone(listed);
    Router::new().route(
        "/__test/world-ranking-countries",
        post(move |request: Request| list(Arc::clone(&listing), request)),
    )
}

// A list said to name a country, as `{"sport": "ac", "country": "Australia"}` says: the sport by
// its code, and the country by its name in English, as a scenario names it. A sport the world
// rankings have no list of, or a country the site does not have, is refused, as the TypeScript
// control refuses it.
async fn list(listed: Arc<ListedCountries>, request: Request) -> Response {
    let said = body_of(request).await.unwrap_or(Value::Null);
    let sport = said
        .get("sport")
        .and_then(Value::as_str)
        .and_then(|code| code.parse::<WorldRankingSport>().ok());
    let named = said.get("country").and_then(Value::as_str);
    let country = named.and_then(|named| {
        Countries::there_are()
            .all()
            .into_iter()
            .find(|country| country.name() == named)
    });
    let (Some(sport), Some(country)) = (sport, country) else {
        return refused("TestControl.NotWritable");
    };
    listed.list(sport, country.code());
    (
        StatusCode::CREATED,
        [(CONTENT_TYPE, "application/json; charset=utf-8")],
        "{}",
    )
        .into_response()
}
