//! The steps of `test_control.feature`, carried out against the site's test control
//! (`rust/crates/web/src/test_control.rs`) on the application as the composition root builds it
//! (`rust/crates/web/src/server.rs`), over Postgres. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! The site is asked in process, as a reader would ask it, so that no socket is opened. It is built
//! as the site runs, with the site's own events and read models, since what the control makes of an
//! account is kept as the site keeps one.
#![warn(clippy::pedantic)]
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
// The files of the steps beneath are included under names those steps never use themselves,
// since the check that nothing beneath names the web tier (layers.feature) counts every module a
// runner of the web tier's has as the web tier's, wherever its file is.
#[path = "../infrastructure/support/database.rs"]
#[allow(dead_code)]
mod scenario_database;
// The server's clock, which the application's harness gives the application, under the name the
// harness knows it by. Nothing in this feature sets it.
#[path = "support/clock.rs"]
#[allow(dead_code)]
mod scenario_clock;

use std::collections::HashMap;

use application::{Built, start_over};
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::{ACCEPT_LANGUAGE, CONTENT_LENGTH, CONTENT_TYPE, COOKIE};
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_web::escape::escape;
use croquetscores_web::public::profile::PROFILE_PATH;
use croquetscores_web::session::SESSION_COOKIE;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::{World, given, then, when};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

/// The control's address for the time the site believes it is, which is what this feature asks.
const THE_CLOCK: &str = "/__test/clock";

/// The control's address for forgetting what the site kept.
const THE_RESET: &str = "/__test/reset";
/// Where the control says what the site's build is named, and is told it was deployed again.
const THE_BUILD: &str = "/__test/build";

/// The control's address for the sign ins that failed.
const FAILED_SIGN_INS: &str = "/__test/signins/failed";

/// The control's address for making an account.
const ACCOUNTS: &str = "/__test/accounts";

/// The control's address for whether an account is there.
const ACCOUNTS_COUNTED: &str = "/__test/accounts/count";

/// The control's address for what an account is called, and whether it is confirmed.
const ACCOUNTS_NAMED: &str = "/__test/accounts/name";

/// The control's address for giving an account a role, and taking one away.
const ACCOUNTS_ROLE: &str = "/__test/accounts/role";

/// The control's address for linking an account to a Google account.
const ACCOUNTS_GOOGLE: &str = "/__test/accounts/google";

/// The control's address for asking an account to forget itself.
const ACCOUNTS_ASKED_TO_FORGET: &str = "/__test/accounts/ask-to-forget";

/// The control's address for the emails the site has queued.
const EMAILS: &str = "/__test/emails";

/// The control's address for askings for a way back in, said to have been made.
const ASKINGS: &str = "/__test/askings";

/// The control's address for asking for a way back in to an account.
const ACCOUNTS_WAY_BACK: &str = "/__test/accounts/way-back";

/// The control's address for forgetting an account.
const ACCOUNTS_FORGOTTEN: &str = "/__test/accounts/forget";

/// The control's address for a session for an account.
const SESSIONS: &str = "/__test/sessions";

/// The control's address for whose a session is.
const SESSIONS_ACCOUNT: &str = "/__test/sessions/account";

/// The control's address for how many sessions an account has.
const ACCOUNTS_SESSIONS: &str = "/__test/accounts/sessions";

/// The control's address for whether the sessions the site keeps hold a cookie.
const SESSIONS_HOLD: &str = "/__test/sessions/holds";

/// The control's address for emails said to have been written to an account.
const EMAILS_WRITTEN: &str = "/__test/emails/written";

/// The control's address for whether the API may read the events.
const API_READS: &str = "/__test/event-store/api-reads";

/// The control's address for taking down the services the site asks, and bringing them back.
const SERVICES: &str = "/__test/services";

/// The control's address for telling reCAPTCHA how to judge.
const RECAPTCHA: &str = "/__test/recaptcha";

/// The control's address for the tokens reCAPTCHA was asked to judge.
const RECAPTCHA_TOKENS: &str = "/__test/recaptcha/tokens";

/// The control's address for whether a password is an account's.
const ACCOUNTS_PASSWORD: &str = "/__test/accounts/password";

/// The control's address for whether the site may use its database.
const DATABASE_ACCESS: &str = "/__test/database-access";

/// The control's address for making a tournament.
const TOURNAMENTS: &str = "/__test/tournaments";

/// The control's address for archiving a tournament.
const TOURNAMENTS_ARCHIVED: &str = "/__test/tournaments/archive";

/// The control's address for starting a commentary on a tournament.
const COMMENTARIES: &str = "/__test/tournaments/commentaries";

/// The control's address for adding a comment to a commentary.
const COMMENTS: &str = "/__test/commentaries/comments";

/// The control's address for editing a comment.
const COMMENTS_EDITED: &str = "/__test/commentaries/comments/edit";

/// The control's address for deleting a comment.
const COMMENTS_DELETED: &str = "/__test/commentaries/comments/delete";

/// The control's address for putting an entry in the server's log.
const LOG_ENTRIES: &str = "/__test/log-entries";

/// The control's address for what a tournament holds, as plain data.
const TOURNAMENTS_KEPT: &str = "/__test/tournaments/kept";

/// The control's address for a tournament's notes, as plain data.
const NOTES_KEPT: &str = "/__test/tournaments/notes/kept";

/// The control's address for what a competition holds, as plain data.
const COMPETITIONS_KEPT: &str = "/__test/competitions/kept";

// The control's addresses for adding a player to a tournament, moving one, changing one, giving one
// a world ranking name, archiving one, and pairing two.
const PLAYERS: &str = "/__test/tournaments/players";
const PLAYERS_MOVED: &str = "/__test/tournaments/players/move";
const PLAYERS_UPDATED: &str = "/__test/tournaments/players/update";
const WORLD_RANKING_NAMES: &str = "/__test/tournaments/players/world-ranking-name";
const PLAYERS_ARCHIVED: &str = "/__test/tournaments/players/archive";
const PAIRS: &str = "/__test/tournaments/pairs";

// The control's addresses for adding a block, a Swiss, a knockout and a losers knockout to a
// tournament, and for moving, archiving and restoring a competition.
const BLOCKS: &str = "/__test/tournaments/blocks";
const SWISSES: &str = "/__test/tournaments/swisses";
const KNOCKOUTS: &str = "/__test/tournaments/knockouts";
const LOSERS_KNOCKOUTS: &str = "/__test/tournaments/losers-knockouts";
const COMPETITIONS_MOVED: &str = "/__test/tournaments/competitions/move";
const COMPETITIONS_ARCHIVED: &str = "/__test/tournaments/competitions/archive";
const COMPETITIONS_RESTORED: &str = "/__test/tournaments/competitions/restore";

// The control's addresses for a competition's players: entering one, moving one, withdrawing one,
// changing what one carries forward, and removing one.
const ENTERED: &str = "/__test/competitions/players";
const ENTERED_MOVED: &str = "/__test/competitions/players/move";
const WITHDRAWN: &str = "/__test/competitions/players/withdraw";
const CARRIED_FORWARD: &str = "/__test/competitions/players/carry-forward";
const REMOVED: &str = "/__test/competitions/players/remove";

// The control's addresses for a competition's games: adding one, withdrawing one and archiving one.
const GAMES: &str = "/__test/competitions/games";
const GAMES_WITHDRAWN: &str = "/__test/competitions/games/withdraw";
const GAMES_ARCHIVED: &str = "/__test/competitions/games/archive";

// The control's addresses for a tournament's teams: adding one, changing one, moving one and
// archiving one, and adding a player to one, moving one, changing one and archiving one.
const TEAMS: &str = "/__test/tournaments/teams";
const TEAMS_UPDATED: &str = "/__test/tournaments/teams/update";
const TEAMS_MOVED: &str = "/__test/tournaments/teams/move";
const TEAMS_ARCHIVED: &str = "/__test/tournaments/teams/archive";
const TEAM_PLAYERS: &str = "/__test/tournaments/teams/players";
const TEAM_PLAYERS_MOVED: &str = "/__test/tournaments/teams/players/move";
const TEAM_PLAYERS_UPDATED: &str = "/__test/tournaments/teams/players/update";
const TEAM_PLAYERS_ARCHIVED: &str = "/__test/tournaments/teams/players/archive";

// The control's addresses for adding a test between two teams, and changing one.
const TESTS: &str = "/__test/tournaments/tests";
const TESTS_UPDATED: &str = "/__test/tournaments/tests/update";

// The control's addresses for making somebody a manager or a scorer of a tournament.
const MANAGERS: &str = "/__test/tournaments/managers";
const SCORERS: &str = "/__test/tournaments/scorers";

// The control's addresses for adding a manager's note to a tournament, editing one and deleting
// one.
const NOTES: &str = "/__test/tournaments/notes";
const NOTES_EDITED: &str = "/__test/tournaments/notes/edit";
const NOTES_DELETED: &str = "/__test/tournaments/notes/delete";

// The control's addresses for the players the world rankings hold: giving one, archiving one and
// giving one another number, and the countries their lists name.
const WORLD_RANKING_PLAYERS: &str = "/__test/world-ranking-players";
const WORLD_RANKING_PLAYERS_ARCHIVED: &str = "/__test/world-ranking-players/archive";
const WORLD_RANKING_PLAYERS_RENUMBERED: &str = "/__test/world-ranking-players/renumber";
const WORLD_RANKING_COUNTRIES: &str = "/__test/world-ranking-countries";

/// An address the site has nothing at, to hold what the control's refusal is like to.
const NOT_THERE: &str = "/there-is-no-page-here";

/// More than any answer here could be.
const BODY_LIMIT: usize = 1024 * 1024;

/// An answer, read whole, so that two can be held to each other.
#[derive(Debug, PartialEq, Eq)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

/// A player the control added to the tournament: the id it was given there, and the one it was
/// given when it was entered in the block, where it was.
#[derive(Debug, Clone, Default)]
struct Played {
    tournament: String,
    entered: Option<String>,
}

/// The site a scenario of the test control asks, and what the scenario has kept of what it was
/// told.
#[derive(Debug, Default, World)]
struct TestControlSite {
    built: Option<Built<SiteEvents>>,
    answer: Option<Answer>,
    /// The address the answer was to, with its query where it had one.
    asked: Option<String>,
    // Kept apart from `built`, since a site refused its token is never built, and these are all
    // a scenario of the refusal has of it. The token is kept for a site given one, too, which is
    // what a call that sets up the site carries.
    token: Option<String>,
    database_url: Option<String>,
    refusal: Option<String>,
    /// The session the control gave, as a browser holds it as its cookie.
    session: Option<String>,
    // The id of the tournament the control made, the commentary it started on it, and the comment
    // it added to that, each as the control told it, which the steps after name them by.
    tournament: Option<String>,
    commentary: Option<String>,
    comment: Option<String>,
    /// Where the tournament the control made is found, as the control told it.
    address: Option<String>,
    // The block, or the knockout, the control added last, and the game it added to it, each by the
    // id the control told.
    block: Option<String>,
    game: Option<String>,
    /// The tournament's players the control added, by their names, each with the id it was given in
    /// the tournament and the one it was given when entered in the block, where it was.
    players: HashMap<String, Played>,
    /// The teams the control added, in the order it added them, by their names.
    teams: Vec<(String, String)>,
    /// The players the control added to a team, by their names.
    team_players: HashMap<String, String>,
    /// The blocks the control added together, by their names.
    blocks: HashMap<String, String>,
    /// The note the control added.
    note: Option<String>,
    /// The ids told of world ranking players, kept by their names.
    ids_kept: HashMap<String, String>,
    /// Each build the site named when asked, in the order it was asked.
    builds: Vec<String>,
}

