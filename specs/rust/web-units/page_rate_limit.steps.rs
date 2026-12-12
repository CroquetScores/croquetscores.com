//! The steps of `page_rate_limit.feature`, carried out against `rust/crates/web/src/page_limit.rs`
//! laid over the application as the composition root builds it (`rust/crates/web/src/server.rs`),
//! with the site's own events, over Postgres, and asked in process; and against the loader the
//! site's settings are read by, which is where the allowance is refused. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The composition root does not yet lay the limit, nor the site's files, since both count by the
//! address a connection came in on, which waits for whatever first serves the site from a socket.
//! So they are laid here over the example page, as `maintenance.steps.rs` lays the switch, in the
//! order the TypeScript site lays them: the files and the page, the limit over both, and what
//! knows the reader over that, since a reader who is signed in is not counted. Each request
//! carries the address of its connection, as a server listening on a socket puts it there.
//!
//! What says who the reader is stands for the sessions, which are not in Rust yet: it reads a
//! cookie of the scenarios' own (`support/reader.rs`). The TypeScript steps sign a reader in for
//! real; what is said here is only that somebody is, which is all the limit asks.
#![warn(clippy::pedantic)]
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Included under names the steps beneath never use themselves, as server.steps.rs does, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's, wherever its file is.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
#[path = "support/reader.rs"]
#[allow(dead_code)]
mod scenario_reader;

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use application::Built;
use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::header::{COOKIE, RETRY_AFTER};
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode};
use axum::response::Html;
use axum::routing::get;
use croquetscores_infrastructure::config::{Config, ConfigError, load_config};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_web::assets::{ASSET_REQUESTS_A_MINUTE, Assets, read_assets, register_assets};
use croquetscores_web::page_limit::limit_pages;
use croquetscores_web::reader::know_the_reader;
use cucumber::{World, given, then, when};
use jiff::SignedDuration;
use scenario_reader::{ReaderTheScenariosSet, signed_in};

const PAGE_PATH: &str = "/example-page";

// Where each scenario's asker is said to be. Two addresses are enough: one that asks too often,
// and another that has not.
const ONE_ADDRESS: Ipv4Addr = Ipv4Addr::new(10, 0, 0, 1);
const ANOTHER_ADDRESS: Ipv4Addr = Ipv4Addr::new(10, 0, 0, 2);

/// The site's own files, read from where the repository keeps them, which nothing here writes to.
static ASSETS: LazyLock<Arc<Assets>> = LazyLock::new(|| {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    Arc::new(read_assets(Path::new(folder)).expect("the site's files read"))
});

/// What the site answered, as far as these steps read it.
#[derive(Debug)]
struct Answered {
    status: StatusCode,
    headers: HeaderMap,
}

/// The application the scenario built, what was asked of it and answered, and the settings the
/// scenarios about the allowance load.
#[derive(Debug, Default, World)]
struct Limited {
    built: Option<Built<SiteEvents>>,
    /// What the scenario has asked for and been told, in order.
    answers: Vec<Answered>,
    /// How often the example page was drawn, which is what a request that reached the database
    /// would have done.
    page_drawn: Arc<AtomicUsize>,
    /// The cookies the reader sends, where they are signed in.
    cookie: Option<HeaderValue>,
    /// What the site is told, for the scenarios about the setting itself.
    settings: HashMap<String, String>,
    loaded: Option<Result<Config, ConfigError>>,
}

impl Limited {
    /// The application the scenario built.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application.
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built
            .as_mut()
            .expect("This scenario has not built the application.")
    }

    /// Asks for `path` `times` times, one after the other, from the address `from`, with the
    /// reader's cookies where they are signed in, and keeps each answer.
    ///
    /// # Panics
    ///
    /// Where the scenario has not built the application, or `path` is not one a request can be made
    /// to.
    async fn ask_for(&mut self, path: &str, times: usize, from: Ipv4Addr) {
        for _ in 0..times {
            let mut request = Request::get(path).body(Body::empty()).expect("a request");
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::new(IpAddr::V4(from), 40_000)));
            if let Some(cookie) = &self.cookie {
                request.headers_mut().insert(COOKIE, cookie.clone());
            }
            let response = self.built().ask(request).await;
            self.answers.push(Answered {
                status: response.status(),
                headers: response.headers().clone(),
            });
        }
    }

    /// What the site answered the last request with.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked for.
    fn last_answer(&self) -> &Answered {
        self.answers.last().expect("Nothing has been asked for.")
    }

    /// The settings the scenario loaded, or what they were refused with.
    ///
    /// # Panics
    ///
    /// Where the settings have not been loaded.
    fn loaded(&self) -> Result<&Config, &ConfigError> {
        self.loaded
            .as_ref()
            .expect("The settings have not been loaded.")
            .as_ref()
    }
}

