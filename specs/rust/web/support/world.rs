//! What a scenario in `specs/rust/web` holds, which is a browser where it asked for one, where the
//! site is, and what the scenario has made and been told on the way. It names nothing of the
//! site's code, since these specs know the site only by its address (AI.md section 5): that is
//! what makes a scenario here a statement about the website and not about how it is built. The
//! TypeScript harness's is `specs/web/support/world.ts`, and the fields that every feature there
//! shares are here under the same names, in Rust's casing.
//!
//! What only one module keeps for a scenario, which the TypeScript harness keeps in a `WeakMap`
//! keyed by the world, is kept here by its type ([`WebWorld::kept`]), so that a module's state is
//! the module's own and adding one changes nothing here.
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use cucumber::World;
use playwright_rs::{BrowserContext, Page};
use serde_json::{Map, Value};

/// The colour scheme a scenario's machine says it prefers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourScheme {
    /// Light.
    Light,
    /// Dark.
    Dark,
}

/// A tournament the scenario made, by the name it gave it.
#[derive(Clone, Debug)]
pub struct MadeTournament {
    /// Its id.
    pub id: String,
    /// The email address of the account that made it, or nothing where the API made it.
    pub manager: String,
    /// What the site was told it is, as the form would tell it.
    pub request: Map<String, Value>,
    /// Its address on the site, after the slash.
    pub address: String,
}

/// A team the scenario added, by the name it gave it.
#[derive(Clone, Debug)]
pub struct MadeTeam {
    /// Its id.
    pub id: String,
    /// Its short name.
    pub short_name: String,
}

/// A test the scenario added, by the name it gave it.
#[derive(Clone, Debug)]
pub struct MadeTest {
    /// Its id.
    pub id: String,
    /// What the site was told it is.
    pub request: Map<String, Value>,
}

/// What a page read without a browser said, and how it was answered.
#[derive(Clone, Debug)]
pub struct Looked {
    /// What it said.
    pub body: String,
    /// Its HTTP status.
    pub status: u16,
}

/// A scenario of the website alone.
#[derive(World)]
#[world(init = Self::new)]
pub struct WebWorld {
    /// Where the site is listening, such as `http://127.0.0.1:50123`, with no slash after.
    pub base_url: String,

    /// The scenario's browser, where it is tagged `@browser`.
    pub context: Option<BrowserContext>,
    /// The page open in the scenario's browser.
    pub page: Option<Page>,

    /// The session a scenario that asks the API without a browser holds, as the cookie a browser
    /// would send, where somebody is signed in.
    pub api_session: Option<String>,

    /// The colour scheme the scenario's machine says it prefers, where it does.
    pub colour_scheme: Option<ColourScheme>,

    /// What the scenario's browser says on every request: the languages its reader reads, and the
    /// website a proxy says it was asked for.
    pub extra_headers: HashMap<String, String>,

    /// Whether the focus stayed within the dialog all the while it was moved round it, once it
    /// has been.
    pub focus_never_left: Option<bool>,

    /// The tournaments the scenario made, by the name it gave them.
    pub tournaments: HashMap<String, MadeTournament>,

    /// What the scenario has said the next manager note says, until it says another.
    pub note_says: String,

    /// The ids of the manager notes the scenario added, by their titles.
    pub notes: HashMap<String, String>,

    /// The account a scenario holds by its id, which its address may no longer find.
    pub account_held: Option<String>,

    /// Where in the site's log this scenario begins.
    pub log_from: usize,

    /// The link a scenario is about to follow.
    pub link_in_hand: Option<String>,
    /// The email address of the email the link in hand came from.
    pub address_in_hand: Option<String>,

    /// Other browsers the scenario opened, standing in for other devices.
    pub other_browsers: Vec<BrowserContext>,

    /// What the accounts the scenario made are called, by address.
    pub account_names: HashMap<String, String>,

    /// The ids of the commentaries the scenario added.
    pub commentaries: HashMap<String, String>,
    /// The ids of the comments the scenario added.
    pub comments: HashMap<String, String>,

    /// What the scenario has said of the next player it adds.
    pub of_the_next_player: Map<String, Value>,

    /// What the scenario has said of the next team it adds.
    pub of_the_next_team: Map<String, Value>,
    /// What the scenario has said of the next test it adds.
    pub of_the_next_test: Map<String, Value>,

    /// The ids of the team players the scenario added, by their tournament and the names it gave
    /// them.
    pub team_players: HashMap<String, String>,
    /// The teams the scenario added, by the names it gave them.
    pub teams: HashMap<String, MadeTeam>,
    /// The tests the scenario added, by the names it gave them.
    pub tests: HashMap<String, MadeTest>,