impl TestControlSite {
    /// The site the scenario started.
    ///
    /// # Panics
    ///
    /// Where the scenario started no site.
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built.as_mut().expect("The site was not started.")
    }

    /// What the site answered last.
    ///
    /// # Panics
    ///
    /// Where nothing was asked of the site.
    fn answer(&self) -> &Answer {
        self.answer
            .as_ref()
            .expect("Nothing was asked of the site.")
    }

    /// The token the site was given, which a call that sets it up carries.
    ///
    /// # Panics
    ///
    /// Where the site was given no token.
    fn token(&self) -> String {
        self.token.clone().expect("The site was given no token.")
    }

    /// `request` asked of the site as it is, read whole.
    ///
    /// # Panics
    ///
    /// Where no site was started, or the site's answer cannot be read whole, as one longer than
    /// `BODY_LIMIT` could not be.
    async fn asked_as_a_reader(&mut self, request: Request<Body>) -> Answer {
        let response = self.built().ask(request).await;
        let (parts, body) = response.into_parts();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: to_bytes(body, BODY_LIMIT).await.expect("the answer's body"),
        }
    }

    /// What the site answers `method` at `path`, asked with `token` where there is one, read whole.
    ///
    /// # Panics
    ///
    /// As `send` does: where no site was started.
    async fn ask(&mut self, method: Method, path: &str, token: Option<&str>) -> Answer {
        self.send(method, path, token, None).await
    }

    /// Asked as `ask` is, with `body` sent as JSON where there is one.
    ///
    /// # Panics
    ///
    /// Where `path` is not an address or `token` cannot be written in a header, where no site was
    /// started, or where the site's answer cannot be read whole.
    async fn send(
        &mut self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header(TEST_CONTROL_HEADER, token);
        }
        let body = match body {
            Some(body) => {
                request = request.header(CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        self.asked_as_a_reader(request.body(body).expect("a request"))
            .await
    }
}

// Given what the site's pages, its API and its admin send and ask when it is stood up, as the site
// is given them, since a scenario that asks for a page has asked the control for something first,
// and nothing can be registered once the site is served.
/// Stands the site up over a database of the scenario's own, given no token, and gives it its
/// operations.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site cannot be built over it or given its
/// operations.
#[given("a site given no token")]
async fn a_site_given_no_token(world: &mut TestControlSite) {
    let mut built = Built::stand_up_as_the_site().await;
    built.give_the_site_its_operations();
    world.built = Some(built);
}

/// Stands the site up over a database of the scenario's own, given the token `token`, and gives it
/// its operations.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site cannot be built over it, given what
/// the control makes accounts and tournaments with, or given its operations.
#[given(expr = "a site given the token {string}")]
async fn a_site_given_the_token(world: &mut TestControlSite, token: String) {
    let mut built = Built::stand_up_as_the_site_given_the_token(&token).await;
    built.give_the_site_its_operations();
    world.built = Some(built);
    world.token = Some(token);
}

#[given(expr = "a token {string}")]
fn a_token(world: &mut TestControlSite, token: String) {
    world.token = Some(token);
}

// Named, and on a server nobody runs, since what the site is to refuse is the name, before it
// connects to anything. The name is written into the address as it is, so it has to be a plain
// one: a slash, a question mark or a hash in it would make the address name another database.
/// Keeps the address of a database called `name`, on a server nobody runs.
///
/// # Panics
///
/// Where `name` has anything in it but letters, digits and underscores.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a database called {string}")]
fn a_database_called(world: &mut TestControlSite, name: String) {
    assert!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "A database called {name:?} cannot be written into an address as it is."
    );
    world.database_url = Some(format!("postgres://nobody@localhost:5432/{name}"));
}

/// Starts the site over the database the scenario called, given the token, and keeps what it was
/// refused with.
///
/// # Panics
///
/// Where no database was called anything or no token was given, or, as `start_over` says, where the
/// settings are taken and the site still cannot be built.
#[when("the site is started over that database")]
fn the_site_is_started_over_that_database(world: &mut TestControlSite) {
    let database_url = world
        .database_url
        .as_deref()
        .expect("No database was called anything.");
    let token = world.token.as_deref().expect("No token was given.");
    world.refusal = start_over(database_url, token).err();
}

/// Asks the control for the time the site believes it is, with the token `token`.
///
/// # Panics
///
/// Where no site was started, or `token` cannot be written in a header.
#[when(expr = "the clock is asked for with the token {string}")]
async fn the_clock_is_asked_for_with_the_token(world: &mut TestControlSite, token: String) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

/// Asks the control for the time the site believes it is, with no token.
///
/// # Panics
///
/// Where no site was started.
#[when("the clock is asked for with no token")]
async fn the_clock_is_asked_for_with_no_token(world: &mut TestControlSite) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, None).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Where the time is part of what a scenario starts from, it is seen to have been set, since a
// scenario that went on from a clock that was never set would say nothing of it: one that has it
// put back would pass whether or not it was.
/// Has the control set the clock to `moment`, and checks that it was set.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `204 No Content`.
#[given(expr = "the clock is set to {string}")]
async fn the_clock_has_been_set_to(world: &mut TestControlSite, moment: String) {
    the_clock_is_set_to(world, moment).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
}

// Not asserted here, since what the site answers a time it cannot set is for a scenario's own Then.
/// Asks the control to set the clock to `moment`.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "the clock is set to {string}")]
async fn the_clock_is_set_to(world: &mut TestControlSite, moment: String) {
    let token = world.token();
    let body = json!({ "now": moment });
    world.answer = Some(
        world
            .send(Method::POST, THE_CLOCK, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(THE_CLOCK.to_owned());
}

// Asked as a browser that reads `language` first asks for it, and asserted, as the TypeScript step
// asserts it, since a page that was not served would be in no language at all.
/// Asks for the home page as a browser that reads `language` first asks for it.
///
/// # Panics
///
/// Where no site was started, `language` cannot be written in a header, or the site's answer is not
/// `200 OK`.
#[when(expr = "the home page is asked for in {string}")]
async fn the_home_page_is_asked_for_in(world: &mut TestControlSite, language: String) {
    world.built().serve_the_public_pages();
    let request = Request::builder()
        .method(Method::GET)
        .uri("/")
        .header(ACCEPT_LANGUAGE, language)
        .body(Body::empty())
        .expect("a request");
    let answer = world.asked_as_a_reader(request).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some("/".to_owned());
}

// The page's own element names the language it is in, which is where a page says it is in the test
// locale, as the TypeScript step reads it.
/// Checks that the page's `html` element says the page is in the test locale.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not a page with an `html` element that is
/// closed and says it is in the test locale.
#[then("the page is in the test locale")]
fn the_page_is_in_the_test_locale(world: &mut TestControlSite) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    let opened = page.find("<html").expect("a page");
    let tag = &page[opened..opened + page[opened..].find('>').expect("the tag closed")];
    assert!(tag.contains(r#"lang="en-XA""#), "{tag}");
}

/// Checks that the page nowhere says it is in the test locale.
///
/// # Panics
///
/// Where nothing was asked of the site, or the page says it is in the test locale.
#[then("the page is not in the test locale")]
fn the_page_is_not_in_the_test_locale(world: &mut TestControlSite) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    assert!(!page.contains(r#"lang="en-XA""#), "{page}");
}

// Written straight into the site's database, as the TypeScript step writes it, since what is said
// is that it is forgotten, and not how it came to be kept.
/// Writes a failed sign in straight into the site's database.
///
/// # Panics
///
/// Where no site was started, or the database does not take the row.
#[given("the site has kept a failed sign in")]
async fn the_site_has_kept_a_failed_sign_in(world: &mut TestControlSite) {
    sqlx::query(
        "insert into failed_sign_ins (email_address, ip_address, failed_at) \
         values ('a@example.com', '127.0.0.1', now())",
    )
    .execute(&world.built().application().pool)
    .await
    .expect("a failed sign in kept");
}

// The help's search index is said to be made by its state having a row, as the TypeScript step
// says it, since the pages it was made from are what a scenario of the help itself is about.
/// Writes a row of the help's search state straight into the site's database, as a help made
/// searchable has.
///
/// # Panics
///
/// Where no site was started, or the database does not take the row.
#[given("the site has made the help searchable")]
async fn the_site_has_made_the_help_searchable(world: &mut TestControlSite) {
    sqlx::query(
        "insert into help_search_state (fingerprint, page_count) \
         values ('made by the scenario', 1) on conflict do nothing",
    )
    .execute(&world.built().application().pool)
    .await
    .expect("the help made searchable");
}

// Asserted here, as the TypeScript step asserts it, since a scenario of it goes on to ask what is
// left, and a reset that did not happen would leave it asking about nothing.
/// Tells the control to forget what the site kept, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `204 No Content`.
#[when("the site is told to forget what it kept")]
async fn the_site_is_told_to_forget_what_it_kept(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::POST, THE_RESET, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(THE_RESET.to_owned());
}

/// How many rows the table `table`, one of those named in these steps, holds.
///
/// # Panics
///
/// Where no site was started, or the rows of `table` cannot be counted, as where there is no such
/// table.
async fn kept_in(world: &mut TestControlSite, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select count(*) from {table}")))
        .fetch_one(&world.built().application().pool)
        .await
        .expect("the rows counted")
}

// Not asserted here, where the TypeScript step asserts it, since a When only acts (AI.md section 2),
// and a saying that was refused leaves the count that follows it short.
/// Tells the control that `times` failures to sign in as `address` happened `minutes` minutes ago.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "{int} failures to sign in as {string} are said to have happened {int} minutes ago")]
async fn failures_to_sign_in_are_said_to_have_happened(
    world: &mut TestControlSite,
    times: u32,
    address: String,
    minutes: i64,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address, "times": times, "minutesAgo": minutes });
    world.answer = Some(
        world
            .send(Method::POST, FAILED_SIGN_INS, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(FAILED_SIGN_INS.to_owned());
}

// With the token of a site given one, and with none where the site was given none, since a site
// given none is asked as any reader would ask it. The address is written into the query as a
// form's field is.
/// Asks the control how many times signing in as `address` failed.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the failures to sign in as {string} are counted")]
async fn the_failures_to_sign_in_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(FAILED_SIGN_INS, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

/// Has the control make an account for `address`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} made through the control")]
async fn an_account_made_through_the_control(world: &mut TestControlSite, address: String) {
    made_through_the_control(world, json!({ "emailAddress": address })).await;
}

/// Has the control make an account for `address` called `name`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} called {string} made through the control")]
async fn an_account_called_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
    name: String,
) {
    made_through_the_control(world, json!({ "emailAddress": address, "name": name })).await;
}

/// Has the control bring over an account for `address` from the old site, with the password
/// `password`.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} brought over from the old site with the password {string}")]
async fn an_account_brought_over(world: &mut TestControlSite, address: String, password: String) {
    let body = json!({ "emailAddress": address, "password": password, "fromTheOldSite": true });
    made_through_the_control(world, body).await;
}

/// Has the control make an account for `address` with no password.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an account for {string} with no password made through the control")]
async fn an_account_with_no_password(world: &mut TestControlSite, address: String) {
    let body = json!({ "emailAddress": address, "noPassword": true });
    made_through_the_control(world, body).await;
}

/// An account the control is asked to bring over, with nothing asserted of the answer, since the
/// scenario says what it is, as the TypeScript step leaves it to.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(
    expr = "an account for {string} is brought over from the old site with the password {string}"
)]
async fn an_account_is_brought_over(
    world: &mut TestControlSite,
    address: String,
    password: String,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address, "password": password, "fromTheOldSite": true });
    world.answer = Some(
        world
            .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(ACCOUNTS.to_owned());
}

/// Has the control make an account for `address` that is not confirmed.
///
/// # Panics
///
/// As `made_through_the_control` does: where no site was started, the site was given no token, or
/// the control's answer is not `201 Created`.
#[given(expr = "an unconfirmed account for {string} made through the control")]
async fn an_unconfirmed_account_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
) {
    let body = json!({ "emailAddress": address, "confirmed": false });
    made_through_the_control(world, body).await;
}

/// An account the control is asked to make as `body` says. Asserted here, as the TypeScript steps
/// assert it, since what a scenario says of the account is said of one that is there, and one the
/// control refused to make would leave it saying nothing.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `201 Created`.
async fn made_through_the_control(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    let answer = world
        .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(ACCOUNTS.to_owned());
}

/// The account that manages the tournament, and so starts its commentary and writes its comments,
/// as the TypeScript steps name it.
const MANAGER: &str = "manager@example.com";

/// What the tournament is said to be besides its name, in the form's own words, as the TypeScript
/// step says it.
fn a_tournament_called(name: &str) -> Value {
    a_tournament_of(name, "ac", "Standard")
}

/// A tournament called `name` of the sport `sport`, played in the format `format`, both by their
/// codes, as the form says them.
fn a_tournament_of(name: &str, sport: &str, format: &str) -> Value {
    json!({
        "name": name,
        "starts": "2026-10-03T00:00:00Z",
        "finishes": "2026-10-05T00:00:00Z",
        "format": format,
        "sport": sport,
        "country": "au",
        "region": "vic",
    })
}

// Asserted where it is made, as the TypeScript step keeps what it made only where it was made, and
// a scenario that goes on to start a commentary would otherwise say nothing of the tournament it
// asks about.
/// Has the control make a tournament called `name` with `manager` its manager, and checks that it
/// was made.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the tournament's
/// id and address in JSON.
#[given(expr = "{string} is made the manager of a tournament called {string} through the control")]
async fn a_tournament_is_made_through_the_control(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    a_tournament_is_asked_for_through_the_control(world, manager, name).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
}

// Not asserted here, since whether it was made is the scenario's own Then. Asked with the token of
// a site given one, and with none where the site was given none, as any reader would ask it.
/// Asks the control to make a tournament called `name` with `manager` its manager, and keeps its id
/// and address where it was made.
///
/// # Panics
///
/// Where no site was started, or the control answers that the tournament was made without telling
/// its id and address in JSON.
#[when(expr = "{string} is made the manager of a tournament called {string} through the control")]
async fn a_tournament_is_asked_for_through_the_control(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    let body = json!({ "manager": manager, "tournament": a_tournament_called(&name) });
    let token = world.token.clone();
    let answer = world
        .send(Method::POST, TOURNAMENTS, token.as_deref(), Some(body))
        .await;
    if answer.status == StatusCode::CREATED {
        let told: Value = serde_json::from_slice(&answer.body).expect("the answer as JSON");
        world.tournament = Some(told["id"].as_str().expect("an id told").to_owned());
        world.address = Some(
            told["address"]
                .as_str()
                .expect("an address told")
                .to_owned(),
        );
    }
    world.answer = Some(answer);
    world.asked = Some(TOURNAMENTS.to_owned());
}

