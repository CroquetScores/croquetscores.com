//! The steps of `sitemap.feature`, carried out against the application as the composition root
//! builds it (`rust/crates/web/src/server.rs`), over Postgres, with the sitemap mounted on it and
//! asked in process. Not a harness of cargo's: cucumber reads the feature and calls these, and
//! there are no tests besides (`AI.md` section 1).
//!
//! The composition root does not yet place requests on a website, since that needs the proxies the
//! site believes and the address a connection came in on, which wait for whatever first serves the
//! site from a socket. So the placing is laid over the sitemap here, believing no proxy, and each
//! request is asked by its Host header, as a reader who reached the site directly sends it.
#![warn(clippy::pedantic)]
// Shared by every feature that builds the application, and this one asks only part of it.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// Included under a name the steps beneath never use themselves, as server.steps.rs does, since the
// check that nothing beneath names the web tier (layers.feature) counts every module a runner of
// the web tier's has as the web tier's, wherever its file is.
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
// The clock the application is built with, which the sitemap does not read.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use std::sync::Arc;

use application::Built;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{CONTENT_TYPE, HOST};
use croquetscores_application::failure::Failure;
use croquetscores_application::operations::tournaments::addresses_of_website::AddressesOfWebsiteHandler;
use croquetscores_application::operations::tournaments::tournaments_of_website::{
    TournamentChanged, TournamentFingerprint, TournamentOfWebsite, TournamentsByWebsite,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::value_objects::sport::Sport;
use croquetscores_domain::tournaments::value_objects::tournament_filter::TournamentFilter;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_web::site::place_requests;
use croquetscores_web::sitemap::register_sitemap;
use cucumber::{World, given, then, when};

/// The tournaments' addresses the sitemap is made from, made up rather than kept, so that there is
/// no need for fifty thousand tournaments in a database. Only where each is found is asked of them;
/// anything else is a question the sitemap does not ask, and fails rather than answering nothing.
struct MadeUp(Vec<String>);

fn not_asked() -> Failure {
    "The sitemap asks only where each tournament is found.".into()
}

#[async_trait]
impl TournamentsByWebsite for MadeUp {
    async fn with_sports(&self) -> Result<Vec<TournamentOfWebsite>, Failure> {
        Err(not_asked())
    }

    async fn played_since(
        &self,
        _website: Website,
        _since: ReadOnlyDate,
        _filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        Err(not_asked())
    }

    async fn starting_between(
        &self,
        _website: Website,
        _first: &str,
        _last: &str,
        _filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        Err(not_asked())
    }

    async fn starting_between_with_change(
        &self,
        _website: Website,
        _first: &str,
        _last: &str,
        _filter: &TournamentFilter,
    ) -> Result<Vec<TournamentChanged>, Failure> {
        Err(not_asked())
    }

    async fn underway_or_starting_between(
        &self,
        _website: Website,
        _first: &str,
        _last: &str,
        _started_from: &str,
        _filter: &TournamentFilter,
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        Err(not_asked())
    }

    async fn at_addresses(
        &self,
        _website: Website,
        _addresses: &[String],
    ) -> Result<Vec<TournamentOfWebsite>, Failure> {
        Err(not_asked())
    }

    async fn addresses_of(&self, _website: Website) -> Result<Vec<String>, Failure> {
        Ok(self.0.clone())
    }

    async fn names_of(&self, _website: Website) -> Result<Vec<String>, Failure> {
        Err(not_asked())
    }

    async fn years_of(
        &self,
        _website: Website,
        _sport: Option<Sport>,
    ) -> Result<Vec<i32>, Failure> {
        Err(not_asked())
    }

    async fn fingerprints_of(
        &self,
        _website: Website,
    ) -> Result<Vec<TournamentFingerprint>, Failure> {
        Err(not_asked())
    }
}

/// What the site answered, as far as these steps read it.
#[derive(Debug)]
struct Answered {
    content_type: String,
    body: String,
}

/// The website a scenario makes, what it is told of search engines, and what it answered.
#[derive(Debug, Default, World)]
struct Sitemaps {
    /// What the site is told of search engines, as the setting is written.
    search_engines: Option<&'static str>,
    built: Option<Built>,
    answered: Option<Answered>,
}

impl Sitemaps {
    /// What the site answered.
    ///
    /// # Panics
    ///
    /// Where the scenario has asked for nothing.
    fn answered(&self) -> &Answered {
        self.answered.as_ref().expect("Nothing has been asked for.")
    }

    /// Every address the answer locates, an index's sitemaps and a sitemap's pages alike, each
    /// read back as it was before it was escaped.
    ///
    /// # Panics
    ///
    /// As `Sitemaps::answered` does: where the scenario has asked for nothing.
    fn located(&self) -> Vec<String> {
        self.answered()
            .body
            .split("<loc>")
            .skip(1)
            .filter_map(|after| after.split_once("</loc>"))
            .map(|(address, _)| {
                address
                    .replace("&quot;", "\"")
                    .replace("&#39;", "'")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&")
            })
            .collect()
    }
}

/// Tells the site, before it is built, that search engines are welcome.
///
/// # Panics
///
/// Where the website has already been made, since the site would not then read the setting.
#[given(expr = "the site is told search engines are welcome")]
fn the_site_is_told_search_engines_are_welcome(world: &mut Sitemaps) {
    // The setting is read when the site is built, so one told after would be quietly ignored.
    assert!(
        world.built.is_none(),
        "The site is told of search engines before there is a website to ask."
    );
    world.search_engines = Some("true");
}

// The pages are the home page, a year and a sport in it, and tournaments to make up the rest.
/// Builds the application with the sitemap mounted on it, over made-up tournaments enough for
/// `pages` pages to be listed.
///
/// # Panics
///
/// Where the scenario's database cannot be made, as `ScenarioDatabase::create` says, the
/// application cannot be built over it, or the query of a website's addresses already has a
/// handler.
#[given(expr = "a website with {int} pages to list")]
async fn a_website_with_pages_to_list(world: &mut Sitemaps, pages: usize) {
    let tournaments = pages.saturating_sub(3);
    let addresses = (1..=tournaments)
        .map(|at| format!("2026/ac/tournament-{at}"))
        .collect();
    let setting = world.search_engines.unwrap_or("false");
    let mut built = Built::stand_up_with(&[("SEARCH_ENGINES_WELCOME", setting)]).await;
    built
        .registering()
        .handle_query(AddressesOfWebsiteHandler::new(Arc::new(MadeUp(addresses))))
        .expect("The handler could not be registered.");
    let welcome = built.application().config.search_engines_welcome;
    built.mount(place_requests(
        register_sitemap(Router::new(), welcome),
        &[],
    ));
    world.built = Some(built);
}

/// Asks the site for `path` as `host`, and keeps what it answered.
///
/// # Panics
///
/// Where the scenario has made no website, the request cannot be made with the host `host`, the
/// site's own files cannot be read, or the answer is not text.
async fn ask(world: &mut Sitemaps, path: &str, host: &str) {
    let built = world.built.as_mut().expect("There is no website to ask.");
    let request = Request::builder()
        .uri(path)
        .header(HOST, host)
        .body(Body::empty())
        .expect("The request could not be made.");
    let response = built.ask(request).await;
    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("The answer could not be read.");
    world.answered = Some(Answered {
        content_type,
        body: String::from_utf8(body.to_vec()).expect("The answer is not text."),
    });
}

/// Asks for the sitemap at `host`.
///
/// # Panics
///
/// As `ask` does: where the scenario has made no website, the request cannot be made with the
/// host `host`, the site's own files cannot be read, or the answer is not text.
#[when(expr = "the sitemap is asked for at {string}")]
async fn the_sitemap_is_asked_for_at(world: &mut Sitemaps, host: String) {
    ask(world, "/sitemap.xml", &host).await;
}

/// Asks for the sitemap called `name` at `host`.
///
/// # Panics
///
/// As `ask` does: where the scenario has made no website, the request cannot be made for `name` at
/// `host`, the site's own files cannot be read, or the answer is not text.
#[when(expr = "the sitemap {string} is asked for at {string}")]
async fn the_sitemap_named_is_asked_for_at(world: &mut Sitemaps, name: String, host: String) {
    ask(world, &format!("/{name}"), &host).await;
}

/// Checks that the answer is a sitemap in XML.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer is not XML or not a sitemap.
#[then(expr = "it is an XML sitemap")]
fn it_is_an_xml_sitemap(world: &mut Sitemaps) {
    let answered = world.answered();
    assert!(
        answered.content_type.contains("xml"),
        "It is {}.",
        answered.content_type
    );
    assert!(answered.body.contains("<urlset"), "It is not a sitemap.");
}

/// Checks that the answer is an index of sitemaps.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer is not an index of sitemaps.
#[then(expr = "it is an XML sitemap index")]
fn it_is_an_xml_sitemap_index(world: &mut Sitemaps) {
    assert!(
        world.answered().body.contains("<sitemapindex"),
        "It is not an index."
    );
}

/// Checks that the answer locates `count` addresses.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer does not locate `count` addresses.
#[then(regex = r"^it lists (\d+) pages?$")]
fn it_lists_pages(world: &mut Sitemaps, count: usize) {
    assert_eq!(world.located().len(), count);
}

/// Checks that the answer locates the sitemap at `address`.
///
/// # Panics
///
/// Where the scenario has asked for nothing, or the answer does not locate `address`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it names the sitemap {string}")]
fn it_names_the_sitemap(world: &mut Sitemaps, address: String) {
    assert!(
        world.located().contains(&address),
        "{address} is not named."
    );
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = Sitemaps::cucumber()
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
            "/../../../specs/rust/web-units/sitemap.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