    /// Whether the scenario's browser is one that never loads Google's script. Shared with the
    /// route that answers for the script, which reads it when the page asks.
    pub recaptcha_blocked: Arc<AtomicBool>,

    /// The name of the tournament the scenario made last.
    pub last_tournament: Option<String>,

    /// What the scenario has said of the next knockout it adds.
    pub of_the_next_knockout: Map<String, Value>,
    /// What the scenario has said of the next block it adds.
    pub of_the_next_block: Map<String, Value>,

    /// The ids the site gave the competitions the scenario added, by tournament and the names it
    /// gave them.
    pub competitions: HashMap<String, String>,
    /// The ids the site gave the players the scenario added, by tournament and the names it gave
    /// them.
    pub players: HashMap<String, String>,
    /// The ids the site gave the players the scenario entered in competitions, by tournament,
    /// competition and the player's name.
    pub entered: HashMap<String, String>,
    /// The ids the site gave the games the scenario added, by tournament, competition, and who beat
    /// whom.
    pub games: HashMap<String, String>,

    /// What the scenario has said of the next tournament it creates.
    pub of_the_next: Map<String, Value>,

    /// A page on some other site, served into the browser by the scenario.
    pub elsewhere: Option<String>,

    /// What a page read without a browser said, and how it was answered.
    pub looked: Option<Looked>,

    /// Whether the scenario is tagged `@browser`, by itself, its rule or its feature.
    pub with_browser: bool,

    /// What a module keeps for the scenario, by the type it keeps it as.
    kept: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl std::fmt::Debug for WebWorld {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WebWorld")
            .field("base_url", &self.base_url)
            .field("with_browser", &self.with_browser)
            .finish_non_exhaustive()
    }
}

impl WebWorld {
    // Infallible, and async only because cucumber's `init` may be: the site and the browser are
    // reached in the hook that runs before each scenario (browser.rs), which knows its tags.
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "cucumber's init is awaited, and the world needs nothing awaited to be made"
    )]
    async fn new() -> Self {
        Self {
            base_url: String::new(),
            context: None,
            page: None,
            api_session: None,
            colour_scheme: None,
            extra_headers: HashMap::new(),
            focus_never_left: None,
            tournaments: HashMap::new(),
            note_says: String::new(),
            notes: HashMap::new(),
            account_held: None,
            log_from: 0,
            link_in_hand: None,
            address_in_hand: None,
            other_browsers: Vec::new(),
            account_names: HashMap::new(),
            commentaries: HashMap::new(),
            comments: HashMap::new(),
            of_the_next_player: Map::new(),
            of_the_next_team: Map::new(),
            of_the_next_test: Map::new(),
            team_players: HashMap::new(),
            teams: HashMap::new(),
            tests: HashMap::new(),
            recaptcha_blocked: Arc::new(AtomicBool::new(false)),
            last_tournament: None,
            of_the_next_knockout: Map::new(),
            of_the_next_block: Map::new(),
            competitions: HashMap::new(),
            players: HashMap::new(),
            entered: HashMap::new(),
            games: HashMap::new(),
            of_the_next: Map::new(),
            elsewhere: None,
            looked: None,
            with_browser: false,
            kept: HashMap::new(),
        }
    }

    /// The page of the scenario's browser.
    ///
    /// # Panics
    ///
    /// Where the scenario has no browser, since it is not tagged `@browser`.
    pub fn page(&self) -> &Page {
        self.page
            .as_ref()
            .expect("This scenario has no browser. Tag it @browser.")
    }

    /// The scenario's browser.
    ///
    /// # Panics
    ///
    /// Where the scenario has no browser, since it is not tagged `@browser`.
    pub fn context(&self) -> &BrowserContext {
        self.context
            .as_ref()
            .expect("This scenario has no browser. Tag it @browser.")
    }

    /// What a module keeps for this scenario as a `T`, where it has kept one.
    pub fn kept<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.kept
            .get(&TypeId::of::<T>())
            .and_then(|kept| kept.downcast_ref())
    }

    /// What a module keeps for this scenario as a `T`, made with `Default` the first time it is
    /// asked for.
    ///
    /// # Panics
    ///
    /// Never: what is kept under a type's id is always of that type.
    pub fn kept_mut<T: Any + Send + Sync + Default>(&mut self) -> &mut T {
        self.kept
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(T::default()))
            .downcast_mut()
            .expect("what is kept under a type is of that type")
    }

    /// Keeps `value` for this scenario as its `T`, in place of any kept before.
    pub fn keep<T: Any + Send + Sync>(&mut self, value: T) {
        self.kept.insert(TypeId::of::<T>(), Box::new(value));
    }
}