// Not asserted here, since what the site answers is for the scenario's own Then.
/// Asks the control to archive the tournament it made.
///
/// # Panics
///
/// Where no tournament was made, no site was started, or the site was given no token.
#[when("the tournament is archived through the control")]
async fn the_tournament_is_archived_through_the_control(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "id": world.tournament.clone().expect("No tournament was made."),
    });
    let token = world.token();
    world.answer = Some(
        world
            .send(Method::POST, TOURNAMENTS_ARCHIVED, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(TOURNAMENTS_ARCHIVED.to_owned());
}

/// Checks that the tournament's own page is found at the address the control told.
///
/// # Panics
///
/// As `the_tournaments_page` does: where no tournament was made or no site was started; or where
/// the page's answer is not `200 OK`.
#[then("the tournament is found at the address it gave")]
async fn the_tournament_is_found_at_the_address_it_gave(world: &mut TestControlSite) {
    let answer = the_tournaments_page(world).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// The tournament's own page, at the address the control told, asked for as a reader asks for it,
/// among the public pages the site serves.
///
/// # Panics
///
/// Where no tournament was made, the address it was told to be found at cannot be asked for, or no
/// site was started.
async fn the_tournaments_page(world: &mut TestControlSite) -> Answer {
    let address = world.address.clone().expect("No tournament was made.");
    world.built().serve_the_public_pages();
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!("/{address}"))
        .body(Body::empty())
        .expect("a request");
    world.asked_as_a_reader(request).await
}

/// Has the control start a commentary called `title` on the tournament it made, and keeps it.
///
/// # Panics
///
/// Where no tournament was made, or, as `made_by_the_control` does, where no site was started, the
/// site was given no token, or the control's answer is not `201 Created` telling an id.
#[given(expr = "a commentary called {string} is started through the control")]
async fn a_commentary_is_started_through_the_control(world: &mut TestControlSite, title: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "title": title,
    });
    world.commentary = Some(made_by_the_control(world, COMMENTARIES, body).await);
}

/// Has the control add the comment `text` to the commentary it started, and keeps it.
///
/// # Panics
///
/// Where no commentary was started or no tournament was made, or, as `made_by_the_control` does,
/// where no site was started, the site was given no token, or the control's answer is not
/// `201 Created` telling an id.
#[given(expr = "the comment {string} is added to it through the control")]
async fn a_comment_is_added_through_the_control(world: &mut TestControlSite, text: String) {
    let commentary = world
        .commentary
        .clone()
        .expect("No commentary was started.");
    let body = json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "commentary": commentary,
        "text": text,
    });
    world.comment = Some(made_by_the_control(world, COMMENTS, body).await);
}

// Asserted here, as the TypeScript step asserts it, since the comment the scenario goes on to delete
// is the one edited, and a refused edit would leave it saying nothing of that.
/// Has the control edit the comment it added to say `text`, and checks that it did.
///
/// # Panics
///
/// As `the_comment` does: where the control made no tournament, started no commentary or added no
/// comment; or where no site was started, the site was given no token, or the control's answer is
/// not `200 OK`.
#[when(expr = "the comment is edited to say {string} through the control")]
async fn the_comment_is_edited_through_the_control(world: &mut TestControlSite, text: String) {
    let mut body = the_comment(world);
    body["text"] = Value::from(text);
    let token = world.token();
    let answer = world
        .send(Method::POST, COMMENTS_EDITED, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(COMMENTS_EDITED.to_owned());
}

// Not asserted here, since what the site answers is for the scenario's own Then.
/// Asks the control to delete the comment it added.
///
/// # Panics
///
/// As `the_comment` does: where the control made no tournament, started no commentary or added no
/// comment; or where no site was started or the site was given no token.
#[when("the comment is deleted through the control")]
async fn the_comment_is_deleted_through_the_control(world: &mut TestControlSite) {
    let body = the_comment(world);
    let token = world.token();
    world.answer = Some(
        world
            .send(Method::POST, COMMENTS_DELETED, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(COMMENTS_DELETED.to_owned());
}

/// The comment the control added, named as editing or deleting it names it, by the manager.
///
/// # Panics
///
/// Where the control made no tournament, started no commentary or added no comment.
fn the_comment(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "commentary": world.commentary.clone().expect("No commentary was started."),
        "comment": world.comment.clone().expect("No comment was added."),
    })
}

/// Something the control is asked to make at `path` as `body` says, and the id it told of it.
/// Asserted here, as the TypeScript steps assert it, since what a scenario goes on to do is done to
/// what was made.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not
/// `201 Created` telling an id in JSON.
async fn made_by_the_control(world: &mut TestControlSite, path: &str, body: Value) -> String {
    let token = world.token();
    let answer = world
        .send(Method::POST, path, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
    let told: Value = serde_json::from_slice(&answer.body).expect("the answer as JSON");
    let id = told["id"].as_str().expect("an id told").to_owned();
    world.answer = Some(answer);
    world.asked = Some(path.to_owned());
    id
}

/// With the token of a site given one, as the failures to sign in are counted, and the address
/// written into the query as a form's field is.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the accounts for {string} are counted")]
async fn the_accounts_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_COUNTED, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

/// What a counting answered, which the TypeScript steps read without its status, as these do.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not JSON.
fn counted(world: &TestControlSite) -> Value {
    let answer = world.answer();
    serde_json::from_slice(&answer.body).expect("the answer is a count")
}

/// With the token of a site given one, and the address written into the query as a form's field is,
/// as the failures to sign in are counted.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the sessions of the account for {string} are counted")]
async fn the_sessions_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_SESSIONS, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

/// By the account's id, written into the query as `accountId`.
///
/// # Panics
///
/// As `id_of` does: where no site was started, or the control does not tell the account's id.
#[when(expr = "the sessions of the account for {string} are counted by its id")]
async fn the_sessions_are_counted_by_its_id(world: &mut TestControlSite, address: String) {
    let id = id_of(world, &address).await;
    let token = world.token.clone();
    let path = format!(
        "{ACCOUNTS_SESSIONS}?{}",
        url::form_urlencoded::Serializer::new(String::new())
            .append_pair("accountId", &id)
            .finish()
    );
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

/// Checks that the control counted `count` sessions.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` counting `count` in JSON.
#[then(regex = r"^(\d+) sessions? (?:is|are) counted$")]
fn sessions_are_counted(world: &mut TestControlSite, count: i64) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(count), "{said}");
}

/// Checks that the control counted one account.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not a count of one in JSON.
#[then("one account is counted")]
fn one_account_is_counted(world: &mut TestControlSite) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(1), "{said}");
}

/// Checks that the control counted no account.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not a count of none in JSON.
#[then("no account is counted")]
fn no_account_is_counted(world: &mut TestControlSite) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(0), "{said}");
}

/// Asks the control what the account for `address` is called.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the name of the account for {string} is asked for")]
async fn the_name_of_the_account_is_asked_for(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_NAMED, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

// Asserted here, as the TypeScript steps assert it, since a role taken away from an account that
// was never given it would be taken away from nothing, and the scenario would say nothing.
/// Has the control give the account for `address` the role `role`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[when(expr = "the role {string} is given to {string} through the control")]
async fn the_role_is_given_through_the_control(
    world: &mut TestControlSite,
    role: String,
    address: String,
) {
    let body = json!({ "emailAddress": address, "role": role });
    let answer = with_a_role(world, body).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
}

// Not asserted, as the TypeScript steps do not assert it, since it is what the scenario's `Then`
// is about.
/// Asks the control to take the role `role` away from the account for `address`.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "the role {string} is taken away from {string} through the control")]
async fn the_role_is_taken_away_through_the_control(
    world: &mut TestControlSite,
    role: String,
    address: String,
) {
    let body = json!({ "emailAddress": address, "role": role, "taken": true });
    world.answer = Some(with_a_role(world, body).await);
}

/// The control asked to give a role, or take one away, as `body` says, with the site's token.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
async fn with_a_role(world: &mut TestControlSite, body: Value) -> Answer {
    let token = world.token();
    world.asked = Some(ACCOUNTS_ROLE.to_owned());
    world
        .send(Method::POST, ACCOUNTS_ROLE, Some(&token), Some(body))
        .await
}

// Asserted where it sets a scenario up, where the TypeScript steps do not assert it, since a second
// Google account refused for want of a first would read as the refusal the scenario is about.
/// Has the control link the account for `address` to the Google account `subject`, and checks that
/// it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[given(
    expr = "the account for {string} is linked to the Google account {string} through the control"
)]
async fn the_account_has_been_linked_through_the_control(
    world: &mut TestControlSite,
    address: String,
    subject: String,
) {
    let answer = linked(world, &address, &subject).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
}

/// Asks the control to link the account for `address` to the Google account `subject`.
///
/// # Panics
///
/// As `linked` does: where no site was started, or the site was given no token.
#[when(
    expr = "the account for {string} is linked to the Google account {string} through the control"
)]
async fn the_account_is_linked_through_the_control(
    world: &mut TestControlSite,
    address: String,
    subject: String,
) {
    world.answer = Some(linked(world, &address, &subject).await);
}

/// The control asked to link the account for `address` to the Google account `subject`, with the
/// site's token.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
async fn linked(world: &mut TestControlSite, address: &str, subject: &str) -> Answer {
    let token = world.token();
    let body = json!({ "emailAddress": address, "subject": subject });
    world.asked = Some(ACCOUNTS_GOOGLE.to_owned());
    world
        .send(Method::POST, ACCOUNTS_GOOGLE, Some(&token), Some(body))
        .await
}

// Asserted, as the TypeScript steps assert it, since the email the scenario then looks for would
// be missing for a refusal as much as for a link not sent.
/// Has the control ask for the account for `address` to be forgotten, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[when(expr = "forgetting is asked for {string} through the control")]
async fn forgetting_is_asked_for_through_the_control(world: &mut TestControlSite, address: String) {
    let token = world.token();
    let body = json!({ "emailAddress": address });
    world.asked = Some(ACCOUNTS_ASKED_TO_FORGET.to_owned());
    let answer = world
        .send(
            Method::POST,
            ACCOUNTS_ASKED_TO_FORGET,
            Some(&token),
            Some(body),
        )
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
}

