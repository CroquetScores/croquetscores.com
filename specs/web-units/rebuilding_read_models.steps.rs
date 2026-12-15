//! The steps of `rebuilding_read_models.feature`, carried out against the rebuild the site's own
//! application runs (`src/crates/web/src/server.rs`), which makes every read model again with the
//! infrastructure's rebuild (`rebuild_read_models.rs`), over Postgres. Not a harness of cargo's:
//! cucumber reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
//!
//! Each scenario has a site of its own, built as the site runs, with the site's own events and
//! read models and the test control, over a database of its own, since what the scenario empties
//! and makes again is that database's. What the scenario starts from is made through the control,
//! so that it is kept and projected as the site keeps and projects it. A page is opened in a
//! browser, on the scenario's site served on a socket of its own.
#[path = "support/application.rs"]
#[allow(dead_code)]
mod application;
#[path = "support/browser.rs"]
#[allow(dead_code)]
mod browser;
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
use std::sync::Arc;

use application::Built;
use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode};
use browser::{Browsing, serve_apart};
use croquetscores_application::operations::tournaments::tournaments_of_account::TournamentsByAccount as _;
use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::tournaments::value_objects::website::Website;
use croquetscores_infrastructure::accounts_by_email_address::AccountsByEmailAddress;
use croquetscores_infrastructure::keyed_email_address_hasher::KeyedEmailAddressHasher;
use croquetscores_infrastructure::rebuild_read_models::{
    RebuildProgress, StreamsAndEvents, tables_made_again,
};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::tournaments_by_account::TournamentsByAccount;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};

/// The token the scenarios' sites are given, which the control is asked with. Nothing a reader
/// sends, so nothing secret.
const TOKEN: &str = "a-token-for-rebuilding-read-models";

// The control's addresses for making an account, giving one a role, linking one to a Google
// account and making a tournament.
const ACCOUNTS: &str = "/__test/accounts";
const ACCOUNTS_ROLE: &str = "/__test/accounts/role";
const ACCOUNTS_GOOGLE: &str = "/__test/accounts/google";
const TOURNAMENTS: &str = "/__test/tournaments";

/// The year the scenarios' tournaments start in, which an account's list of them is asked for.
const THE_YEAR: i32 = 2026;

/// More than any answer of the control's could be.
const BODY_LIMIT: usize = 1024 * 1024;

/// A site of the scenario's own, what was made on it and counted, and the browser its pages are
/// open in.
#[derive(World, Default)]
struct Rebuilding {
    built: Option<Built<SiteEvents>>,
    /// The website the site is served as, which the browser says it is addressing.
    host: Option<String>,
    /// The browser, opened on the scenario's site the first time a page is opened.
    browsing: Option<Browsing>,
    /// Each tournament the scenario made, by its name, with the id the control told.
    tournaments: HashMap<String, String>,
    // The events, and the streams, counted before a rebuild, to be compared with after it.
    events_counted: Option<i64>,
    streams_counted: Option<i64>,
    /// What a watched rebuild said of how far it had got, as it said it.
    told: Vec<Told>,
}

impl std::fmt::Debug for Rebuilding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Rebuilding")
            .field("host", &self.host)
            .field("tournaments", &self.tournaments)
            .field("told", &self.told)
            .finish_non_exhaustive()
    }
}

