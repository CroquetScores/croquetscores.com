//! What a scenario that opens a page in a browser stands on (SETUP.md section 8.2): a site served
//! on a real socket for the browser to reach, one browser for the whole run, and a context of its
//! own for each scenario, in which scripting is switched off, since the public pages are required
//! to work without it. The harness of the TypeScript specs is `specs/web-units/support/browser.ts`;
//! this is what of it the Rust steps have needed so far.
//!
//! The browser is driven by `playwright-rs`, which runs Playwright's own driver, so a step written
//! for the TypeScript specs is written here with the same locators and the same waiting. Each
//! feature's runner includes this, serves its site with `serve`, and names its world `Browsing`.
//! A step every browser feature says, such as the width of the viewport, is here, so that a
//! feature's own steps are only what is its own.
//!
//! Nothing here is started until a scenario asks for it: the site is started by the runner of a
//! feature that has one, and the browser by the first scenario, so a run that wants neither pays
//! for neither.
use std::net::SocketAddr;
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};

use axum::Router;
use cucumber::{World, given};
use playwright_rs::protocol::{BrowserContextOptions, ColorScheme, EmulateMediaOptions, Viewport};
use playwright_rs::server::driver::get_driver_executable;
use playwright_rs::{Browser, BrowserContext, Page, Playwright, Request};
use tokio::net::TcpListener;
use tokio::sync::OnceCell;

/// Where the site the scenarios open is served, set once by the runner before any scenario runs.
static SITE: OnceLock<String> = OnceLock::new();

/// Serves `site` on a port the machine chooses, on this machine's own address, and has every
/// scenario's browser open it there. A fixed port would collide with a development server, or
/// with another feature's site run beside this one.
///
/// Served with the address of each connection, which what serves the site's files counts its
/// readers by (`assets.rs`). Served until the run ends, which is when the process does.
///
/// # Panics
///
/// As `serve_apart` does: where this machine gives no port to serve the site on; or where the
/// runner has already served a site for every scenario's browser to open.
pub async fn serve(site: Router) {
    let address = serve_apart(site).await;
    SITE.set(address).expect("the site is served once");
}