// Asserted, as the TypeScript steps assert it, since a scenario that says an account was forgotten
// says it of one that was.
/// Has the control forget the account for `address`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[given(expr = "the account for {string} is forgotten through the control")]
async fn forgotten_through_the_control(world: &mut TestControlSite, address: String) {
    let token = world.token();
    let body = json!({ "emailAddress": address });
    world.asked = Some(ACCOUNTS_FORGOTTEN.to_owned());
    let answer = world
        .send(Method::POST, ACCOUNTS_FORGOTTEN, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
}

// Not asserted, as the TypeScript steps do not assert it, since a scenario may ask for a session
// the site has none to give. The session given, where one is, is kept for the steps that ask
// whose it is, and for the profile page. With the token of a site given one, and with none where
// the site was given none, since a site given none is asked as any reader would ask it.
/// Asks the control for a session for `address`, and keeps the session it gives.
///
/// # Panics
///
/// Where no site was started, or the control answers that it made a session without giving one in
/// JSON.
#[given(expr = "a session for {string} is asked for")]
#[when(expr = "a session for {string} is asked for")]
async fn a_session_is_asked_for(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let body = json!({ "emailAddress": address });
    world.asked = Some(SESSIONS.to_owned());
    // Forgotten first, so that a session refused leaves none behind it to be asked about.
    world.session = None;
    let answer = world
        .send(Method::POST, SESSIONS, token.as_deref(), Some(body))
        .await;
    if answer.status == StatusCode::CREATED {
        let said: Value = serde_json::from_slice(&answer.body).expect("the answer is JSON");
        let session = said["session"]
            .as_str()
            .expect("the answer gives a session");
        world.session = Some(session.to_owned());
    }
    world.answer = Some(answer);
}

/// The profile page, which only a reader signed in is shown, asked as a browser holding `session`
/// as its cookie asks it, or holding none, as a browser the control gave no session holds none. The
/// site serves the public pages from the first time it is asked for one, with the reader told by
/// the session their cookie names, as the site tells it.
///
/// # Panics
///
/// Where no site was started, or `session` cannot be written in a cookie.
async fn the_profile_page_is_asked_for(world: &mut TestControlSite, session: Option<String>) {
    world.built().serve_the_public_pages();
    let mut request = Request::builder().method(Method::GET).uri(PROFILE_PATH);
    if let Some(session) = session {
        request = request.header(COOKIE, format!("{SESSION_COOKIE}={session}"));
    }
    let answer = world
        .asked_as_a_reader(request.body(Body::empty()).expect("a request"))
        .await;
    world.answer = Some(answer);
    world.asked = Some(PROFILE_PATH.to_owned());
}

/// Asks for the profile page as a browser holding the session the control gave.
///
/// # Panics
///
/// As `the_profile_page_is_asked_for` does: where no site was started.
#[when("the profile page is asked for with that session")]
async fn the_profile_page_is_asked_for_with_that_session(world: &mut TestControlSite) {
    let session = world.session.clone();
    the_profile_page_is_asked_for(world, session).await;
}

/// Asks for the profile page as a browser that holds no session.
///
/// # Panics
///
/// As `the_profile_page_is_asked_for` does: where no site was started.
#[when("the profile page is asked for with no session")]
async fn the_profile_page_is_asked_for_with_no_session(world: &mut TestControlSite) {
    the_profile_page_is_asked_for(world, None).await;
}

/// Sent somewhere else, by any of the ways a site sends a reader on, as the TypeScript step holds
/// it: where to is the profile page's to say, in its own feature.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer does not send the reader elsewhere.
#[then("the site sends the reader elsewhere")]
fn the_site_sends_the_reader_elsewhere(world: &mut TestControlSite) {
    let answer = world.answer();
    assert!(
        [
            StatusCode::FOUND,
            StatusCode::SEE_OTHER,
            StatusCode::TEMPORARY_REDIRECT,
            StatusCode::PERMANENT_REDIRECT,
        ]
        .contains(&answer.status),
        "{answer:?}"
    );
}

/// An account the control is asked to make, with nothing asserted of the answer, since the scenario
/// says what it is.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "an account for {string} is made through the control")]
async fn an_account_is_made_through_the_control(world: &mut TestControlSite, address: String) {
    let token = world.token();
    let body = json!({ "emailAddress": address });
    world.answer = Some(
        world
            .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(ACCOUNTS.to_owned());
}

/// The build the site names, as the control says it, kept with those asked before it.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`
/// naming the build in JSON.
async fn asked_for_the_build(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::GET, THE_BUILD, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("The control answers in JSON.");
    let named = said["build"]
        .as_str()
        .expect("The control names the build.")
        .to_owned();
    world.builds.push(named);
}

/// Asks the control which build the site is, and keeps the build it names.
///
/// # Panics
///
/// As `asked_for_the_build` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK` naming the build.
#[when("the build the site names is asked for")]
async fn the_build_is_asked_for(world: &mut TestControlSite) {
    asked_for_the_build(world).await;
}

/// Asks the control again which build the site is, and keeps the build it names beside the first.
///
/// # Panics
///
/// As `asked_for_the_build` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK` naming the build.
#[when("the build the site names is asked for again")]
async fn the_build_is_asked_for_again(world: &mut TestControlSite) {
    asked_for_the_build(world).await;
}

/// Tells the site through the control that it was deployed again, and checks that it was told.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[when("the site is told it was deployed again through the control")]
async fn the_site_is_told_it_was_deployed_again(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::POST, THE_BUILD, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// Checks that the second build the site named is not the first.
///
/// # Panics
///
/// Where the build was not asked for twice, or the two builds named are the same.
#[then("the build named is not the one named before")]
fn the_build_named_is_not_the_one_before(world: &mut TestControlSite) {
    let [before, now] = world.builds.as_slice() else {
        panic!("The build was not asked for twice: {:?}", world.builds);
    };
    assert_ne!(now, before);
}

/// Checks that the second build the site named is the first.
///
/// # Panics
///
/// Where the build was not asked for twice, or the two builds named are not the same.
#[then("the build named is the one named before")]
fn the_build_named_is_the_one_before(world: &mut TestControlSite) {
    let [before, now] = world.builds.as_slice() else {
        panic!("The build was not asked for twice: {:?}", world.builds);
    };
    assert_eq!(now, before);
}

/// Checks that the site answered that what it was asked to make was made.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `201 Created`.
#[then("the site answers that it was made")]
fn the_site_answers_that_it_was_made(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
}

/// An entry that says something, at a moment, at the severity the scenario names, as the TypeScript
/// step writes one, so that the severity is the one thing the entry can be refused for.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "a log entry of the severity {string} is written")]
async fn a_log_entry_of_the_severity_is_written(world: &mut TestControlSite, severity: String) {
    let token = world.token();
    let body = json!({
        "severity": severity,
        "message": "Something was said.",
        "writtenAt": "2031-03-04T05:06:07Z",
    });
    world.answer = Some(
        world
            .send(Method::POST, LOG_ENTRIES, Some(&token), Some(body))
            .await,
    );
    world.asked = Some(LOG_ENTRIES.to_owned());
}

/// With the token of a site given one, and the cookie written into the query of `path`, one of the
/// control's addresses for sessions, as a form's field is, as the TypeScript steps ask it.
///
/// # Panics
///
/// Where no site was started.
async fn asked_of_a_cookie(world: &mut TestControlSite, path: &str, cookie: &str) {
    let token = world.token.clone();
    let path = format!(
        "{path}?{}",
        url::form_urlencoded::Serializer::new(String::new())
            .append_pair("cookie", cookie)
            .finish()
    );
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

/// Asks the control whose the session with the cookie `cookie` is.
///
/// # Panics
///
/// As `asked_of_a_cookie` does: where no site was started.
async fn whose_session(world: &mut TestControlSite, cookie: &str) {
    asked_of_a_cookie(world, SESSIONS_ACCOUNT, cookie).await;
}

/// Asks the control whose the session it gave is.
///
/// # Panics
///
/// Where the control gave no session, or no site was started.
#[when("the account the session belongs to is asked for")]
async fn the_account_the_session_belongs_to(world: &mut TestControlSite) {
    let session = world.session.clone().expect("No session was given.");
    whose_session(world, &session).await;
}

/// Asks the control whether any session the site keeps holds the cookie of the session it gave.
///
/// # Panics
///
/// Where the control gave no session, or no site was started.
#[when("the sessions are asked whether any holds the session's cookie")]
async fn the_sessions_are_asked_whether_any_holds(world: &mut TestControlSite) {
    let session = world.session.clone().expect("No session was given.");
    asked_of_a_cookie(world, SESSIONS_HOLD, &session).await;
}

// Held to `false` itself, so that an answer that says nothing of holding is not read as one that
// says none holds it.
/// Checks that the control told that no session holds the cookie.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` saying in JSON that none
/// holds it.
#[then("none is told to hold it")]
fn none_is_told_to_hold_it(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer is JSON");
    assert_eq!(said.get("holds"), Some(&Value::Bool(false)), "{said}");
}

/// Asks the control whose a session the site never gave is.
///
/// # Panics
///
/// As `asked_of_a_cookie` does: where no site was started.
#[when("the account a made up session belongs to is asked for")]
async fn the_account_a_made_up_session_belongs_to(world: &mut TestControlSite) {
    whose_session(world, "made-up").await;
}

/// The account told, as the control's answer names it, or nothing where it names none.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` naming an account, or none,
/// in JSON.
fn account_told(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer is JSON");
    said.get("accountId")
        .cloned()
        .expect("the answer names an account, or none")
}

/// Held to the account's id as the control tells it when asked what the account is called, as the
/// TypeScript steps hold it.
///
/// # Panics
///
/// Where the control's answer is not `200 OK` naming an account, the control does not tell the id
/// of the account for `address`, or the two are not the same.
#[then(expr = "the account told is the account for {string}")]
async fn the_account_told_is(world: &mut TestControlSite, address: String) {
    let told = account_told(world);
    assert!(told.is_string(), "No account was told: {told}");
    let id = id_of(world, &address).await;
    assert_eq!(told, Value::String(id));
}

/// The id of the account for `address`, as the control tells it when asked what the account is
/// called, as the TypeScript steps find it. Asked without keeping the answer, which is the step's
/// that asks.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK` telling the account's id in
/// JSON.
async fn id_of(world: &mut TestControlSite, address: &str) -> String {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_NAMED, address);
    let named = world.ask(Method::GET, &path, token.as_deref()).await;
    assert_eq!(named.status, StatusCode::OK, "{named:?}");
    let said: Value = serde_json::from_slice(&named.body).expect("the answer is JSON");
    said["id"]
        .as_str()
        .expect("the answer gives an id")
        .to_owned()
}

/// Checks that the control told no account.
///
/// # Panics
///
/// As `account_told` does: where the control's answer is not `200 OK` naming an account, or none;
/// or where it names an account.
#[then("no account is told")]
fn no_account_is_told(world: &mut TestControlSite) {
    assert_eq!(account_told(world), Value::Null);
}

/// With the token of a site given one, and the address written into the query as `to`, as the
/// TypeScript steps ask it.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "the emails queued for {string} are asked for")]
async fn the_emails_queued_are_asked_for(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let query: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("to", &address)
        .finish();
    let path = format!("{EMAILS}?{query}");
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

// Not asserted, as the TypeScript steps do not assert it, since it is what the scenario's `Then` is
// about.
/// Tells the control that `times` askings for a way back in were made from `ip_address` `minutes`
/// minutes ago.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(
    expr = "{int} askings for a way back in from the address {string} are said to have been made {int} minutes ago"
)]
async fn askings_are_said_to_have_been_made(
    world: &mut TestControlSite,
    times: i64,
    ip_address: String,
    minutes: i64,
) {
    let token = world.token();
    let body = json!({ "ipAddress": ip_address, "times": times, "minutesAgo": minutes });
    world.asked = Some(ASKINGS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, ASKINGS, Some(&token), Some(body))
            .await,
    );
}

// Asserted, as the TypeScript steps assert it, since the email the scenario then looks for would
// be missing for a refusal as much as for a link not sent.
/// Has the control ask for a way back in to the account for `address`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[when(expr = "a way back in is asked for {string} through the control")]
async fn a_way_back_in_is_asked_for_through_the_control(
    world: &mut TestControlSite,
    address: String,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address });
    world.asked = Some(ACCOUNTS_WAY_BACK.to_owned());
    let answer = world
        .send(Method::POST, ACCOUNTS_WAY_BACK, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
}

/// Asks the control whether `password` is the password of the account for `address`.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(expr = "the password {string} is checked for {string}")]
async fn the_password_is_checked_for(
    world: &mut TestControlSite,
    password: String,
    address: String,
) {
    let token = world.token();
    let body = json!({ "emailAddress": address, "password": password });
    world.asked = Some(ACCOUNTS_PASSWORD.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, ACCOUNTS_PASSWORD, Some(&token), Some(body))
            .await,
    );
}

/// What the control said of a password. Its status is asserted, where the TypeScript steps read the
/// body alone, so that an account the control did not find fails as that and not as a field
/// missing.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` telling of a password in
/// JSON.
fn checked(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    serde_json::from_slice(&answer.body).expect("the answer tells of a password")
}

// Both asserted together, as the TypeScript step asserts them, since each is half of what the step
// says.
/// Checks that the control told the password matches and does not need making again.
///
/// # Panics
///
/// As `checked` does: where the control did not tell of a password; or where it told otherwise.
#[then("the password is told to match and not to need making again")]
fn the_password_is_told_to_match_and_not_to_need_making_again(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said, json!({ "matches": true, "remake": false }));
}

/// Checks that the control told the password matches and needs making again.
///
/// # Panics
///
/// As `checked` does: where the control did not tell of a password; or where it told otherwise.
#[then("the password is told to match and to need making again")]
fn the_password_is_told_to_match_and_to_need_making_again(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said, json!({ "matches": true, "remake": true }));
}

/// Checks that the control told the password does not match.
///
/// # Panics
///
/// As `checked` does: where the control did not tell of a password; or where it told that it
/// matches.
#[then("the password is told not to match")]
fn the_password_is_told_not_to_match(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said["matches"].as_bool(), Some(false), "{said}");
}

// Not asserted, as the TypeScript steps do not assert it, since it is what the scenario's `Then` is
// about.
/// Tells the control that `times` emails of the kind `kind` were written to `address` `minutes`
/// minutes ago.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when(
    expr = "{int} emails of the kind {string} are said to have been written to {string} {int} minutes ago"
)]
async fn emails_are_said_to_have_been_written(
    world: &mut TestControlSite,
    times: i64,
    kind: String,
    address: String,
    minutes: i64,
) {
    let token = world.token();
    let body = json!({
        "emailAddress": address,
        "kind": kind,
        "times": times,
        "minutesAgo": minutes,
    });
    world.asked = Some(EMAILS_WRITTEN.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, EMAILS_WRITTEN, Some(&token), Some(body))
            .await,
    );
}

// With the token of a site given one, and none for a site given none, as the clock is asked for,
// so that a site with no control is asked as any reader would ask it.
/// Asks the control to tell the API it may not read the events.
///
/// # Panics
///
/// Where no site was started.
#[when("the API is told it may not read the events")]
async fn the_api_is_told_it_may_not_read_the_events(world: &mut TestControlSite) {
    let token = world.token.clone();
    let body = json!({ "refused": true });
    world.asked = Some(API_READS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, API_READS, token.as_deref(), Some(body))
            .await,
    );
}

/// Nothing in the body, as the TypeScript step sends it, which names neither on nor a number of
/// minutes off.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when("database access is switched through the control saying nothing")]
async fn database_access_is_switched_saying_nothing(world: &mut TestControlSite) {
    switch_database_access(world, json!({})).await;
}

// Asserted here, where it is a Given, since a scenario that goes on from access that was never
// turned off would say nothing of turning it on.
/// Has the control turn database access off for `minutes` minutes, and checks that it did.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
#[given(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_has_been_turned_off(world: &mut TestControlSite, minutes: i64) {
    database_access_is_turned_off(world, minutes).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

// Not asserted here, since what the site answers a switch it cannot make is for a scenario's own
// Then.
/// Asks the control to turn database access off for `minutes` minutes.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_is_turned_off(world: &mut TestControlSite, minutes: i64) {
    switch_database_access(world, json!({ "minutes": minutes })).await;
}

/// Asks the control to turn database access on.
///
/// # Panics
///
/// As `switch_database_access` does: where no site was started, or the site was given no token.
#[when("database access is turned on through the control")]
async fn database_access_is_turned_on(world: &mut TestControlSite) {
    switch_database_access(world, json!({ "off": false })).await;
}

/// Asks the control to switch database access as `body` says.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
async fn switch_database_access(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    world.asked = Some(DATABASE_ACCESS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, DATABASE_ACCESS, Some(&token), Some(body))
            .await,
    );
}