impl Rebuilding {
    /// The site the scenario started.
    ///
    /// # Panics
    ///
    /// Where the site was not started.
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built.as_mut().expect("The site was not started.")
    }

    /// `body` sent to the control at `path`, with the site's token, answered with `status`; and
    /// what it answered, read whole.
    ///
    /// # Panics
    ///
    /// Where the site was not started, or the control does not answer with `status`, or its answer
    /// cannot be read.
    async fn controlled(&mut self, path: &str, body: Value, status: StatusCode) -> Value {
        let request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(TEST_CONTROL_HEADER, TOKEN)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("a request");
        let response = self.built().ask(request).await;
        let answered = response.status();
        let body = to_bytes(response.into_body(), BODY_LIMIT)
            .await
            .expect("the answer's body");
        assert_eq!(
            answered,
            status,
            "The control answered {path} with {}",
            String::from_utf8_lossy(&body)
        );
        serde_json::from_slice(&body).unwrap_or(Value::Null)
    }

    /// A connection of its own to the scenario's database.
    ///
    /// # Panics
    ///
    /// Where the site was not started, or its database cannot be reached, as
    /// `ScenarioDatabase::connect` says.
    async fn connection(&mut self) -> PgConnection {
        self.built().database().connect().await
    }

    /// The count `sql` answers, read from the scenario's database.
    ///
    /// # Panics
    ///
    /// Where the site was not started, or its database cannot be reached, or `sql` does not answer
    /// a count.
    async fn counted(&mut self, sql: &str) -> i64 {
        let mut connection = self.connection().await;
        sqlx::query_scalar(AssertSqlSafe(sql))
            .fetch_one(&mut connection)
            .await
            .expect("counted")
    }

    /// The account the email address belongs to, as the read model of email addresses finds it,
    /// hashed with the key the site hashes them with.
    ///
    /// # Panics
    ///
    /// Where the site was not started or its read model cannot be read, where `address` is not an
    /// email address, or where no account is found for it.
    async fn account_found(&mut self, address: &str) -> AccountId {
        let application = self.built().application();
        let read_model = AccountsByEmailAddress::new(
            Arc::clone(&application.unit_of_work),
            Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
        );
        let address = EmailAddress::new(address).expect("an email address");
        application
            .unit_of_work
            .in_read_only_transaction(|| read_model.find(&address))
            .await
            .expect("the account looked for")
            .unwrap_or_else(|| panic!("No account is found for {address:?}."))
    }

    /// How many times the account for `address` is held with `role`, which a feature names as
    /// "Administrator" and the table keeps as "administrator".
    ///
    /// # Panics
    ///
    /// As `account_found` does: where the site was not started or no account is found for
    /// `address`; or where the roles held cannot be counted.
    async fn held_role(&mut self, address: &str, role: &str) -> i64 {
        let account = self.account_found(address).await;
        let mut connection = self.connection().await;
        sqlx::query_scalar(
            "select count(*) from accounts_by_role where account_id = $1 and role = $2",
        )
        .bind(account.value())
        .bind(role_called(role))
        .fetch_one(&mut connection)
        .await
        .expect("the roles counted")
    }

    /// Has the site make every read model again from the events, telling `progress` how far it has
    /// got.
    ///
    /// # Panics
    ///
    /// Where the site was not started, or the read models cannot be made again.
    async fn rebuild(&mut self, progress: &mut dyn RebuildProgress) {
        self.built()
            .application()
            .rebuild_read_models(progress)
            .await
            .expect("the read models made again");
    }

    /// The browser the scenario's pages are open in.
    ///
    /// # Panics
    ///
    /// Where no page was opened.
    fn browsing(&self) -> &Browsing {
        self.browsing.as_ref().expect("No page was opened.")
    }
}

/// A role as a feature names it, "Administrator" or "World Ranking Officer", and as the account
/// keeps it.
fn role_called(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// A rebuild watched by nothing, for a scenario that asks only what it made.
struct Unwatched;

#[async_trait]
impl RebuildProgress for Unwatched {
    async fn counted(&mut self, _total: StreamsAndEvents) {}

    async fn done(&mut self, _completed: StreamsAndEvents) {}
}

/// What a watched rebuild said of how far it had got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    Counted(StreamsAndEvents),
    Done(StreamsAndEvents),
}

/// A rebuild watched, with what it says kept as it says it.
struct Watched<'told>(&'told mut Vec<Told>);

#[async_trait]
impl RebuildProgress for Watched<'_> {
    async fn counted(&mut self, total: StreamsAndEvents) {
        self.0.push(Told::Counted(total));
    }

    async fn done(&mut self, completed: StreamsAndEvents) {
        self.0.push(Told::Done(completed));
    }
}