/// Serves `site` as [`serve`] does, and answers where, with no slash after, without having every
/// scenario's browser open it there: for a feature whose scenarios each serve a site of their
/// own, over a database of their own, and open it with [`Browsing::opened_on`].
///
/// # Panics
///
/// Where this machine gives no port to serve the site on.
pub async fn serve_apart(site: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port to serve the site on");
    let address = listener
        .local_addr()
        .expect("the address the site is served on");
    tokio::spawn(async move {
        axum::serve(
            listener,
            site.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .expect("the site served");
    });
    format!("http://{address}")
}

/// The browser every scenario opens a context of its own in, with the driver that runs it, which
/// has to be kept for as long as the browser is, and shut down by `stop` once the run is over.
struct Started {
    playwright: Playwright,
    browser: Browser,
}

static STARTED: OnceCell<Started> = OnceCell::const_new();

// The driver playwright-rs finds, which is the one its build put in the cache unless something
// earlier in the order it looks in stands in front of it, such as a directory named by
// PLAYWRIGHT_DRIVER_PATH, or a Playwright installed globally by npm, which it falls back to where
// its cache is empty. A driver of another version would drive a browser of another revision from
// the one installed for this one, or none at all, and the scenarios would fail, or pass, for
// reasons nowhere in them; so the run stops before a browser is launched unless the driver found
// says it is the version the crate was built for.
/// Checks that the Playwright driver found is the version `playwright-rs` was built for.
///
/// # Panics
///
/// Where no driver is found, where the driver found will not run or fails when asked its version,
/// or where its version is not the one `playwright-rs` was built for.
fn the_driver_is_the_crates() {
    let (node, cli) = get_driver_executable().unwrap_or_else(|failure| {
        panic!(
            "No Playwright driver was found ({failure}). SETUP.md section 8.2 says how to install \
             the one playwright-rs {} wants.",
            playwright_rs::PLAYWRIGHT_VERSION
        )
    });
    let output = Command::new(&node)
        .arg(&cli)
        .arg("--version")
        .output()
        .unwrap_or_else(|failure| {
            panic!("The driver at {} would not run: {failure}", cli.display())
        });
    assert!(
        output.status.success(),
        "The driver at {} failed when asked its version: {}",
        cli.display(),
        String::from_utf8_lossy(&output.stderr).trim(),
    );
    let said = String::from_utf8_lossy(&output.stdout);
    let version = said.trim().trim_start_matches("Version ").trim();
    assert_eq!(
        version,
        playwright_rs::PLAYWRIGHT_VERSION,
        "The Playwright driver at {} is version {version}, and playwright-rs was built for {}. \
         SETUP.md section 8.2 says how to install the one it wants.",
        cli.display(),
        playwright_rs::PLAYWRIGHT_VERSION,
    );
}

/// The browser every scenario opens a context in, started the first time a scenario asks for it.
///
/// # Panics
///
/// As `the_driver_is_the_crates` does: where the driver found is missing, will not run, or is not
/// the version `playwright-rs` was built for; or where Playwright's driver does not start or
/// Chromium does not launch.
async fn browser() -> &'static Browser {
    let started = STARTED
        .get_or_init(|| async {
            // Asked on a thread of its own, since it waits on Node starting, and the scenarios
            // waiting on the browser beside this one are run on the threads it would hold up.
            tokio::task::spawn_blocking(the_driver_is_the_crates)
                .await
                .unwrap_or_else(|panicked| std::panic::resume_unwind(panicked.into_panic()));
            let playwright = Playwright::launch()
                .await
                .expect("Playwright's driver started");
            // The browser is installed by hand, once, as the TypeScript specs' is with
            // `npx playwright install chromium`, so a run without it says where to look.
            let browser = playwright
                .chromium()
                .launch()
                .await
                .unwrap_or_else(|failure| {
                    panic!(
                        "Chromium did not launch ({failure}). SETUP.md section 8.2 says how to \
                     install the revision Playwright {} drives.",
                        playwright_rs::PLAYWRIGHT_VERSION
                    )
                });
            Started {
                playwright,
                browser,
            }
        })
        .await;
    &started.browser
}

/// Closes the browser and shuts its driver down, where a scenario started them, for a feature's
/// runner to call once its scenarios are over, whether they passed or not. They are kept in a
/// static, which is never dropped, and on Windows a driver that is not shut down leaves Tokio
/// waiting on the driver's pipes when `main` returns, so the run passes and never ends.
pub async fn stop() {
    if let Some(started) = STARTED.get() {
        // A browser or driver that will not close is no reason to fail a run that has finished.
        let _ = started.browser.close().await;
        let _ = started.playwright.shutdown().await;
    }
}

/// How the page last arrived at the page it shows, for a step that asks with what status: by a
/// navigation, which is answered by the time anything asks, or by an answer a step asked for itself
/// and put in front of the browser.
enum Arrival {
    Nowhere,
    // Boxed, since a request is large and the other two are next to nothing.
    Navigated(Box<Request>),
    Answered(u16),
}

/// A scenario in a browser: a context of its own, with scripting switched off, and a page in it.
#[derive(World)]
#[world(init = Self::opened)]
pub struct Browsing {
    /// The scenario's own context, which nothing of any other scenario's is kept in.
    pub context: BrowserContext,
    /// The page the scenario opens and reads.
    pub page: Page,
    /// Where the scenarios' site is served, with no slash after.
    pub site: String,
    arrival: Arc<Mutex<Arrival>>,
}

impl std::fmt::Debug for Browsing {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Browsing")
            .field("site", &self.site)
            .finish_non_exhaustive()
    }
}

impl Browsing {
    /// A scenario in a browser that opens the site the runner served.
    ///
    /// # Panics
    ///
    /// Where the runner has served no site, or as `opened_on` does: where the browser cannot be
    /// started or will not open a context and a page for the scenario.
    async fn opened() -> Self {
        let site = SITE
            .get()
            .expect("The runner serves the site before any scenario runs.")
            .clone();
        Self::opened_on(site).await
    }