/// A service taken down, or brought back, as the TypeScript steps send it, with the token as the
/// API's reads are told.
///
/// # Panics
///
/// Where no site was started.
async fn take_down(world: &mut TestControlSite, service: &str, down: bool) {
    let token = world.token.clone();
    let body = json!({ "service": service, "down": down });
    world.asked = Some(SERVICES.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, SERVICES, token.as_deref(), Some(body))
            .await,
    );
}

// Its status is asserted, where the TypeScript step reads the body alone, so that a call the
// control did not answer fails as that and not as a body that says nothing of access.
/// Checks that the control says database access is `which`.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`
/// saying in JSON that access is `which`.
#[then(regex = r"^the control says database access is (on|off)$")]
async fn the_control_says_database_access_is(world: &mut TestControlSite, which: String) {
    let token = world.token();
    let answer = world.ask(Method::GET, DATABASE_ACCESS, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of access");
    assert_eq!(said["off"].as_bool(), Some(which == "off"), "{said}");
}

/// Asks the control to take `service` down.
///
/// # Panics
///
/// As `take_down` does: where no site was started.
#[when(expr = "{string} is taken down")]
async fn is_taken_down(world: &mut TestControlSite, service: String) {
    take_down(world, &service, true).await;
}

/// Asks the control to bring `service` back.
///
/// # Panics
///
/// As `take_down` does: where no site was started.
#[when(expr = "{string} is brought back")]
async fn is_brought_back(world: &mut TestControlSite, service: String) {
    take_down(world, &service, false).await;
}

// With the token of a site given one, and none for a site given none, as the API's reads are told,
// so that a site with no control is asked as any reader would ask it.
/// Asks the control to have reCAPTCHA judge as `judgement` says.
///
/// # Panics
///
/// Where no site was started.
#[when(expr = "reCAPTCHA is told to judge {string}")]
async fn recaptcha_is_told_to_judge(world: &mut TestControlSite, judgement: String) {
    let token = world.token.clone();
    let body = json!({ "judgement": judgement });
    world.asked = Some(RECAPTCHA.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, RECAPTCHA, token.as_deref(), Some(body))
            .await,
    );
}

/// Asks the control for the tokens reCAPTCHA was asked to judge.
///
/// # Panics
///
/// Where no site was started.
#[when("the tokens reCAPTCHA has judged are asked for")]
async fn the_tokens_recaptcha_has_judged_are_asked_for(world: &mut TestControlSite) {
    let token = world.token.clone();
    world.asked = Some(RECAPTCHA_TOKENS.to_owned());
    world.answer = Some(
        world
            .ask(Method::GET, RECAPTCHA_TOKENS, token.as_deref())
            .await,
    );
}

// Its status is asserted, where the TypeScript step reads the body alone, as the emails told are,
// so that a call the control did not answer fails as that and not as a list missing.
/// Checks that the control told of no token reCAPTCHA was asked to judge.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` telling an empty list of
/// tokens in JSON.
#[then("no token is told")]
fn no_token_is_told(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of tokens");
    assert_eq!(said["tokens"], json!([]), "{said}");
}

/// The emails the control told of. Its status is asserted, where the TypeScript steps read the body
/// alone, so that a call the control did not answer fails as that and not as a list missing.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` telling a list of emails in
/// JSON.
fn emails_told(world: &TestControlSite) -> Vec<Value> {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of emails");
    said["emails"]
        .as_array()
        .cloned()
        .expect("a list of emails")
}

// Three assertions to one step, as the TypeScript step has them, since the step names one email of
// one kind with one link, and each is part of the one thing it says.
/// Checks that the control told of one email, of the kind `kind`, with a link in it.
///
/// # Panics
///
/// As `emails_told` does: where the control told no list of emails; or where it told of more or
/// fewer than one, or of one of another kind or with no link.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "one email of the kind {string} with a link is told")]
fn one_email_of_the_kind_with_a_link_is_told(world: &mut TestControlSite, kind: String) {
    let emails = emails_told(world);
    assert_eq!(emails.len(), 1, "{emails:?}");
    assert_eq!(
        emails[0]["kind"].as_str(),
        Some(kind.as_str()),
        "{emails:?}"
    );
    let link = emails[0]["link"].as_str().unwrap_or_default();
    assert!(!link.is_empty(), "{emails:?}");
}

/// Checks that the control told of no email.
///
/// # Panics
///
/// As `emails_told` does: where the control told no list of emails; or where it told of one.
#[then("no email is told")]
fn no_email_is_told(world: &mut TestControlSite) {
    let emails = emails_told(world);
    assert!(emails.is_empty(), "{emails:?}");
}

/// Checks that an email of the kind `kind` is among those the control told of.
///
/// # Panics
///
/// As `emails_told` does: where the control told no list of emails; or where none of them is of the
/// kind `kind`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an email of the kind {string} is among those told")]
fn an_email_of_the_kind_is_among_those_told(world: &mut TestControlSite, kind: String) {
    let emails = emails_told(world);
    assert!(
        emails
            .iter()
            .any(|email| email["kind"].as_str() == Some(kind.as_str())),
        "{emails:?}"
    );
}

/// What the control told of an account. Its status is asserted, where the TypeScript steps read the
/// body alone, so that an account the control did not find fails as that and not as a field
/// missing.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK` telling of an account in
/// JSON.
fn told(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    serde_json::from_slice(&answer.body).expect("the answer tells of an account")
}

/// Told as text, which an id always is, where the TypeScript step asks only that one is there.
///
/// # Panics
///
/// As `told` does: where the control did not tell of an account; or where it told no id as text.
#[then("an id is told")]
fn an_id_is_told(world: &mut TestControlSite) {
    let said = told(world);
    assert!(said["id"].as_str().is_some(), "{said}");
}

/// Checks that the control told the account is called `name`.
///
/// # Panics
///
/// As `told` does: where the control did not tell of an account; or where it told another name.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name told is {string}")]
fn the_name_told_is(world: &mut TestControlSite, name: String) {
    let said = told(world);
    assert_eq!(said["name"].as_str(), Some(name.as_str()), "{said}");
}

/// Checks that the control told the account is confirmed.
///
/// # Panics
///
/// As `told` does: where the control did not tell of an account; or where it did not tell that it
/// is confirmed.
#[then("the account is told to be confirmed")]
fn the_account_is_told_to_be_confirmed(world: &mut TestControlSite) {
    let said = told(world);
    assert_eq!(said["confirmed"].as_bool(), Some(true), "{said}");
}

/// Checks that the control told the account is not confirmed.
///
/// # Panics
///
/// As `told` does: where the control did not tell of an account; or where it did not tell that it
/// is not confirmed.
#[then("the account is told not to be confirmed")]
fn the_account_is_told_not_to_be_confirmed(world: &mut TestControlSite) {
    let said = told(world);
    assert_eq!(said["confirmed"].as_bool(), Some(false), "{said}");
}

/// `path` asking about `address`, written into the query as a form's field is.
fn with_the_address(path: &str, address: &str) -> String {
    let query: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("emailAddress", address)
        .finish();
    format!("{path}?{query}")
}

/// Checks that the control counted `count` failures to sign in.
///
/// # Panics
///
/// As `counted` does: where nothing was asked of the site or its answer is not JSON; or where it is
/// not a count of `count`.
#[then(regex = r"^(\d+) failures? (?:is|are) counted$")]
fn failures_are_counted(world: &mut TestControlSite, count: i64) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(count), "{said}");
}

/// Checks that the site's database keeps no failed sign in.
///
/// # Panics
///
/// As `kept_in` does: where no site was started; or where a failed sign in is kept.
#[then("the site has kept no failed sign in")]
async fn the_site_has_kept_no_failed_sign_in(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "failed_sign_ins").await, 0);
}

/// Checks that the help's search state still has its one row.
///
/// # Panics
///
/// As `kept_in` does: where no site was started; or where the help's search state does not have one
/// row.
#[then("the help is still searchable")]
async fn the_help_is_still_searchable(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "help_search_state").await, 1);
}

// Not asserted here: the scenario asks for the clock next, which is what its Then reads, so this
// answer is set aside unread, and what putting the clock back does is held by what the clock then
// tells.
/// Asks the control to put the clock back to the machine's.
///
/// # Panics
///
/// Where no site was started, or the site was given no token.
#[when("the clock is put back")]
async fn the_clock_is_put_back(world: &mut TestControlSite) {
    let token = world.token();
    world.answer = Some(world.ask(Method::DELETE, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Within some seconds, since the clock goes on while the scenario runs.
/// Checks that the clock the control told reads within `seconds` seconds of `moment`.
///
/// # Panics
///
/// Where a moment in the feature cannot be read, or, as `the_clock_reads_within` does, where the
/// control did not tell the clock's time or told one further from `moment`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the clock reads a time within {int} seconds of {string}")]
fn the_clock_reads_a_time_within_seconds_of(
    world: &mut TestControlSite,
    seconds: i64,
    moment: String,
) {
    let moment: Timestamp = moment.parse().expect("the scenario names a moment");
    the_clock_reads_within(world, seconds, moment);
}

// Within some seconds, since the clock goes on while the scenario runs; and of now as the machine
// tells it, since a clock put back is the machine's.
/// Checks that the clock the control told reads within `seconds` seconds of now.
///
/// # Panics
///
/// As `the_clock_reads_within` does: where the control did not tell the clock's time, or told one
/// further from now.
#[then(expr = "the clock reads a time within {int} seconds of now")]
fn the_clock_reads_a_time_within_seconds_of_now(world: &mut TestControlSite, seconds: i64) {
    the_clock_reads_within(world, seconds, Timestamp::now());
}

// One for both Thens, as the TypeScript steps share theirs, since the two differ only in the moment
// the clock is held to.
/// Checks that the clock the control told reads within `seconds` seconds of `moment`.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not `200 OK` telling a moment in JSON, or the
/// moment told is more than `seconds` seconds from `moment`.
fn the_clock_reads_within(world: &TestControlSite, seconds: i64, moment: Timestamp) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the clock's answer is JSON");
    let told: Timestamp = said["now"]
        .as_str()
        .expect("the clock's answer says what time it is")
        .parse()
        .expect("the clock's answer is a moment");
    assert!(
        told.duration_since(moment).abs() <= SignedDuration::from_secs(seconds),
        "The clock reads {told}, not within {seconds} seconds of {moment}."
    );
}

/// Answered as an address the site has nothing at is answered, the same in all it says, so that
/// nothing in the answer tells whoever asked that the control is there. What the site answers for
/// such an address is asked here, of the same site, as what the answer is held to.
///
/// The page for an address that is not there says which address it was, as the address its forms
/// for the theme and the language return to (`errors.rs`, `layout.rs`), so the one difference
/// allowed is that: the address the scenario asked where the page names the one it was held to, and
/// the length of the body that follows from it. Every other byte, every other header and the status
/// are the same, or the answer is not that of a page that is not there.
///
/// # Panics
///
/// Where nothing was asked of the site, no site was started, the site does not answer
/// `404 Not Found` with a page that names the address it was asked, or the answer differs from that
/// page in anything but the address and the length that follows from it.
#[then("the site answers that there is no such page")]
async fn the_site_answers_that_there_is_no_such_page(world: &mut TestControlSite) {
    let asked = world.asked.clone().expect("Nothing was asked of the site.");
    let not_there = world.ask(Method::GET, NOT_THERE, None).await;
    assert_eq!(not_there.status, StatusCode::NOT_FOUND, "{not_there:?}");
    let page = String::from_utf8(not_there.body.to_vec()).expect("the page is text");
    assert!(
        page.contains(&escape(NOT_THERE)),
        "The page for {NOT_THERE} does not name it, so what it is held to has changed: {page}"
    );
    let body = Bytes::from(page.replace(&escape(NOT_THERE), &escape(&asked)));
    let mut headers = not_there.headers;
    if headers.contains_key(CONTENT_LENGTH) {
        headers.insert(CONTENT_LENGTH, HeaderValue::from(body.len()));
    }
    let expected = Answer {
        status: not_there.status,
        headers,
        body,
    };
    assert_eq!(world.answer(), &expected);
}

/// Checks that the site's answer is `200 OK`.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `200 OK`.
#[then("the site answers that it is fine")]
fn the_site_answers_that_it_is_fine(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

/// Checks that the site's answer is `400 Bad Request`.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `400 Bad Request`.
#[then("the site answers that the request was wrong")]
fn the_site_answers_that_the_request_was_wrong(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{answer:?}");
}

/// The code alone, as a refusal is held to it (`AI.md` section 3), from the body the control
/// answers a refusal with.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer does not say the code `code` in JSON.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the code it answers with is {string}")]
fn the_code_it_answers_with_is(world: &mut TestControlSite, code: String) {
    let answer = world.answer();
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer says a code");
    assert_eq!(said["code"].as_str(), Some(code.as_str()), "{said}");
}

/// Checks that the site refused to start.
///
/// # Panics
///
/// Where the site started.
#[then("the site refuses to start")]
fn the_site_refuses_to_start(world: &mut TestControlSite) {
    assert!(world.refusal.is_some(), "The site started.");
}

/// By the setting's name, as the TypeScript site's refusal is held to it: the refusal is read by
/// whoever left the token in the settings, and it is the setting they have to find.
///
/// # Panics
///
/// Where the site started, or its refusal does not name `TEST_CONTROL_TOKEN`.
#[then("the refusal names the token")]
fn the_refusal_names_the_token(world: &mut TestControlSite) {
    let refusal = world.refusal.as_deref().expect("The site started.");
    assert!(refusal.contains("TEST_CONTROL_TOKEN"), "{refusal}");
}

/// The control asked to do what `body` says at `path`, with the site's token where it was given one
/// and with none where it was given none, as any reader would ask it. Not asserted, since a step
/// that asserts says so itself.
///
/// # Panics
///
/// Where no site was started.
async fn controlled(world: &mut TestControlSite, path: &str, body: Value) {
    let token = world.token.clone();
    let answer = world
        .send(Method::POST, path, token.as_deref(), Some(body))
        .await;
    world.answer = Some(answer);
    world.asked = Some(path.to_owned());
}

/// What the control answered, held to have been `status`, as the TypeScript steps hold what sets a
/// scenario up, since what the scenario goes on to do is done to what was made.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not `status`.
fn answered_with(world: &TestControlSite, status: StatusCode) {
    let answer = world.answer();
    assert_eq!(answer.status, status, "{answer:?}");
}

/// The id the control told of what it made last.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer tells no id in JSON.
fn told_id(world: &TestControlSite) -> String {
    let told: Value = serde_json::from_slice(&world.answer().body).expect("the answer as JSON");
    told["id"].as_str().expect("an id told").to_owned()
}

/// What the control's last answer told, read as JSON.
///
/// # Panics
///
/// Where nothing was asked of the site, or its answer is not JSON.
fn read_whole(world: &TestControlSite) -> Value {
    serde_json::from_slice(&world.answer().body).expect("the answer as JSON")
}

/// The tournament the control made, by its id, which every call about what is in it names.
fn the_tournament(world: &TestControlSite) -> Value {
    world.tournament.clone().map_or(Value::Null, Value::from)
}

/// The block the control added last, by its id.
fn the_block(world: &TestControlSite) -> Value {
    world.block.clone().map_or(Value::Null, Value::from)
}

/// The player called `name`, by the id it was given in the tournament.
fn in_the_tournament(world: &TestControlSite, name: &str) -> Value {
    world
        .players
        .get(name)
        .map_or(Value::Null, |played| Value::from(played.tournament.clone()))
}

/// The player called `name`, by the id it was given when entered in the block.
fn in_the_block(world: &TestControlSite, name: &str) -> Value {
    world
        .players
        .get(name)
        .and_then(|played| played.entered.clone())
        .map_or(Value::Null, Value::from)
}

/// The team called `name`, by its id.
fn the_team(world: &TestControlSite, name: &str) -> Value {
    world
        .teams
        .iter()
        .find(|(each, _)| each == name)
        .map_or(Value::Null, |(_, id)| Value::from(id.clone()))
}

// Asserted, as the TypeScript step asserts it, since what is added to the tournament after is
// added to this one.
/// Has the control make a golf croquet tournament called `name` with `manager` its manager, and
/// keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a golf croquet tournament called {string} through the control"
)]
async fn a_golf_croquet_tournament_is_made(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    tournament_of(world, &manager, a_tournament_of(&name, "gc", "Standard")).await;
}

/// Has the control make a tournament called `name`, played by teams, with `manager` its manager,
/// and keeps it.
///
/// # Panics
///
/// As `tournament_of` does: where no site was started, or the control's answer is not `201 Created`
/// telling the tournament's id and address.
#[given(
    expr = "{string} is made the manager of a tournament called {string} played by teams through the control"
)]
async fn a_tournament_of_teams_is_made(world: &mut TestControlSite, manager: String, name: String) {
    tournament_of(world, &manager, a_tournament_of(&name, "ac", "Teams")).await;
}