// The site and what it starts with -----------------------------------------------------------

/// Given the test control, which what the scenario starts with is made through, and what the
/// site's pages send and ask, since a scenario opens a tournament's page. It believes what this
/// machine says it forwarded, so that the browser can say which website it is addressing.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or the site's settings are refused, or the site
/// cannot be built from them or given its operations.
#[given(expr = "a site served as {string}")]
async fn a_site_served_as(world: &mut Rebuilding, host: String) {
    let mut built =
        Built::stand_up_as_the_site_given_the_token_told(TOKEN, &[("TRUSTED_PROXY", "127.0.0.1")])
            .await;
    built.give_the_site_its_operations();
    built.serve_the_public_pages();
    world.built = Some(built);
    world.host = Some(host);
}

/// Has the control make a confirmed account for `address` called `name`.
///
/// # Panics
///
/// As `controlled` does: where the site was not started, or the control does not make the account.
#[given(expr = "{string} has an account, confirmed, called {string}")]
async fn has_an_account_confirmed_called(world: &mut Rebuilding, address: String, name: String) {
    let body = json!({ "emailAddress": address, "name": name });
    world.controlled(ACCOUNTS, body, StatusCode::CREATED).await;
}

/// Has the control give the account for `address` the role `role`.
///
/// # Panics
///
/// As `controlled` does: where the site was not started, or the control does not give the role.
#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Rebuilding, address: String, role: String) {
    let body = json!({ "emailAddress": address, "role": role_called(&role) });
    world.controlled(ACCOUNTS_ROLE, body, StatusCode::OK).await;
}

/// Has the control link the account for `address` to the Google account `subject`.
///
/// # Panics
///
/// As `controlled` does: where the site was not started, or the control does not link the accounts.
#[given(expr = "the account for {string} was linked to the Google account {string}")]
async fn was_linked_to_the_google_account(
    world: &mut Rebuilding,
    address: String,
    subject: String,
) {
    let body = json!({ "emailAddress": address, "subject": subject });
    world
        .controlled(ACCOUNTS_GOOGLE, body, StatusCode::OK)
        .await;
}

/// What a tournament is when the scenario says nothing else: in croquet, from 3 to 5 October
/// 2026, in Victoria, so that it is found at `/2026/ac/` and its name.
///
/// # Panics
///
/// As `controlled` does: where the site was not started or the control does not make the
/// tournament; or where it tells no id for it.
#[given(expr = "{string} has created the tournament {string}")]
async fn has_created_the_tournament(world: &mut Rebuilding, manager: String, name: String) {
    let body = json!({
        "manager": manager,
        "tournament": {
            "name": name,
            "starts": "2026-10-03T00:00:00Z",
            "finishes": "2026-10-05T00:00:00Z",
            "format": "Standard",
            "sport": "ac",
            "country": "au",
            "region": "vic",
        },
    });
    let made = world
        .controlled(TOURNAMENTS, body, StatusCode::CREATED)
        .await;
    let id = made["id"].as_str().expect("an id told").to_owned();
    world.tournaments.insert(name, id);
}

// What is kept, put out of step ---------------------------------------------------------------

/// Every table a rebuild fills, as the rebuild reads them from the database, so that a read model
/// added later is emptied with the rest.
///
/// # Panics
///
/// Where the site was not started or its database cannot be reached, or where no read model's table
/// is found or the tables cannot be emptied.
#[given("every read model is emptied")]
async fn every_read_model_is_emptied(world: &mut Rebuilding) {
    let mut connection = world.connection().await;
    let tables = tables_made_again(&mut connection)
        .await
        .expect("the read models' tables");
    assert!(!tables.is_empty(), "No read model's table was found.");
    sqlx::raw_sql(AssertSqlSafe(format!(
        "truncate {} restart identity",
        tables.join(", ")
    )))
    .execute(&mut connection)
    .await
    .expect("every read model emptied");
}

