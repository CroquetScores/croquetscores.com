//! A real browser for the scenarios tagged `@browser`, and the hooks every scenario runs between:
//! the site reached and told to forget before it, and the browser and any site of the scenario's
//! own closed after it. The browser is started by the first scenario that needs it and not before,
//! so a run that wants none pays for none.
//!
//! The browser is driven by `playwright-rs`, which runs Playwright's own driver, so a step is
//! written with Playwright's own locators and waiting (docs/SETUP.md section 8.2).
use std::collections::HashMap;
use std::process::Command;

use cucumber::gherkin;
use playwright_rs::protocol::{BrowserContextOptions, StorageState};
use playwright_rs::server::driver::get_driver_executable;
use playwright_rs::{Browser, Playwright};
use tokio::sync::OnceCell;

use super::super::running::control::setting_up_at_the_usual_moment;
use super::super::running::hooks;
use super::super::running::site::{end_another_site, forget, mark_the_log, site};
use super::super::stand_ins::recaptcha::stand_in_for_recaptcha;
use super::super::world::{ColourScheme, WebWorld};
use super::network::open_page;

/// The browser every scenario opens a context of its own in, with the driver that runs it, which
/// has to be kept for as long as the browser is.
struct Started {
    playwright: Playwright,
    browser: Browser,
}

static STARTED: OnceCell<Started> = OnceCell::const_new();