    /// A scenario in a browser that opens the site served at `site`, with no slash after, in place
    /// of the one the runner served.
    ///
    /// # Panics
    ///
    /// Where the browser cannot be started, as `browser` says, or where it will not open a context
    /// and a page for the scenario, or watch the page's navigations.
    pub async fn opened_on(site: String) -> Self {
        let context = browser()
            .await
            .new_context_with_options(
                BrowserContextOptions::builder()
                    .javascript_enabled(false)
                    .build(),
            )
            .await
            .expect("a context of the scenario's own");
        let page = context.new_page().await.expect("a page");
        // The status a page arrived with is not on the page, so the navigation it arrived by is
        // watched for, and only the page's own: a frame inside it is not where the reader is.
        let arrival = Arc::new(Mutex::new(Arrival::Nowhere));
        let watched = Arc::clone(&arrival);
        page.on_request(move |request| {
            let watched = Arc::clone(&watched);
            async move {
                let of_the_page = request
                    .frame()
                    .is_some_and(|frame| frame.parent_frame().is_none());
                if request.is_navigation_request() && of_the_page {
                    *watched.lock().expect("the arrival") = Arrival::Navigated(Box::new(request));
                }
                Ok(())
            }
        })
        .await
        .expect("the navigations watched");
        Self {
            context,
            page,
            site,
            arrival,
        }
    }

    /// Opens `path` on the scenarios' site.
    ///
    /// # Panics
    ///
    /// Where `path` could not be opened.
    pub async fn open(&self, path: &str) {
        self.page
            .goto(&format!("{}{path}", self.site), None)
            .await
            .unwrap_or_else(|failure| panic!("{path} could not be opened: {failure}"));
    }

    /// The status of the answer the page last arrived at, where it arrived at one.
    ///
    /// # Panics
    ///
    /// Where something panicked while it was saying how the page arrived.
    pub async fn arrived_with(&self) -> Option<u16> {
        let navigated = match &*self.arrival.lock().expect("the arrival") {
            Arrival::Nowhere => return None,
            Arrival::Answered(status) => return Some(*status),
            Arrival::Navigated(request) => (**request).clone(),
        };
        let response = navigated.response().await.ok().flatten()?;
        Some(response.status())
    }

    /// Says that the page shows an answer a step asked for itself, which arrived with `status`.
    ///
    /// # Panics
    ///
    /// Where something panicked while it was saying how the page arrived.
    pub fn answered_with(&self, status: u16) {
        *self.arrival.lock().expect("the arrival") = Arrival::Answered(status);
    }

    /// What `function`, evaluated in the page with `argument`, answers.
    ///
    /// # Panics
    ///
    /// Where the page cannot be asked, or its answer cannot be read as a `T`.
    pub async fn evaluate<A: serde::Serialize, T: serde::de::DeserializeOwned>(
        &self,
        function: &str,
        argument: &A,
    ) -> T {
        self.page
            .evaluate(function, Some(argument))
            .await
            .unwrap_or_else(|failure| panic!("The page could not be asked: {failure}"))
    }

    /// Closes the scenario's context, so that no cookie is carried into the next scenario and the
    /// browser is not left holding every page the run opened.
    pub async fn close(&self) {
        // A context that will not close is no reason to fail a scenario that has finished.
        let _ = self.context.close().await;
    }
}

// The height is not what any scenario is about, so it is the same for all of them and says
// nothing.
/// Makes the scenario's page `width` pixels wide, and as high as every other scenario's.
///
/// # Panics
///
/// Where the browser will not size the page.
#[given(expr = "a viewport {int} pixels wide")]
async fn a_viewport_pixels_wide(browsing: &mut Browsing, width: u32) {
    browsing
        .page
        .set_viewport_size(Viewport { width, height: 800 })
        .await
        .expect("the viewport set");
}

/// The theme the machine asks for, which a page with no theme of its own chosen is drawn in.
///
/// # Panics
///
/// Where the browser will not take on the preference.
#[given(regex = r"^a machine that prefers (light|dark)$")]
async fn a_machine_that_prefers(browsing: &mut Browsing, scheme: String) {
    let scheme = if scheme == "dark" {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    browsing
        .page
        .emulate_media(EmulateMediaOptions::builder().color_scheme(scheme).build())
        .await
        .expect("the preference emulated");
}
