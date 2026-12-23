//! The steps of `assets.feature`, carried out against the serving of the files in
//! `src/crates/web/src/serving/assets.rs`. Not a harness of cargo's: cucumber reads the feature and
//! calls these, and there are no tests besides (`AI.md` section 1).
use crate::scenario_folders;

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::header::{CACHE_CONTROL, RETRY_AFTER};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::response::Html;
use axum::routing::get;
use croquetscores_web::serving::assets::{read_assets, register_assets};
use cucumber::{World, given, then, when};
use scenario_folders::an_empty_folder_of_its_own;
use tower::ServiceExt;

// The address a reader asks from where a scenario does not say, and the one another reader
// asks from.
const A_READER: &str = "192.0.2.1";
const ANOTHER_READER: &str = "192.0.2.2";

/// What answers a scenario: the router it built, the address a reader is asking from, and what
/// the last request was answered with.
#[derive(Debug, Default, World)]
struct Served {
    limit: u32,
    proxy: Option<String>,
    page: bool,
    /// Built when the first request is made, so that what the scenario has said of the site, its
    /// proxy and its page, is all said before it is.
    router: Option<Router>,
    /// The folder of the scenario's files, removed after it.
    folder: Option<PathBuf>,
    reader: String,
    answer: Option<Answer>,
}