// Building it ---------------------------------------------------------------------------------

/// Builds the application as the site runs it, over a database of the scenario's own.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the scenario's settings are refused, or the
/// site cannot be built from them.
#[given(expr = "the application is built with the site's own events and read models")]
async fn the_application_is_built(world: &mut Limited) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

/// The site is started again with the allowance, as a deployment is, and the example page and
/// the layers it is drawn under are mounted on it.
///
/// # Panics
///
/// Where the scenario has not built the application, where the site cannot be started again with
/// the allowance, or where the site's own files cannot be read.
#[given(expr = "the site allows {int} page requests a minute")]
async fn the_site_allows(world: &mut Limited, allowance: u32) {
    let page_drawn = Arc::clone(&world.page_drawn);
    let built = world.built();
    built
        .restart_with(&[("PAGE_REQUESTS_A_MINUTE", &allowance.to_string())])
        .await;
    let config = &built.application().config;
    let routes = Router::new().route(
        PAGE_PATH,
        get(move || async move {
            page_drawn.fetch_add(1, Ordering::SeqCst);
            Html("<p>The example page.</p>")
        }),
    );
    let routes = register_assets(
        routes,
        Arc::clone(&ASSETS),
        &config.trusted_proxies,
        ASSET_REQUESTS_A_MINUTE,
    );
    let routes = limit_pages(
        routes,
        config.page_requests_a_minute,
        Arc::clone(&built.application().clock),
        &config.trusted_proxies,
    );
    let routes = know_the_reader(routes, Arc::new(ReaderTheScenariosSet));
    built.mount(routes);
}

#[given(expr = "the reader is signed in")]
fn the_reader_is_signed_in(world: &mut Limited) {
    world.cookie = Some(signed_in(false));
}

// Asking -------------------------------------------------------------------------------------

/// Asks for the example page `times` times from one address.
///
/// # Panics
///
/// As `ask_for` does: where the scenario has not built the application.
#[when(expr = "a page is asked for {int} times from one address")]
async fn a_page_is_asked_for_times(world: &mut Limited, times: usize) {
    world.ask_for(PAGE_PATH, times, ONE_ADDRESS).await;
}

/// Asks for the example page `times` times from one address, before what the scenario is about.
///
/// # Panics
///
/// As `ask_for` does: where the scenario has not built the application.
#[given(expr = "a page was asked for {int} times from one address")]
async fn a_page_was_asked_for_times(world: &mut Limited, times: usize) {
    world.ask_for(PAGE_PATH, times, ONE_ADDRESS).await;
}

/// Asks for the example page once from the other address.
///
/// # Panics
///
/// As `ask_for` does: where the scenario has not built the application.
#[when(expr = "a page is asked for from another address")]
async fn a_page_is_asked_for_from_another_address(world: &mut Limited) {
    world.ask_for(PAGE_PATH, 1, ANOTHER_ADDRESS).await;
}

/// Asks for the example page once more from the one address.
///
/// # Panics
///
/// As `ask_for` does: where the scenario has not built the application.
#[when(expr = "a page is asked for from the same address")]
async fn a_page_is_asked_for_from_the_same_address(world: &mut Limited) {
    world.ask_for(PAGE_PATH, 1, ONE_ADDRESS).await;
}

/// Asks for the site's style sheet `times` times from one address.
///
/// # Panics
///
/// Where the site's own files cannot be read or have no style sheet `site.css`, or where the
/// scenario has not built the application.
#[when(expr = "a style sheet is asked for {int} times from one address")]
async fn a_style_sheet_is_asked_for(world: &mut Limited, times: usize) {
    let style_sheet = ASSETS.url("site.css");
    world.ask_for(&style_sheet, times, ONE_ADDRESS).await;
}

/// Moves the server's clock on a minute.
///
/// # Panics
///
/// Where the scenario has not built the application, or the server's clock cannot be moved on a
/// minute, as `ScenarioClock::move_on` says.
#[when(expr = "a minute has passed")]
fn a_minute_has_passed(world: &mut Limited) {
    world.built().clock().move_on(SignedDuration::from_secs(60));
}

// What was answered ---------------------------------------------------------------------------

/// Checks something was asked for, and every request was answered.
///
/// # Panics
///
/// Where nothing has been asked for, or a request was not answered.
#[then(expr = "every one is answered")]
fn every_one_is_answered(world: &mut Limited) {
    assert!(!world.answers.is_empty(), "Nothing has been asked for.");
    for (index, answer) in world.answers.iter().enumerate() {
        assert_eq!(
            answer.status,
            StatusCode::OK,
            "Request {} was not answered.",
            index + 1
        );
    }
}