/// Checks that the Playwright driver found is the version `playwright-rs` was built for, since a
/// driver of another version would drive a browser of another revision from the one installed for
/// this one, as `specs/web-units/support/browser.rs` says.
fn the_driver_is_the_crates() {
    let (node, cli) = get_driver_executable().unwrap_or_else(|failure| {
        panic!(
            "No Playwright driver was found ({failure}). docs/SETUP.md section 8.2 says how to \
             install the one playwright-rs {} wants.",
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
         docs/SETUP.md section 8.2 says how to install the one it wants.",
        cli.display(),
        playwright_rs::PLAYWRIGHT_VERSION,
    );
}

/// The browser every scenario opens a context in, started the first time a scenario asks for it.
///
/// # Panics
///
/// Where the driver is missing or of another version, or Chromium does not launch.
pub async fn the_browser() -> &'static Browser {
    let started = STARTED
        .get_or_init(|| async {
            tokio::task::spawn_blocking(the_driver_is_the_crates)
                .await
                .unwrap_or_else(|panicked| std::panic::resume_unwind(panicked.into_panic()));
            let playwright = Playwright::launch()
                .await
                .expect("Playwright's driver started");
            let browser = playwright
                .chromium()
                .launch()
                .await
                .unwrap_or_else(|failure| {
                    panic!(
                        "Chromium did not launch ({failure}). docs/SETUP.md section 8.2 says how \
                         to install the revision Playwright {} drives.",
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

/// Closes the browser and shuts its driver down, where a scenario started them.
pub async fn stop() {
    if let Some(started) = STARTED.get() {
        // A browser or driver that will not close is no reason to fail a run that has finished.
        let _ = started.browser.close().await;
        let _ = started.playwright.shutdown().await;
    }
}

/// Whether the scenario, its rule or its feature is tagged `tag`, without its `@`.
pub fn tagged(
    feature: &gherkin::Feature,
    rule: Option<&gherkin::Rule>,
    scenario: &gherkin::Scenario,
    tag: &str,
) -> bool {
    feature
        .tags
        .iter()
        .chain(rule.iter().flat_map(|rule| rule.tags.iter()))
        .chain(scenario.tags.iter())
        .any(|named| named == tag)
}

/// What runs before every scenario: the site reached and told to forget what the last scenario
/// left, the moment of setting up made the usual one, the log marked where the scenario begins,
/// and, for a scenario tagged `@browser`, a browser of its own, with scripting switched off.
///
/// # Panics
///
/// Where the site cannot be reached or will not forget, or the browser will not open.
pub async fn before(world: &mut WebWorld, with_browser: bool) {
    world.base_url = site().await.base_url;
    forget().await;
    setting_up_at_the_usual_moment();
    world.log_from = mark_the_log();
    world.with_browser = with_browser;
    hooks::before();
    if with_browser {
        // Scripting off by default, because what these scenarios are mostly here to say is that
        // the public side does not need it. A scenario about the admin asks for it back.
        let context = the_browser()
            .await
            .new_context_with_options(
                BrowserContextOptions::builder()
                    .javascript_enabled(false)
                    .build(),
            )
            .await
            .expect("a context of the scenario's own");
        stand_in_for_recaptcha(&context, world.recaptcha_blocked.clone()).await;
        open_page(world, &context).await;
        world.context = Some(context);
    }
}

/// What runs after every scenario, whether it passed or not: its browsers closed, and the site it
/// started with settings of its own stopped, since the next scenario would otherwise be answered
/// by it. Whatever closing has to say is nothing the scenario's own verdict should be overturned
/// by.
pub async fn after(world: Option<&mut WebWorld>) {
    if let Some(world) = world {
        hooks::after(world).await;
        if let Some(context) = world.context.take() {
            let _ = context.close().await;
        }
        for other in world.other_browsers.drain(..) {
            let _ = other.close().await;
        }
        world.page = None;
    }
    end_another_site().await;
}

/// What a context is opened with to stand in for the scenario's first: its width, its colour
/// scheme, its time zone and its languages.
fn like_the_first(world: &WebWorld) -> playwright_rs::protocol::BrowserContextOptionsBuilder {
    let mut options = BrowserContextOptions::builder().javascript_enabled(true);
    if let Some(viewport) = world
        .page
        .as_ref()
        .and_then(playwright_rs::protocol::Page::viewport_size)
    {
        options = options.viewport(viewport);
    }
    if let Some(scheme) = world.colour_scheme {
        options = options.color_scheme(
            match scheme {
                ColourScheme::Light => "light",
                ColourScheme::Dark => "dark",
            }
            .to_owned(),
        );
    }
    if let Some(time_zone) = &world.time_zone {
        options = options.timezone_id(time_zone.clone());
    }
    let headers: HashMap<String, String> = world.extra_headers.clone();
    options.extra_http_headers(headers)
}

/// Makes the scenario's browser one with scripting switched on, for a page that cannot be used
/// without it. A browser's scripting is fixed when it is made, so this makes another, asked
/// everything the scenario asked of the first, its width, its colour scheme, its languages and
/// whatever it was given to keep, and closes the first. `locale` is the region the browser is set
/// to, such as `de-DE`, where a scenario says.
///
/// # Panics
///
/// Where the scenario has no browser, or the browser will not open another.
pub async fn with_scripting(world: &mut WebWorld, locale: Option<&str>) {
    let first = world
        .context
        .take()
        .expect("This scenario has no browser. Tag it @browser if it needs one.");
    let mut options = like_the_first(world);
    if let Some(locale) = locale {
        options = options.locale(locale.to_owned());
    }
    let scripted = the_browser()
        .await
        .new_context_with_options(options.build())
        .await
        .expect("a context with scripting");
    // The cookies the scenario has the first browser keep are as much a part of what it asked
    // for as its width is: the theme it chose, and the reader it is signed in as.
    let cookies = first
        .cookies(None)
        .await
        .expect("the first browser's cookies");
    scripted
        .add_cookies(&cookies)
        .await
        .expect("the cookies kept");
    stand_in_for_recaptcha(&scripted, world.recaptcha_blocked.clone()).await;
    open_page(world, &scripted).await;
    world.context = Some(scripted);
    let _ = first.close().await;
}

/// Closes the scenario's browser and opens another that has kept what a browser keeps between
/// visits: its cookies and what pages stored in it. It is asked for everything the scenario asked
/// of the first, scripting included, since a reader who comes back has not changed their browser.
///
/// # Panics
///
/// Where the scenario has no browser, or the browser will not open another.
pub async fn reopened_browser(world: &mut WebWorld) {
    let first = world
        .context
        .take()
        .expect("This scenario has no browser. Tag it @browser if it needs one.");
    let state: StorageState = first
        .storage_state(None)
        .await
        .expect("what the first browser kept");
    let options = like_the_first(world).storage_state(state);
    let reopened = the_browser()
        .await
        .new_context_with_options(options.build())
        .await
        .expect("a reopened context");
    stand_in_for_recaptcha(&reopened, world.recaptcha_blocked.clone()).await;
    open_page(world, &reopened).await;
    world.context = Some(reopened);
    let _ = first.close().await;
}