/// A tournament made as `tournament` says, for `manager`, and held to have been made.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the tournament's
/// id and address in JSON.
async fn tournament_of(world: &mut TestControlSite, manager: &str, tournament: Value) {
    let body = json!({ "manager": manager, "tournament": tournament });
    controlled(world, TOURNAMENTS, body).await;
    answered_with(world, StatusCode::CREATED);
    let made = read_whole(world);
    world.tournament = Some(made["id"].as_str().expect("an id told").to_owned());
    world.address = Some(
        made["address"]
            .as_str()
            .expect("an address told")
            .to_owned(),
    );
}

// Not asserted, since whether it was added is the scenario's own Then, and named by no tournament
// where none was made, as the TypeScript step names it.
/// Asks the control to add the block `name` to the tournament, and keeps the block where it was
/// added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the block was added without telling its
/// id in JSON.
#[given(expr = "the block {string} is added to the tournament through the control")]
#[when(expr = "the block {string} is added to the tournament through the control")]
async fn the_block_is_added(world: &mut TestControlSite, name: String) {
    let tournament = world
        .tournament
        .clone()
        .unwrap_or_else(|| "no-tournament".to_owned());
    let body = json!({ "manager": MANAGER, "tournament": tournament, "name": name });
    controlled(world, BLOCKS, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.block = Some(told_id(world));
    }
}

/// Has the control add the block `name`, played as Advantage, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} played as Advantage is added to the tournament through the control"
)]
async fn the_block_played_as_advantage_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "advantage": true })).await;
}

/// Has the control add the block `name`, with draws allowed, and keeps it.
///
/// # Panics
///
/// As `a_block_by_its_rules` does: where no site was started, or the control's answer is not
/// `201 Created` telling the block's id.
#[given(
    expr = "the block {string} with draws allowed is added to the tournament through the control"
)]
async fn the_block_with_draws_allowed_is_added(world: &mut TestControlSite, name: String) {
    a_block_by_its_rules(world, &name, json!({ "drawsAllowed": true })).await;
}

/// A block called `name` played by the rules `rules` says, held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the block's id
/// in JSON.
async fn a_block_by_its_rules(world: &mut TestControlSite, name: &str, rules: Value) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": name,
        "rules": rules,
    });
    controlled(world, BLOCKS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

/// Has the control add the blocks `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// block's id in JSON.
#[given(expr = "the blocks {string} and {string} are added through the control")]
async fn the_blocks_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let body = json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": name });
        controlled(world, BLOCKS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.blocks.insert(name, id);
    }
}

/// Has the control move the block `name` up, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the block {string} is moved up through the control")]
async fn the_block_is_moved_up(world: &mut TestControlSite, name: String) {
    let competition = world.blocks.get(&name).cloned();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": competition,
        "direction": "up",
    });
    controlled(world, COMPETITIONS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Each added to the tournament and entered in the block, and held to have been both.
///
/// # Panics
///
/// Where no site was started, or the control's answer to adding or entering either player is not
/// `201 Created` telling an id in JSON.
#[given(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
#[when(
    expr = "the players {string} and {string} are added and entered in the block through the control"
)]
async fn the_players_are_added_and_entered(
    world: &mut TestControlSite,
    first: String,
    second: String,
) {
    for name in [first, second] {
        let tournament_player = a_player_is_added(world, &name).await;
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "competition": the_block(world),
            "player": tournament_player,
        });
        controlled(world, ENTERED, body).await;
        answered_with(world, StatusCode::CREATED);
        let entered = told_id(world);
        world.players.insert(
            name,
            Played {
                tournament: tournament_player,
                entered: Some(entered),
            },
        );
    }
}

/// Has the control add the players `first` and `second` to the tournament, and keeps each by its
/// name.
///
/// # Panics
///
/// As `a_player_is_added` does: where no site was started, or the control's answer is not
/// `201 Created` telling the player's id.
#[given(expr = "the players {string} and {string} are added through the control")]
async fn the_players_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let tournament = a_player_is_added(world, &name).await;
        world.players.insert(
            name,
            Played {
                tournament,
                entered: None,
            },
        );
    }
}

/// A player called `name` added to the tournament, held to have been added, and the id it was
/// given.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the player's id
/// in JSON.
async fn a_player_is_added(world: &mut TestControlSite, name: &str) -> String {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": { "name": name },
    });
    controlled(world, PLAYERS, body).await;
    answered_with(world, StatusCode::CREATED);
    told_id(world)
}

// Not asserted, since what the site answers is the scenario's own Then where it is a When, and
// the game is kept to be withdrawn or archived where it was added.
/// Asks the control to add a game Ann won from Bea `winner` to `loser` in the block, and keeps the
/// game where it was added.
///
/// # Panics
///
/// Where no site was started, or the control answers that the game was added without telling its id
/// in JSON.
#[given(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
#[when(expr = "Ann is made to have beaten Bea {int} to {int} in the block through the control")]
async fn ann_beat_bea(world: &mut TestControlSite, winner: u32, loser: u32) {
    let body = a_game(world, winner, loser);
    controlled(world, GAMES, body).await;
    if world.answer().status == StatusCode::CREATED {
        world.game = Some(told_id(world));
    }
}

/// Added at the moment `at`, which the site is told, and held to have been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} to {int} in the block at {string} through the control"
)]
async fn ann_beat_bea_at(world: &mut TestControlSite, winner: u32, loser: u32, at: String) {
    let mut body = a_game(world, winner, loser);
    body["at"] = Value::from(at);
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Each side said as the hoops it made of its target, as an Advantage game is, and held to have
/// been added.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[given(
    expr = "Ann is made to have beaten Bea {int} of {int} to {int} of {int} in the block through the control"
)]
async fn ann_beat_bea_by_advantage(
    world: &mut TestControlSite,
    winner_hoops: u32,
    winner_target: u32,
    loser_hoops: u32,
    loser_target: u32,
) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerHoops": winner_hoops,
        "winnerTarget": winner_target,
        "loser": in_the_block(world, "Bea"),
        "loserHoops": loser_hoops,
        "loserTarget": loser_target,
    });
    controlled(world, GAMES, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// A game Ann won from Bea in the block, each score written as the dialog writes it.
fn a_game(world: &TestControlSite, winner: u32, loser: u32) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": in_the_block(world, "Ann"),
        "winnerScore": winner.to_string(),
        "loser": in_the_block(world, "Bea"),
        "loserScore": loser.to_string(),
    })
}

/// Between two made-up players, which no block has.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a game between two players who are not in the block is added through the control")]
async fn a_game_between_players_not_in_the_block(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "winner": "11111111-1111-4111-8111-111111111111",
        "winnerScore": "26",
        "loser": "22222222-2222-4222-8222-222222222222",
        "loserScore": "20",
    });
    controlled(world, GAMES, body).await;
}

/// Has the control withdraw the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is withdrawn through the control")]
async fn the_score_is_withdrawn(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_WITHDRAWN, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control archive the score of the game it added, and checks that it did.
///
/// # Panics
///
/// Where no game was added, no site was started, or the control's answer is not `200 OK`.
#[when("the score is archived through the control")]
async fn the_score_is_archived(world: &mut TestControlSite) {
    let body = the_game(world);
    controlled(world, GAMES_ARCHIVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// The game the control added last, named as withdrawing or archiving it names it.
///
/// # Panics
///
/// Where the control added no game.
fn the_game(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "game": world.game.clone().expect("No game was added."),
    })
}

/// Asks the control to withdraw Bea from the block.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("Bea is withdrawn from the block through the control")]
async fn bea_is_withdrawn(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, WITHDRAWN, body).await;
}

/// Has the control move Bea up in the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is moved up in the block through the control")]
async fn bea_is_moved_up_in_the_block(world: &mut TestControlSite) {
    let mut body = bea_in_the_block(world);
    body["direction"] = Value::from("up");
    controlled(world, ENTERED_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control remove Bea from the block, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when("Bea is removed from the block through the control")]
async fn bea_is_removed(world: &mut TestControlSite) {
    let body = bea_in_the_block(world);
    controlled(world, REMOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control give Ann a carry forward of `wins` match wins, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "Ann is given a carry forward of {int} match wins through the control")]
async fn ann_is_given_a_carry_forward(world: &mut TestControlSite, wins: u32) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Ann"),
        "counts": { "matchWins": wins },
    });
    controlled(world, CARRIED_FORWARD, body).await;
    answered_with(world, StatusCode::OK);
}

/// Bea as the block knows her.
fn bea_in_the_block(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": in_the_block(world, "Bea"),
    })
}

/// Asks the control to archive the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given("the block is archived through the control")]
#[when("the block is archived through the control")]
async fn the_block_is_archived(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_ARCHIVED, body).await;
}

/// Asks the control to restore the block it added.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("the block is restored through the control")]
async fn the_block_is_restored(world: &mut TestControlSite) {
    let body = the_block_named(world);
    controlled(world, COMPETITIONS_RESTORED, body).await;
}

/// The block the control added last, named as archiving or restoring it names it.
fn the_block_named(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
    })
}

/// Has the control add the teams `first` and `second`, each short named by the first three letters
/// of its name, and keeps each by its name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// team's id in JSON.
#[given(expr = "the teams {string} and {string} are added through the control")]
#[when(expr = "the teams {string} and {string} are added through the control")]
async fn the_teams_are_added(world: &mut TestControlSite, first: String, second: String) {
    for name in [first, second] {
        let short_name: String = name.chars().take(3).collect::<String>().to_uppercase();
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "team": { "name": name, "shortName": short_name },
        });
        controlled(world, TEAMS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.teams.push((name, id));
    }
}