/// Checks the last request was answered.
///
/// # Panics
///
/// Where nothing has been asked for, or the last request was not answered.
#[then(expr = "it is answered")]
fn it_is_answered(world: &mut Limited) {
    assert_eq!(world.last_answer().status, StatusCode::OK);
}

/// Checks the fourth request was refused as asking too often.
///
/// # Panics
///
/// Where fewer than four requests were made, or the fourth was not refused as asking too often.
#[then(expr = "the fourth is refused as asking too often")]
fn the_fourth_is_refused(world: &mut Limited) {
    let fourth = world.answers.get(3).expect("Only three were asked for.");
    assert_eq!(fourth.status, StatusCode::TOO_MANY_REQUESTS);
}

/// Checks the first request refused as asking too often says how many seconds to wait before asking
/// again.
///
/// # Panics
///
/// Where nothing was refused as asking too often, or the refusal says nothing of how long to wait,
/// or says it as something other than a whole number of seconds.
#[then(expr = "the refusal says how long to wait before asking again")]
fn the_refusal_says_how_long_to_wait(world: &mut Limited) {
    let refused = world
        .answers
        .iter()
        .find(|answer| answer.status == StatusCode::TOO_MANY_REQUESTS)
        .expect("Nothing was refused.");
    let wait = refused
        .headers
        .get(RETRY_AFTER)
        .expect("The refusal says nothing of how long to wait.")
        .to_str()
        .expect("text");
    assert!(
        !wait.is_empty() && wait.bytes().all(|byte| byte.is_ascii_digit()),
        "The refusal says to wait {wait:?}, which is no number of seconds."
    );
}

/// Checks the example page was drawn for the three requests let through, and not for the one
/// refused.
///
/// # Panics
///
/// Where the example page was drawn other than three times.
#[then(expr = "no connection is taken for it")]
fn no_connection_is_taken_for_it(world: &mut Limited) {
    // The example page takes no connection of its own, so it is how often it was drawn that says
    // whether one would have been: for the three that were let through and not for the one that
    // was not.
    assert_eq!(world.page_drawn.load(Ordering::SeqCst), 3);
}

// The setting ---------------------------------------------------------------------------------

/// Among everything the loader insists on before it will answer at all. None of the rest is
/// reached: nothing here opens a database, serves a page or sends an email.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the administrator's email address is {string}")]
fn the_administrators_email_address_is(world: &mut Limited, address: String) {
    world.settings = [
        ("DATABASE_URL", "postgres://nobody@localhost:5432/nothing"),
        ("SESSION_COOKIE_SECRET", "not a secret"),
        ("TOKEN_SIGNING_KEY", "not a key"),
        ("ACCOUNT_ENCRYPTION_KEY", "not a key"),
        ("ACCOUNT_EMAIL_ADDRESS_HASH_KEY", "not a key"),
        ("ADMINISTRATOR_EMAIL_ADDRESS", &address),
        ("ADMINISTRATOR_EMAIL_FROM_NAME", "The administrator"),
    ]
    .into_iter()
    .map(|(key, written)| (key.to_owned(), written.to_owned()))
    .collect();
}

#[given(expr = "page requests are allowed {string} a minute in the environment")]
fn page_requests_are_allowed_in_the_environment(world: &mut Limited, allowance: String) {
    world
        .settings
        .insert("PAGE_REQUESTS_A_MINUTE".to_owned(), allowance);
}

#[when(expr = "the settings are loaded")]
fn the_settings_are_loaded(world: &mut Limited) {
    world.loaded = Some(load_config(&world.settings));
}

/// Checks the settings loaded allow `allowance` page requests a minute.
///
/// # Panics
///
/// Where the settings have not been loaded, or were refused, or allow another number.
#[then(expr = "page requests are allowed {int} a minute")]
fn page_requests_are_allowed(world: &mut Limited, allowance: u32) {
    let config = world
        .loaded()
        .unwrap_or_else(|refusal| panic!("The settings were refused: {refusal}"));
    assert_eq!(config.page_requests_a_minute, allowance);
}

/// Checks the settings loaded were refused.
///
/// # Panics
///
/// Where the settings have not been loaded, or were accepted.
#[then(expr = "they are refused")]
fn they_are_refused(world: &mut Limited) {
    assert!(world.loaded().is_err(), "The settings were accepted.");
}

/// Checks the settings loaded were refused, naming the setting `key`.
///
/// # Panics
///
/// Where the settings have not been loaded, or were accepted, or the refusal does not name `key`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal names the setting {string}")]
fn the_refusal_names_the_setting(world: &mut Limited, key: String) {
    let Err(refusal) = world.loaded() else {
        panic!("The settings were accepted.");
    };
    assert!(
        refusal.to_string().contains(&key),
        "The refusal does not name {key}: {refusal}"
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Limited::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(built) = world.and_then(|world| world.built.take()) {
                    built.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/web-units/page_rate_limit.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