/// What the last request was answered with.
#[derive(Debug)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Served {
    // The files are real ones, read as the site reads its own, since what the route does is read
    // one. There is one, and it is asked for by its name without a code, which serves it as
    // well: the limit does not depend on which name a file is asked for by.
    /// The router the scenario built, built when it is first asked for.
    ///
    /// # Panics
    ///
    /// Where the scenario's folder cannot be made, or its file cannot be written or read, or the
    /// proxy the site was told of is neither an address nor a range, as `register_assets` says.
    fn router(&mut self) -> Router {
        if let Some(router) = &self.router {
            return router.clone();
        }
        let folder = an_empty_folder_of_its_own("assets");
        std::fs::write(folder.join("a-file.txt"), "a file").expect("a file written");
        let assets = read_assets(&folder).expect("the files read");
        self.folder = Some(folder);

        let mut router = Router::new();
        if self.page {
            router = router.route("/a-page", get(|| async { Html("<p>a page</p>") }));
        }
        let trusted: Vec<String> = self.proxy.iter().cloned().collect();
        let router = register_assets(router, Arc::new(assets), &trusted, self.limit);
        self.router = Some(router.clone());
        router
    }

    /// Requests from `connection`, with what each forwarded where it did. The connection's
    /// address is put on the request as the server that listens for the site puts it, since the
    /// router is asked in process and no connection is made.
    ///
    /// # Panics
    ///
    /// Where:
    ///
    /// - the scenario's files cannot be written or read, or the proxy the site was told of is
    ///   neither an address nor a range, as `router` says;
    /// - the connection's address is not an IP address, as the reader's is not until the site's
    ///   files have been limited;
    /// - `address` cannot be asked for;
    /// - or the answer cannot be read.
    async fn ask(
        &mut self,
        address: &str,
        times: usize,
        connection: Option<&str>,
        forwarded: impl Fn(usize) -> Option<String>,
    ) {
        let router = self.router();
        let connection: IpAddr = connection
            .unwrap_or(&self.reader)
            .parse()
            .expect("an IP address");
        for asked in 0..times {
            let mut request = Request::get(address);
            if let Some(forwarded) = forwarded(asked) {
                request = request.header("x-forwarded-for", forwarded);
            }
            let mut request = request
                .body(Body::empty())
                .expect("The request could not be made.");
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::new(connection, 40_000)));
            let answer = router
                .clone()
                .oneshot(request)
                .await
                .expect("A router does not fail to answer.");
            let status = answer.status();
            let headers = answer.headers().clone();
            let body = to_bytes(answer.into_body(), usize::MAX)
                .await
                .expect("the body of the answer");
            self.answer = Some(Answer {
                status,
                headers,
                body: String::from_utf8_lossy(&body).into_owned(),
            });
        }
    }

    /// Asks for the scenario's file `times` times, from the reader's address.
    ///
    /// # Panics
    ///
    /// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
    /// was told of is neither an address nor a range, or the site's files have not been limited,
    /// which is what gives the reader an address.
    async fn ask_for_a_file(&mut self, times: usize) {
        self.ask("/assets/a-file.txt", times, None, |_| None).await;
    }

    /// Through the proxy: the connection is the proxy's, and the reader's address is what the
    /// proxy wrote.
    ///
    /// # Panics
    ///
    /// Where the site has not been told of a proxy, or as `ask` does: where the scenario's files
    /// cannot be written or read, or the proxy is neither an address nor a range.
    async fn ask_through_the_proxy(&mut self, reader: &str, times: usize) {
        let proxy = self
            .proxy
            .clone()
            .expect("The site has not been told of a proxy.");
        self.ask("/assets/a-file.txt", times, Some(&proxy), |_| {
            Some(reader.to_owned())
        })
        .await;
    }

    /// What the last request was answered with.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked for.
    fn answer(&self) -> &Answer {
        self.answer.as_ref().expect("Nothing has been asked for.")
    }

    /// The header `name` of the last answer, as text.
    ///
    /// # Panics
    ///
    /// Where the answer has no such header, or it is not text, or nothing has been asked for.
    fn header(&self, name: &axum::http::HeaderName) -> &str {
        self.answer()
            .headers
            .get(name)
            .unwrap_or_else(|| panic!("The answer has no {name} header."))
            .to_str()
            .expect("The header is not text.")
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        if let Some(folder) = &self.folder {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

// The site ------------------------------------------------------------------

#[given(expr = "the site's files are limited to {int} requests a minute from one address")]
fn the_sites_files_are_limited_to(world: &mut Served, limit: u32) {
    world.limit = limit;
    A_READER.clone_into(&mut world.reader);
}

#[given(expr = "a page beside the files")]
fn a_page_beside_the_files(world: &mut Served) {
    world.page = true;
}

#[given(expr = "the site is told its proxy is at {string}")]
fn the_site_is_told_its_proxy_is_at(world: &mut Served, address: String) {
    world.proxy = Some(address);
}

// Asking ----------------------------------------------------------------------

/// Asks for the scenario's file `times` times.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range, or the site's files have not been limited,
/// which is what gives the reader an address.
#[when(expr = "a reader asks for a file {int} times")]
async fn a_reader_asks_for_a_file_times(world: &mut Served, times: usize) {
    world.ask_for_a_file(times).await;
}

/// Asks for the scenario's file `times` times, before what the scenario is about.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range, or the site's files have not been limited,
/// which is what gives the reader an address.
#[given(expr = "a reader has asked for a file {int} times")]
async fn a_reader_has_asked_for_a_file_times(world: &mut Served, times: usize) {
    world.ask_for_a_file(times).await;
}

/// Asks for the scenario's file once, from another reader's address.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range.
#[when(expr = "another reader asks for a file")]
async fn another_reader_asks_for_a_file(world: &mut Served) {
    ANOTHER_READER.clone_into(&mut world.reader);
    world.ask_for_a_file(1).await;
}

/// Asks for the scenario's file `times` times from `reader`, with nothing in front of the site,
/// before what the scenario is about.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or `reader` is not an IP
/// address.
#[given(expr = "a reader at {string} has asked for a file {int} times")]
async fn a_reader_at_has_asked_for_a_file_times(world: &mut Served, reader: String, times: usize) {
    world.reader = reader;
    world.ask_for_a_file(times).await;
}

/// Asks for the scenario's file once from `reader`, with nothing in front of the site.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or `reader` is not an IP
/// address.
#[when(expr = "a reader at {string} asks for a file")]
async fn a_reader_at_asks_for_a_file(world: &mut Served, reader: String) {
    world.reader = reader;
    world.ask_for_a_file(1).await;
}

/// Asks `times` times for a file the site does not have.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range, or the site's files have not been limited,
/// which is what gives the reader an address.
#[when(expr = "a reader asks for a file that is not there {int} times")]
async fn a_reader_asks_for_a_file_that_is_not_there(world: &mut Served, times: usize) {
    world
        .ask("/assets/no-such-file.txt", times, None, |_| None)
        .await;
}

/// Asks `times` times for the page beside the files.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range, or the site's files have not been limited,
/// which is what gives the reader an address.
#[when(expr = "a reader asks for the page {int} times")]
async fn a_reader_asks_for_the_page_times(world: &mut Served, times: usize) {
    world.ask("/a-page", times, None, |_| None).await;
}

/// Asks once more for the page beside the files, from the same reader.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range, or the site's files have not been limited,
/// which is what gives the reader an address.
#[when(expr = "the same reader asks for the page")]
async fn the_same_reader_asks_for_the_page(world: &mut Served) {
    world.ask("/a-page", 1, None, |_| None).await;
}

/// Asks for the scenario's file `times` times through the proxy, which says it is for `reader`.
///
/// # Panics
///
/// As `ask_through_the_proxy` does: where the site has not been told of a proxy, or the
/// scenario's files cannot be written or read, or the proxy is neither an address nor a range.
#[when(expr = "a reader at {string} asks for a file {int} times through the proxy")]
async fn a_reader_at_asks_through_the_proxy(world: &mut Served, reader: String, times: usize) {
    world.ask_through_the_proxy(&reader, times).await;
}

/// Asks for the scenario's file `times` times through the proxy, which says it is for `reader`,
/// before what the scenario is about.
///
/// # Panics
///
/// As `ask_through_the_proxy` does: where the site has not been told of a proxy, or the
/// scenario's files cannot be written or read, or the proxy is neither an address nor a range.
#[given(expr = "a reader at {string} has asked for a file {int} times through the proxy")]
async fn a_reader_at_has_asked_through_the_proxy(world: &mut Served, reader: String, times: usize) {
    world.ask_through_the_proxy(&reader, times).await;
}

/// Asks for the scenario's file once through the proxy, which says it is for `reader`.
///
/// # Panics
///
/// As `ask_through_the_proxy` does: where the site has not been told of a proxy, or the
/// scenario's files cannot be written or read, or the proxy is neither an address nor a range.
#[when(expr = "a reader at {string} asks for a file through the proxy")]
async fn a_reader_at_asks_once_through_the_proxy(world: &mut Served, reader: String) {
    world.ask_through_the_proxy(&reader, 1).await;
}

/// From an address that is not the proxy's, naming a different reader each time, so that were
/// what it wrote believed, every request would be the first from its address.
///
/// # Panics
///
/// As `ask` does: where the scenario's files cannot be written or read, or the proxy the site
/// was told of is neither an address nor a range.
#[when(
    expr = "something that is not the proxy asks for a file {int} times, naming another address each time"
)]
async fn something_that_is_not_the_proxy_asks(world: &mut Served, times: usize) {
    world
        .ask("/assets/a-file.txt", times, Some("198.51.100.7"), |nth| {
            Some(format!("192.0.2.{}", 100 + nth))
        })
        .await;
}