/// Has the control add a player to the team `team`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[when(expr = "a player is added to the team {string} through the control")]
async fn a_player_is_added_to_the_team(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "player": { "name": "Kim Keeper" },
    });
    controlled(world, TEAM_PLAYERS, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Has the control add the players `first` and `second` to the team `team`, and keeps each by its
/// name.
///
/// # Panics
///
/// Where no site was started, or the control's answer to either is not `201 Created` telling the
/// player's id in JSON.
#[given(
    expr = "the players {string} and {string} are added to the team {string} through the control"
)]
async fn the_players_are_added_to_the_team(
    world: &mut TestControlSite,
    first: String,
    second: String,
    team: String,
) {
    for name in [first, second] {
        let body = json!({
            "manager": MANAGER,
            "tournament": the_tournament(world),
            "team": the_team(world, &team),
            "player": { "name": name },
        });
        controlled(world, TEAM_PLAYERS, body).await;
        answered_with(world, StatusCode::CREATED);
        let id = told_id(world);
        world.team_players.insert(name, id);
    }
}

/// Added with one expected match, and then given `expected` of them, both held to have been done,
/// as the TypeScript step does both.
///
/// # Panics
///
/// Where two teams were not added, no site was started, the control's answer to adding the test is
/// not `201 Created` telling its id in JSON, or its answer to changing it is not `200 OK`.
#[when(
    expr = "a test between the two teams is added and given {int} expected matches through the control"
)]
async fn a_test_is_added_and_changed(world: &mut TestControlSite, expected: u32) {
    let teams: Vec<String> = world.teams.iter().map(|(_, id)| id.clone()).collect();
    let [first, second, ..] = teams.as_slice() else {
        panic!("Two teams were not added.");
    };
    let mut test = json!({
        "firstTeam": first,
        "secondTeam": second,
        "starts": "2026-10-03",
        "finishes": "2026-10-03",
        "expectedMatches": 1,
        "bestOf": 1,
    });
    let body = json!({ "manager": MANAGER, "tournament": the_tournament(world), "test": test });
    controlled(world, TESTS, body).await;
    answered_with(world, StatusCode::CREATED);
    let id = told_id(world);
    test["expectedMatches"] = Value::from(expected);
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "id": id,
        "test": test,
    });
    controlled(world, TESTS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control give the team `team` the short name `short`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the team {string} is given the short name {string} through the control")]
async fn the_team_is_given_a_short_name(world: &mut TestControlSite, team: String, short: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "details": { "name": team, "shortName": short },
    });
    controlled(world, TEAMS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to archive the team `team`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "the team {string} is archived through the control")]
async fn the_team_is_archived(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
    });
    controlled(world, TEAMS_ARCHIVED, body).await;
}

/// Has the control move the team `team` up, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the team {string} is moved up through the control")]
async fn the_team_is_moved_up(world: &mut TestControlSite, team: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, &team),
        "direction": "up",
    });
    controlled(world, TEAMS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Has the control move the player `player` of the team `team` up, and checks that it did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the player {string} of the team {string} is moved up through the control")]
async fn the_team_player_is_moved_up(world: &mut TestControlSite, player: String, team: String) {
    let more = json!({ "direction": "up" });
    to_a_team_player(world, TEAM_PLAYERS_MOVED, &team, &player, more).await;
}

/// Has the control rename the player `player` of the team `team` to `renamed`, and checks that it
/// did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(
    expr = "the player {string} of the team {string} is renamed to {string} through the control"
)]
async fn the_team_player_is_renamed(
    world: &mut TestControlSite,
    player: String,
    team: String,
    renamed: String,
) {
    let more = json!({ "details": { "name": renamed } });
    to_a_team_player(world, TEAM_PLAYERS_UPDATED, &team, &player, more).await;
}

/// Has the control archive the player `player` of the team `team`, and checks that it did.
///
/// # Panics
///
/// As `to_a_team_player` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the player {string} of the team {string} is archived through the control")]
async fn the_team_player_is_archived(world: &mut TestControlSite, player: String, team: String) {
    to_a_team_player(world, TEAM_PLAYERS_ARCHIVED, &team, &player, json!({})).await;
}

/// The team's player called `player` changed at `path` as `more` says, held to have been changed.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
async fn to_a_team_player(
    world: &mut TestControlSite,
    path: &str,
    team: &str,
    player: &str,
    more: Value,
) {
    let mut body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "team": the_team(world, team),
        "player": world.team_players.get(player).cloned(),
    });
    if let (Value::Object(body), Value::Object(more)) = (&mut body, more) {
        body.extend(more);
    }
    controlled(world, path, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to archive the player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "{string} is archived through the control")]
async fn a_player_is_archived(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
    });
    controlled(world, PLAYERS_ARCHIVED, body).await;
}

/// Has the control move the player `name` up in the tournament, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is moved up in the tournament through the control")]
async fn a_player_is_moved_up(world: &mut TestControlSite, name: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "direction": "up",
    });
    controlled(world, PLAYERS_MOVED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Known by the new name from then on, as the TypeScript step knows it.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is renamed to {string} through the control")]
async fn a_player_is_renamed(world: &mut TestControlSite, name: String, renamed: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "details": { "name": renamed },
    });
    controlled(world, PLAYERS_UPDATED, body).await;
    answered_with(world, StatusCode::OK);
    if let Some(played) = world.players.get(&name).cloned() {
        world.players.insert(renamed, played);
    }
}

/// Has the control pair the players `first` and `second`, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} and {string} are paired through the control")]
async fn two_players_are_paired(world: &mut TestControlSite, first: String, second: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "first": in_the_tournament(world, &first),
        "second": in_the_tournament(world, &second),
    });
    controlled(world, PAIRS, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to change the world ranking name of the player `name` to `to`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(expr = "the world ranking name of {string} is changed to {string} through the control")]
async fn the_world_ranking_name_is_changed(world: &mut TestControlSite, name: String, to: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "player": in_the_tournament(world, &name),
        "name": to,
    });
    controlled(world, WORLD_RANKING_NAMES, body).await;
}

/// Has the control make `address` a manager of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a manager of the tournament through the control")]
async fn made_a_manager(world: &mut TestControlSite, address: String) {
    made_a(world, MANAGERS, &address).await;
}

/// Has the control make `address` a scorer of the tournament, and checks that it did.
///
/// # Panics
///
/// As `made_a` does: where no site was started, or the control's answer is not `200 OK`.
#[when(expr = "{string} is made a scorer of the tournament through the control")]
async fn made_a_scorer(world: &mut TestControlSite, address: String) {
    made_a(world, SCORERS, &address).await;
}

/// The account for `address` made one of those `path` makes, and held to have been made one.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `200 OK`.
async fn made_a(world: &mut TestControlSite, path: &str, address: &str) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "emailAddress": address,
    });
    controlled(world, path, body).await;
    answered_with(world, StatusCode::OK);
}

/// With a round for each halving of its places, each the best of one, as the TypeScript step adds
/// it, and held to have been added.
///
/// # Panics
///
/// Where the knockout is of no places, no site was started, or the control's answer is not
/// `201 Created` telling the knockout's id in JSON.
#[when(expr = "a knockout of {int} places is added through the control")]
#[given(expr = "a knockout of {int} places is added through the control")]
async fn a_knockout_is_added(world: &mut TestControlSite, places: u32) {
    let rounds: Vec<u32> = (0..places.ilog2()).map(|_| 1).collect();
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Knockout A",
        "places": places,
        "rounds": rounds,
    });
    controlled(world, KNOCKOUTS, body).await;
    answered_with(world, StatusCode::CREATED);
    world.block = Some(told_id(world));
}

// The bye is the tournament player no tournament has, as the TypeScript step names it.
/// Has the control enter a bye in the knockout, and checks that it did.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created`.
#[when("a bye is entered in the knockout through the control")]
async fn a_bye_is_entered(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "competition": the_block(world),
        "player": "tournament-player/00000000-0000-0000-0000-000000000000",
    });
    controlled(world, ENTERED, body).await;
    answered_with(world, StatusCode::CREATED);
}

/// Asks the control to add a Swiss to the tournament.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a Swiss is added through the control")]
async fn a_swiss_is_added(world: &mut TestControlSite) {
    let body =
        json!({ "manager": MANAGER, "tournament": the_tournament(world), "name": "Swiss A" });
    controlled(world, SWISSES, body).await;
}

/// Asks the control to add a losers knockout of the knockout's first round.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when("a losers knockout of the first round of the knockout is added through the control")]
async fn a_losers_knockout_is_added(world: &mut TestControlSite) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "name": "Losers A",
        "from": the_block(world),
        "round": 0,
    });
    controlled(world, LOSERS_KNOCKOUTS, body).await;
}

// Not asserted, since what the page says is the scenario's own Then.
/// Asks for the tournament's own page, at the address the control told.
///
/// # Panics
///
/// As `the_tournaments_page` does: where no tournament was made, or no site was started.
#[when("the tournament's page is asked for")]
async fn the_tournaments_page_is_asked_for(world: &mut TestControlSite) {
    let answer = the_tournaments_page(world).await;
    world.asked = world.address.as_ref().map(|address| format!("/{address}"));
    world.answer = Some(answer);
}

/// Checks that the tournament's page says `words`.
///
/// # Panics
///
/// Where nothing was asked of the site, or the page does not say `words`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's page says {string}")]
fn the_tournaments_page_says(world: &mut TestControlSite, words: String) {
    let page = String::from_utf8_lossy(&world.answer().body).into_owned();
    assert!(page.contains(&words), "The page does not say {words}.");
}

/// Has the control add the note called `title` saying `description`, and keeps it.
///
/// # Panics
///
/// Where no site was started, or the control's answer is not `201 Created` telling the note's id in
/// JSON.
#[given(expr = "a note called {string} saying {string} is added through the control")]
async fn a_note_is_added(world: &mut TestControlSite, title: String, description: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "title": title,
        "description": description,
    });
    controlled(world, NOTES, body).await;
    answered_with(world, StatusCode::CREATED);
    world.note = Some(told_id(world));
}

/// Has the control edit the note to be called `title` saying `description`, and checks that it did.
///
/// # Panics
///
/// Where no note was added, no site was started, or the control's answer is not `200 OK`.
#[when(expr = "the note is edited to be called {string} saying {string} through the control")]
async fn the_note_is_edited(world: &mut TestControlSite, title: String, description: String) {
    let mut body = the_note(world);
    body["title"] = Value::from(title);
    body["description"] = Value::from(description);
    controlled(world, NOTES_EDITED, body).await;
    answered_with(world, StatusCode::OK);
}

/// Asks the control to delete the note it added.
///
/// # Panics
///
/// Where no note was added, or no site was started.
#[when("the note is deleted through the control")]
async fn the_note_is_deleted(world: &mut TestControlSite) {
    let body = the_note(world);
    controlled(world, NOTES_DELETED, body).await;
}

/// The note the control added, named as editing or deleting it names it.
///
/// # Panics
///
/// Where the control added no note.
fn the_note(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": the_tournament(world),
        "note": world.note.clone().expect("No note was added."),
    })
}

// Asked with the site's token, and asserted, as the TypeScript steps assert what they ask, since
// what the scenario then says is said of what was told.
/// Asks the control for what `path` tells, and keeps the answer.
///
/// # Panics
///
/// Where no site was started, the site was given no token, or the control's answer is not `200 OK`.
async fn asked_of_the_control(world: &mut TestControlSite, path: String) {
    let token = world.token();
    let answer = world.ask(Method::GET, &path, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(path);
}

/// `path` with the field `name` of its query saying `value`, written as a form's field is.
fn with_the_field(path: &str, name: &str, value: &str) -> String {
    format!(
        "{path}?{}",
        url::form_urlencoded::Serializer::new(String::new())
            .append_pair(name, value)
            .finish()
    )
}

/// Asks the control what the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("what the tournament holds is asked for")]
async fn what_the_tournament_holds_is_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(TOURNAMENTS_KEPT, "id", &id)).await;
}

/// The first block among what the tournament was told to hold, as the TypeScript step finds it.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not JSON or tells of no block with an id, or,
/// as `asked_of_the_control` does, where the site was given no token or the control's answer is not
/// `200 OK`.
#[when("the games of the block are asked for")]
async fn the_games_of_the_block_are_asked_for(world: &mut TestControlSite) {
    let held = read_whole(world);
    let block = held["competitions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|each| each["kind"] == "block")
        .expect("The tournament holds no block.");
    let id = block["id"].as_str().expect("an id told").to_owned();
    asked_of_the_control(world, with_the_field(COMPETITIONS_KEPT, "id", &id)).await;
}

/// Asks the control for the notes the tournament it made holds.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[when("the notes the tournament holds are asked for")]
async fn the_notes_are_asked_for(world: &mut TestControlSite) {
    let id = world.tournament.clone().unwrap_or_default();
    asked_of_the_control(world, with_the_field(NOTES_KEPT, "id", &id)).await;
}

/// Checks that the control told of the block `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string}")]
fn it_is_told_to_hold_the_block(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions
            .iter()
            .any(|each| each["name"] == name.as_str() && each["kind"] == "block"),
        "{held}"
    );
}

/// Checks that the control told of the block `name`, played as Advantage.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no block called `name` played as Advantage.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the block {string} played as Advantage")]
fn it_is_told_to_hold_the_block_played_as_advantage(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let competitions = held["competitions"].as_array().cloned().unwrap_or_default();
    assert!(
        competitions.iter().any(|each| each["name"] == name.as_str()
            && each["kind"] == "block"
            && each["rules"]["advantage"] == true),
        "{held}"
    );
}