/// Puts the tournament `name` at `address` in the read model of addresses alone, so that the read
/// model is out of step with the events.
///
/// # Panics
///
/// Where no tournament called `name` was created, the site was not started, or the read model
/// cannot be changed or holds no address for the tournament.
#[given(expr = "the tournament {string} is held at the address {string}")]
async fn the_tournament_is_held_at(world: &mut Rebuilding, name: String, address: String) {
    let id = world
        .tournaments
        .get(&name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
        .clone();
    let mut connection = world.connection().await;
    let changed =
        sqlx::query("update tournaments_by_address set address = $1 where tournament_id = $2")
            .bind(&address)
            .bind(&id)
            .execute(&mut connection)
            .await
            .expect("the address changed");
    // Had it changed nothing, the rebuild would have had nothing to put right.
    assert!(
        changed.rows_affected() > 0,
        "{name} was held at no address."
    );
}

/// Counts the events kept, to compare with what is kept after the rebuild.
///
/// # Panics
///
/// As `counted` does: where the site was not started or its database cannot be reached.
#[given("the events kept are counted")]
async fn the_events_kept_are_counted(world: &mut Rebuilding) {
    world.events_counted = Some(world.counted("select count(*) from events").await);
}

/// Counts the streams the events kept are in, to compare with what the rebuild is told.
///
/// # Panics
///
/// As `counted` does: where the site was not started or its database cannot be reached.
#[given("the streams kept are counted")]
async fn the_streams_kept_are_counted(world: &mut Rebuilding) {
    world.streams_counted = Some(streams_kept(world).await);
}

/// How many streams the events kept are in.
///
/// # Panics
///
/// As `counted` does: where the site was not started or its database cannot be reached.
async fn streams_kept(world: &mut Rebuilding) -> i64 {
    world
        .counted("select count(distinct stream_id) from events")
        .await
}

// The rebuild ---------------------------------------------------------------------------------

/// Makes every read model again from the events, with nothing watching how far it has got.
///
/// # Panics
///
/// As `rebuild` does: where the site was not started, or the read models cannot be made again.
#[when("the read models are rebuilt from the events")]
async fn the_read_models_are_rebuilt(world: &mut Rebuilding) {
    world.rebuild(&mut Unwatched).await;
}

/// Makes every read model again from the events, keeping what the rebuild says of how far it has
/// got.
///
/// # Panics
///
/// As `rebuild` does: where the site was not started, or the read models cannot be made again.
#[when("the read models are rebuilt from the events, watched")]
async fn the_read_models_are_rebuilt_watched(world: &mut Rebuilding) {
    let mut told = Vec::new();
    world.rebuild(&mut Watched(&mut told)).await;
    world.told = told;
}

/// How many streams and events the rebuild was told there are, which is the first thing it is told.
///
/// # Panics
///
/// Where the rebuild was told nothing, or something else first.
fn told_counted(world: &Rebuilding) -> StreamsAndEvents {
    match world.told.first() {
        Some(Told::Counted(total)) => *total,
        other => panic!("It was told {other:?} first."),
    }
}

/// How many streams and events the rebuild was last told were done.
///
/// # Panics
///
/// Where the rebuild was told nothing, or was last told something other than what was done.
fn told_done_last(world: &Rebuilding) -> StreamsAndEvents {
    match world.told.last() {
        Some(Told::Done(completed)) => *completed,
        other => panic!("It was told {other:?} last."),
    }
}

/// How many were counted of what the step names, streams or events.
///
/// # Panics
///
/// Where they were not counted, or the step names something else.
fn counted_of(world: &Rebuilding, what: &str) -> u64 {
    let counted = match what {
        "streams" => world.streams_counted,
        "events" => world.events_counted,
        _ => panic!("The steps count streams and events, not {what}."),
    }
    .unwrap_or_else(|| panic!("The {what} were not counted."));
    u64::try_from(counted).expect("a count")
}

/// What of `told` the step names, streams or events.
///
/// # Panics
///
/// Where the step names something else.
fn of(told: StreamsAndEvents, what: &str) -> u64 {
    match what {
        "streams" => told.streams,
        "events" => told.events,
        _ => panic!("The rebuild is told of streams and events, not {what}."),
    }
}

/// Checks the first thing the rebuild was told is that there are as many streams, or events, as
/// were counted.
///
/// # Panics
///
/// Where they were not counted, or the rebuild was told nothing, something else first, or another
/// number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild was told there are as many (streams|events) as were counted$")]
fn told_as_many_as_counted(world: &mut Rebuilding, what: String) {
    assert_eq!(of(told_counted(world), &what), counted_of(world, &what));
}

/// Checks the last thing the rebuild was told is that as many streams, or events, were done as were
/// counted.
///
/// # Panics
///
/// Where they were not counted, or the rebuild was told nothing, something else last, or another
/// number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild was last told as many (streams|events) were done as were counted$")]
fn last_told_as_many_as_counted(world: &mut Rebuilding, what: String) {
    assert_eq!(of(told_done_last(world), &what), counted_of(world, &what));
}

/// Checks the rebuild was told how many streams there are first, and only of what was done after.
///
/// # Panics
///
/// Where the rebuild was told nothing, or something other than how many streams there are first, or
/// something other than what was done after.
#[then("the rebuild was told how many streams there are before any was done")]
fn told_how_many_before_any_was_done(world: &mut Rebuilding) {
    told_counted(world);
    let rest = &world.told[1..];
    assert!(
        rest.iter().all(|each| matches!(each, Told::Done(_))),
        "It was told {rest:?} after."
    );
}

/// Checks as many events are kept as were counted before the rebuild.
///
/// # Panics
///
/// Where the events were not counted, where the site was not started or its database cannot be
/// reached, or where the events kept are not as many.
#[then("the events kept are as many as were counted")]
async fn the_events_kept_are_as_many(world: &mut Rebuilding) {
    let counted = world.events_counted.expect("The events were not counted.");
    assert_eq!(world.counted("select count(*) from events").await, counted);
}

// What the read models hold ---------------------------------------------------------------------

/// Checks the read model of an account's tournaments finds the tournament `name` for the account
/// for `address`, in the scenarios' year.
///
/// # Panics
///
/// As `account_found` does: where the site was not started or no account is found for `address`; or
/// where the account's tournaments cannot be read, or `name` is not among them.
#[then(expr = "the tournament {string} is found for the account for {string}")]
async fn the_tournament_is_found_for_the_account(
    world: &mut Rebuilding,
    name: String,
    address: String,
) {
    let account = world.account_found(&address).await;
    let application = world.built().application();
    let read_model = TournamentsByAccount::new(Arc::clone(&application.unit_of_work));
    let found = application
        .unit_of_work
        .in_read_only_transaction(|| {
            read_model.tournaments_of(&account, Website::CroquetScores, THE_YEAR)
        })
        .await
        .expect("the account's tournaments");
    let names: Vec<&str> = found.iter().map(|each| each.name.as_str()).collect();
    assert!(
        names.contains(&name.as_str()),
        "{name} is not among {names:?}."
    );
}

/// Checks the read model of email addresses finds an account for `address`.
///
/// # Panics
///
/// As `account_found` does: where the site was not started or its read model cannot be read, or
/// where `address` is not an email address or no account is found for it.
#[then(expr = "the account for {string} is found by its email address")]
async fn the_account_is_found_by_its_email_address(world: &mut Rebuilding, address: String) {
    world.account_found(&address).await;
}

/// Checks the read model of roles holds the account for `address` with `role`.
///
/// # Panics
///
/// As `held_role` does: where the site was not started or no account is found for `address`; or
/// where the account is not held with `role`.
#[then(expr = "the account for {string} is found holding the role {string}")]
async fn the_account_is_found_holding_the_role(
    world: &mut Rebuilding,
    address: String,
    role: String,
) {
    assert!(world.held_role(&address, &role).await >= 1);
}

/// Checks the read model of roles holds the account for `address` with `role`, once only.
///
/// # Panics
///
/// As `held_role` does: where the site was not started or no account is found for `address`; or
/// where the account is not held with `role` exactly once.
#[then(expr = "the account for {string} is found holding the role {string} once")]
async fn the_account_holds_the_role_once(world: &mut Rebuilding, address: String, role: String) {
    assert_eq!(world.held_role(&address, &role).await, 1);
}

/// Checks the read model of Google accounts holds one for the account for `address`.
///
/// # Panics
///
/// As `account_found` does: where the site was not started or no account is found for `address`; or
/// where the read model of Google accounts cannot be read or does not hold one for it.
#[then(expr = "the account for {string} is found by its Google account")]
async fn the_account_is_found_by_its_google_account(world: &mut Rebuilding, address: String) {
    let account = world.account_found(&address).await;
    let mut connection = world.connection().await;
    let held: i64 =
        sqlx::query_scalar("select count(*) from accounts_by_google_account where account_id = $1")
            .bind(account.value())
            .fetch_one(&mut connection)
            .await
            .expect("the Google accounts counted");
    assert_eq!(held, 1);
}

// The pages --------------------------------------------------------------------------------------

/// Opened on the scenario's own site, served on a socket the first time a page is opened, with
/// the browser saying it is addressing the website the site is served as.
///
/// # Panics
///
/// - Where the site was not started, or is served as no website.
/// - Where this machine gives no port to serve the site on, as `serve_apart` says.
/// - Where the browser cannot be started or told which website it is addressing, as
///   `Browsing::opened_on` says.
/// - Where `path` could not be opened.
#[when(expr = "the page at {string} is opened")]
async fn the_page_is_opened(world: &mut Rebuilding, path: String) {
    if world.browsing.is_none() {
        let site = serve_apart(world.built().site()).await;
        let browsing = Browsing::opened_on(site).await;
        let host = world.host.clone().expect("The site is served as nothing.");
        browsing
            .page
            .set_extra_http_headers(HashMap::from([("x-forwarded-host".to_owned(), host)]))
            .await
            .expect("the website addressed said");
        world.browsing = Some(browsing);
    }
    world.browsing().open(&path).await;
}

/// Checks the page's content says the English words for `key`.
///
/// # Panics
///
/// Where English has no words for `key`, or no page was opened, or the page's content cannot be
/// read or does not say them.
#[then(expr = "the page says the words for {string}")]
async fn the_page_says_the_words_for(world: &mut Rebuilding, key: String) {
    let said = ENGLISH
        .words
        .get(&key)
        .unwrap_or_else(|| panic!("English has no words for {key}."));
    let shown = world
        .browsing()
        .page
        .locator("main")
        .inner_text()
        .await
        .expect("the page's content read");
    assert!(shown.contains(said.as_str()), "The page says {shown:?}.");
}

/// Checks the page's header names the tournament `name`.
///
/// # Panics
///
/// Where no page was opened, or the header cannot be read or does not name `name`.
#[then(expr = "the header names the tournament {string}")]
async fn the_header_names_the_tournament(world: &mut Rebuilding, name: String) {
    let named = world
        .browsing()
        .page
        .locator(".site-names-bar .site-tournament")
        .inner_text()
        .await
        .expect("the header read");
    assert_eq!(named.trim(), name);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each with a
    // database and a site of its own, and its browser's context, which are closed and dropped once
    // its scenario is over, whether it passed or not.
    let writer = Rebuilding::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(world) = world {
                    if let Some(browsing) = world.browsing.take() {
                        browsing.close().await;
                    }
                    if let Some(built) = world.built.take() {
                        built.discard().await;
                    }
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/web-units/rebuilding_read_models.feature"
        ))
        .await;
    scenario_database::finish().await;
    // Stopped whatever the run said, for the reason in support/browser.rs.
    browser::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