// The answers -------------------------------------------------------------------

/// Checks that the last answer is the scenario's file.
///
/// # Panics
///
/// Where the last answer is not the file, or nothing has been asked for.
#[then(expr = "the last answer is the file")]
fn the_last_answer_is_the_file(world: &mut Served) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, "a file");
}

/// Checks that the last answer is the page beside the files.
///
/// # Panics
///
/// Where the last answer is not the page, or nothing has been asked for.
#[then(expr = "the last answer is the page")]
fn the_last_answer_is_the_page(world: &mut Served) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, "<p>a page</p>");
}

/// Checks that the last answer tells the reader to wait, having asked too often.
///
/// # Panics
///
/// Where the answer's status is not 429, too many requests, or nothing has been asked for.
#[then(expr = "the last answer is to wait")]
fn the_last_answer_is_to_wait(world: &mut Served) {
    assert_eq!(world.answer().status, StatusCode::TOO_MANY_REQUESTS);
}

/// Checks that the last answer tells a cache not to keep it.
///
/// # Panics
///
/// Where the answer may be kept, or has no `Cache-Control` header, or nothing has been asked for.
#[then(expr = "the answer is not to be kept by a cache")]
fn the_answer_is_not_to_be_kept_by_a_cache(world: &mut Served) {
    let kept = world.header(&CACHE_CONTROL);
    assert!(kept.contains("no-store"), "The answer may be kept: {kept}");
}

/// Checks that the last answer says how long to wait, and that it is up to a minute.
///
/// # Panics
///
/// Where the answer has no `Retry-After` header, or it is not a number of seconds from 1 to 60,
/// or nothing has been asked for.
#[then(expr = "the answer says how long to wait")]
fn the_answer_says_how_long_to_wait(world: &mut Served) {
    let wait: u64 = world
        .header(&RETRY_AFTER)
        .parse()
        .expect("a number of seconds");
    assert!((1..=60).contains(&wait), "Told to wait {wait} seconds.");
}

/// What the runner carries out of these steps: `assets.feature`, on a runtime of its own.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/web-units/serving/assets.feature",
        |features, filter| {
            // On a runtime of tokio's, which what reads a file is: the router is the one the site
            // serves, and it reads its files as the site does. Run to the end and say what
            // happened, and fail when a step has no definition, since a scenario that quietly did
            // nothing would read as one that passed.
            let writer = tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("a runtime")
                .block_on(
                    Served::cucumber()
                        .with_default_cli()
                        .fail_on_skipped()
                        .filter_run(features, filter),
                );
            !cucumber::writer::Stats::execution_has_failed(&writer)
        },
    )
}