/// Checks that the control told of the player `name`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no player called `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the player {string}")]
fn it_is_told_to_hold_the_player(world: &mut TestControlSite, name: String) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players.iter().any(|each| each["name"] == name.as_str()),
        "{held}"
    );
}

/// Checks that the control told that what it told of is not archived.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// does not tell that it is not archived.
#[then("it is told not to be archived")]
fn it_is_told_not_to_be_archived(world: &mut TestControlSite) {
    let held = read_whole(world);
    assert_eq!(held["archived"], false, "{held}");
}

/// Checks that the control told of a game written `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold a game written {string} to {string}")]
fn it_is_told_to_hold_a_game_written(world: &mut TestControlSite, winner: String, loser: String) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerWritten"] == winner.as_str()
                && game["loserWritten"] == loser.as_str()),
        "{held}"
    );
}

/// Checks that the control told of a game won `winner` to `loser`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such game.
#[then(expr = "it is told to hold a game won {int} to {int}")]
fn it_is_told_to_hold_a_game_won(world: &mut TestControlSite, winner: u64, loser: u64) {
    let held = read_whole(world);
    let games = held["games"].as_array().cloned().unwrap_or_default();
    assert!(
        games
            .iter()
            .any(|game| game["winnerScore"] == winner && game["loserScore"] == loser),
        "{held}"
    );
}

/// Checks that the control told of `count` players.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of more or fewer players than `count`.
#[then(regex = r"^it is told to hold (\d+) players?$")]
fn it_is_told_to_hold_players(world: &mut TestControlSite, count: usize) {
    let held = read_whole(world);
    let players = held["players"].as_array().map_or(0, Vec::len);
    assert_eq!(players, count, "{held}");
}

/// Checks that the control told of a player who carries forward `wins` match wins.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such player.
#[then(expr = "it is told that a player carries forward {int} match wins")]
fn a_player_carries_forward(world: &mut TestControlSite, wins: u64) {
    let held = read_whole(world);
    let players = held["players"].as_array().cloned().unwrap_or_default();
    assert!(
        players
            .iter()
            .any(|player| player["carryForward"]["matchWins"] == wins),
        "{held}"
    );
}

/// Checks that the control told of the note called `title` saying `description`.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where it
/// tells of no such note.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is told to hold the note {string} saying {string}")]
fn it_is_told_to_hold_the_note(world: &mut TestControlSite, title: String, description: String) {
    let held = read_whole(world);
    let notes = held.as_array().cloned().unwrap_or_default();
    assert!(
        notes
            .iter()
            .any(|note| note["title"] == title.as_str()
                && note["description"] == description.as_str()),
        "{held}"
    );
}

/// A world ranking player given as `body` says, of the sport it names. Not asserted, as the
/// TypeScript steps do not assert it, since whether it was given is the scenario's own Then where
/// it is a When.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
async fn a_world_ranking_player(world: &mut TestControlSite, body: Value) {
    controlled(world, WORLD_RANKING_PLAYERS, body).await;
}

/// Asks the control to give the golf croquet world ranking player `name`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(expr = "the golf croquet world ranking player {string} is given through the control")]
#[when(expr = "the golf croquet world ranking player {string} is given through the control")]
async fn a_golf_croquet_player_is_given(world: &mut TestControlSite, name: String) {
    a_world_ranking_player(world, json!({ "sport": "gc", "name": name })).await;
}

/// Asks the control to give the golf croquet world ranking player `name` with the world ranking
/// number `number`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the golf croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
#[when(
    expr = "the golf croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
async fn a_golf_croquet_player_is_given_with_a_number(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "gc", "name": name, "worldRankingId": number });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the golf croquet world ranking player `name` from `country`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the golf croquet world ranking player {string} from {string} is given through the control"
)]
async fn a_golf_croquet_player_is_given_from(
    world: &mut TestControlSite,
    name: String,
    country: String,
) {
    let body = json!({ "sport": "gc", "name": name, "country": country });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` with the world
/// ranking number `number`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
#[when(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} is given through the control"
)]
async fn an_association_croquet_player_is_given(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "ac", "name": name, "worldRankingId": number });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` with the world
/// ranking number `number` from `country`.
///
/// # Panics
///
/// As `a_world_ranking_player` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} with the world ranking number {int} from {string} is given through the control"
)]
async fn an_association_croquet_player_is_given_from(
    world: &mut TestControlSite,
    name: String,
    number: i64,
    country: String,
) {
    let body = json!({
        "sport": "ac",
        "name": name,
        "worldRankingId": number,
        "country": country,
    });
    a_world_ranking_player(world, body).await;
}

/// Asks the control to archive the golf croquet world ranking player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given(expr = "the golf croquet world ranking player {string} is archived through the control")]
#[when(expr = "the golf croquet world ranking player {string} is archived through the control")]
async fn a_golf_croquet_player_is_archived(world: &mut TestControlSite, name: String) {
    let body = json!({ "sport": "gc", "name": name });
    controlled(world, WORLD_RANKING_PLAYERS_ARCHIVED, body).await;
}

// Association croquet's, which the control takes a call that names no sport to mean, as the
// TypeScript step calls it.
/// Asks the control to archive the association croquet world ranking player `name`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[given(
    expr = "the association croquet world ranking player {string} is archived through the control"
)]
#[when(
    expr = "the association croquet world ranking player {string} is archived through the control"
)]
async fn an_association_croquet_player_is_archived(world: &mut TestControlSite, name: String) {
    controlled(
        world,
        WORLD_RANKING_PLAYERS_ARCHIVED,
        json!({ "name": name }),
    )
    .await;
}

/// Asks the control to give the golf croquet world ranking player `name` the world ranking number
/// `number`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the golf croquet world ranking player {string} is given the world ranking number {int} through the control"
)]
async fn a_golf_croquet_player_is_renumbered(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "sport": "gc", "name": name, "worldRankingId": number });
    controlled(world, WORLD_RANKING_PLAYERS_RENUMBERED, body).await;
}

/// Asks the control to give the association croquet world ranking player `name` the world ranking
/// number `number`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the association croquet world ranking player {string} is given the world ranking number {int} through the control"
)]
async fn an_association_croquet_player_is_renumbered(
    world: &mut TestControlSite,
    name: String,
    number: i64,
) {
    let body = json!({ "name": name, "worldRankingId": number });
    controlled(world, WORLD_RANKING_PLAYERS_RENUMBERED, body).await;
}

/// Asks the control for the golf croquet world ranking players.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[given("the golf croquet world ranking players are asked for")]
#[when("the golf croquet world ranking players are asked for")]
async fn the_golf_croquet_players_are_asked_for(world: &mut TestControlSite) {
    let path = with_the_field(WORLD_RANKING_PLAYERS, "sport", "gc");
    asked_of_the_control(world, path).await;
}

/// Asks the control for the association croquet world ranking players.
///
/// # Panics
///
/// As `asked_of_the_control` does: where no site was started, the site was given no token, or the
/// control's answer is not `200 OK`.
#[given("the association croquet world ranking players are asked for")]
#[when("the association croquet world ranking players are asked for")]
async fn the_association_croquet_players_are_asked_for(world: &mut TestControlSite) {
    let path = with_the_field(WORLD_RANKING_PLAYERS, "sport", "ac");
    asked_of_the_control(world, path).await;
}

/// Checks that the control told the players `names`, in that order.
///
/// # Panics
///
/// As `read_whole` does: where nothing was asked of the site or its answer is not JSON; or where
/// the names it tells are not `names`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the players told are {string}")]
fn the_players_told_are(world: &mut TestControlSite, names: String) {
    let held = read_whole(world);
    let expected: Vec<&str> = names.split(", ").collect();
    let names: Vec<&str> = held["names"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(names, expected, "{held}");
}

/// The player called `name` among those the control told.
///
/// # Panics
///
/// Where nothing was asked of the site, its answer is not JSON, or it tells of no player called
/// `name`.
fn player_told(world: &TestControlSite, name: &str) -> Value {
    let held = read_whole(world);
    held["players"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|each| each["name"] == name)
        .cloned()
        .unwrap_or_else(|| panic!("{name} was not told: {held}"))
}

// Only that it is one of the site's own, since which one is not the control's to say.
/// Checks that the control told an association croquet world ranking id the site gave.
///
/// # Panics
///
/// As `told_id` does: where nothing was asked of the site or its answer tells no id in JSON; or
/// where the id is not one of the site's association croquet world ranking ids.
#[then("the site tells the id it gave the player")]
fn the_site_tells_the_id(world: &mut TestControlSite) {
    let id = told_id(world);
    assert!(
        id.starts_with("ac-world-ranking-id/") && id.len() > 20,
        "{id}"
    );
}

/// Checks that the control told a golf croquet world ranking id the site gave.
///
/// # Panics
///
/// As `told_id` does: where nothing was asked of the site or its answer tells no id in JSON; or
/// where the id is not one of the site's golf croquet world ranking ids.
#[then("the site tells the golf croquet id it gave the player")]
fn the_site_tells_the_golf_croquet_id(world: &mut TestControlSite) {
    let id = told_id(world);
    assert!(
        id.starts_with("gc-world-ranking-id/") && id.len() > 20,
        "{id}"
    );
}

/// Checks that the control told `country` as the country of the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told
/// another country.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the country told for {string} is {string}")]
fn the_country_told(world: &mut TestControlSite, name: String, country: String) {
    let player = player_told(world, &name);
    assert_eq!(player["country"], country.as_str(), "{player}");
}

/// Checks that the control told `number` as the world ranking number of the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told
/// another number.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking number told for {string} is {int}")]
fn the_number_told(world: &mut TestControlSite, name: String, number: i64) {
    let player = player_told(world, &name);
    assert_eq!(player["worldRankingId"], number, "{player}");
}

/// Checks that the control told no moment the player `name` was archived.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told a
/// moment it was archived.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} was archived is nothing")]
fn archived_at_nothing(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    assert!(player["archivedAt"].is_null(), "{player}");
}

/// Checks that the control told the player `name` changed at `moment`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or, as
/// `within_seconds` does, where a moment in the feature cannot be read, or the control told no
/// moment it changed, or one five seconds or more from `moment`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} changed is {string}")]
fn the_moment_changed(world: &mut TestControlSite, name: String, moment: String) {
    let player = player_told(world, &name);
    within_seconds(&player["changedAt"], &moment);
}

/// Checks that the control told the player `name` was archived at `moment`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or, as
/// `within_seconds` does, where a moment in the feature cannot be read, or the control told no
/// moment it was archived, or one five seconds or more from `moment`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the moment told that {string} was archived is {string}")]
fn the_moment_archived(world: &mut TestControlSite, name: String, moment: String) {
    let player = player_told(world, &name);
    within_seconds(&player["archivedAt"], &moment);
}

// Not to the millisecond, since the clock a scenario sets goes on from there, as a clock does, and
// a call is made a few milliseconds after it was set, as the TypeScript step allows.
/// Checks that the moment `told` is within five seconds of `moment`.
///
/// # Panics
///
/// Where a moment in the feature cannot be read, `told` is not a moment, or the two are five
/// seconds or more apart.
fn within_seconds(told: &Value, moment: &str) {
    let told = told.as_str().expect("No moment was told.");
    let (was, expected) = (
        told.parse::<Timestamp>().expect("a moment told"),
        moment.parse::<Timestamp>().expect("a moment expected"),
    );
    assert!(
        was.duration_since(expected).abs() < SignedDuration::from_secs(5),
        "Told {told}, expected near {moment}."
    );
}

/// Keeps the id the control told for the player `name`.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where it told no id
/// for that player.
#[given(expr = "the id told for {string} is kept")]
fn the_id_told_is_kept(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    let id = player["id"].as_str().expect("an id told").to_owned();
    world.ids_kept.insert(name, id);
}

/// Checks that the id the control told for the player `name` is the one kept.
///
/// # Panics
///
/// As `player_told` does: where the control told of no player called `name`; or where the id it
/// told is not the one kept.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the id told for {string} is the one kept")]
fn the_id_told_is_the_one_kept(world: &mut TestControlSite, name: String) {
    let player = player_told(world, &name);
    assert_eq!(
        player["id"].as_str(),
        world.ids_kept.get(&name).map(String::as_str),
        "{player}"
    );
}

/// Asks the control to have the golf croquet world rankings list name the country `country`.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "the Golf Croquet world rankings list is said to name the country {string} through the control"
)]
async fn the_list_names_the_country(world: &mut TestControlSite, country: String) {
    let body = json!({ "sport": "gc", "country": country });
    controlled(world, WORLD_RANKING_COUNTRIES, body).await;
}

/// Asks the control to put an entry saying `message`, at the severity `severity`, written at
/// `written_at`, in the log.
///
/// # Panics
///
/// As `controlled` does: where no site was started.
#[when(
    expr = "an entry {string} at the severity {word} written at {string} is put in the log through the control"
)]
async fn an_entry_is_put_in_the_log(
    world: &mut TestControlSite,
    message: String,
    severity: String,
    written_at: String,
) {
    let body = json!({ "message": message, "severity": severity, "writtenAt": written_at });
    controlled(world, LOG_ENTRIES, body).await;
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, which is dropped once its scenario is over, whether it passed or not.
    let writer = TestControlSite::cucumber()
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
            "/../../../specs/rust/web-units/test_control.feature"
        ))
        .await;
    scenario_database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
