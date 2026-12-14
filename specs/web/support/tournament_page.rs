//! A tournament's page in the admin, opened on one of its tabs, for the steps of each tab. The
//! tabs have no addresses (`view.feature`), so a tab is opened by opening the page and choosing
//! it, as a reader does. Chosen by its id rather than its words, which are in whatever language
//! the page is in. The TypeScript harness's was `specs/web/support/tournamentPage.ts`.
use std::fmt::Display;
use std::future::Future;
use std::time::{Duration, Instant};

use playwright_rs::Locator;

use super::world::WebWorld;

/// A tab of a tournament's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    /// Its players.
    Players,
    /// Its competitions.
    Competitions,
    /// Its teams.
    Teams,
    /// Its tests between teams.
    Tests,
    /// Its manager notes.
    Notes,
    /// Its managers.
    Managers,
    /// Its scorers.
    Scorers,
    /// Its rankings.
    Rankings,
}

impl Tab {
    /// The tab's name, as its id names it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Players => "players",
            Self::Competitions => "competitions",
            Self::Teams => "teams",
            Self::Tests => "tests",
            Self::Notes => "notes",
            Self::Managers => "managers",
            Self::Scorers => "scorers",
            Self::Rankings => "rankings",
        }
    }
}

/// A tab named as a step names it, which is as its id does.
impl std::str::FromStr for Tab {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [
            Self::Players,
            Self::Competitions,
            Self::Teams,
            Self::Tests,
            Self::Notes,
            Self::Managers,
            Self::Scorers,
            Self::Rankings,
        ]
        .into_iter()
        .find(|tab| tab.name() == name)
        .ok_or_else(|| format!("A tournament's page has no tab called {name}."))
    }
}

/// Where a tab lists what it holds, once it has been asked for, or where a page with one list
/// and no tabs does (a team's players, a test's scores), since the list is drawn the same either
/// way.
pub fn tab_panel(world: &WebWorld) -> Locator {
    world.page().locator("#tab-panel, #page-list")
}

/// Opens the page of the tournament the scenario calls `name`, on `tab`.
///
/// # Panics
///
/// Where the scenario made no tournament called `name`, or the page or the tab will not open.
pub async fn open_tab(world: &WebWorld, name: &str, tab: Tab) {
    let tournament = world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."));
    world
        .page()
        .goto(
            &format!("{}/admin/{}", world.base_url, tournament.address),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The page of {name} would not open: {failure}"));
    world
        .page()
        .locator(format!("#tab-{}", tab.name()))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab {} would not open: {failure}", tab.name()));
    settled(world).await;
}

/// Returns once the tab says its list is the answer to what was last asked: until then it is
/// busy, and what it shows is what it showed before.
///
/// # Panics
///
/// Where the tab is still busy once Playwright stops waiting.
pub async fn settled(world: &WebWorld) {
    tab_panel(world)
        .locator(r#"section[aria-busy="false"]"#)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The tab never settled: {failure}"));
}

// Fifteen seconds, which leaves a step time to fail with what it found rather than with the
// runner's word that it took too long. A list redrawn once something is pressed is redrawn a
// moment after the press, though two browser workers on a busy runner may take longer to finish
// laying it out.
const PATIENCE: Duration = Duration::from_secs(15);
const BETWEEN: Duration = Duration::from_millis(50);

/// Waits for the tab to settle, then asks `check` until it is satisfied ([`retried`]).
///
/// Apart from [`retried`] so that a page with no tab panel, as a public page has none, can be
/// waited on: this waits for the panel first, and on such a page it waits until Playwright gives
/// up.
///
/// # Panics
///
/// Where the tab never settles, or `check` is never satisfied.
pub async fn eventually<F, Fut, E>(world: &WebWorld, check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), E>>,
    E: Display,
{
    settled(world).await;
    retried(check).await;
}

/// Asks `check` again and again, until it is satisfied or fifteen seconds have passed
/// ([`retried_for`]).
///
/// # Panics
///
/// With what `check` last found wrong, where it is never satisfied.
pub async fn retried<F, Fut, E>(check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), E>>,
    E: Display,
{
    retried_for(PATIENCE, check).await;
}

/// Asks `check` again and again, a twentieth of a second apart, until it is satisfied or
/// `patience` has passed.
///
/// `check` says what it found wrong as its error, rather than by panicking as an assertion does,
/// so that the attempts that fail before one passes are not each reported as a panic. The
/// TypeScript harness's throws, and catches what it threw. How long to be patient is the caller's,
/// since what it waits for takes as long as it takes there: a list asked of the site, a grid the
/// browser scrolls.
///
/// # Panics
///
/// With what `check` last found wrong, where it is never satisfied.
pub async fn retried_for<F, Fut, E>(patience: Duration, mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), E>>,
    E: Display,
{
    let until = Instant::now() + patience;
    loop {
        match check().await {
            Ok(()) => return,
            Err(failure) => {
                assert!(Instant::now() <= until, "{failure}");
                tokio::time::sleep(BETWEEN).await;
            }
        }
    }
}
