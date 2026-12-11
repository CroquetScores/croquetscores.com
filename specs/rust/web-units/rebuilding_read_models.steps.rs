// The steps of rebuilding_read_models.feature, carried out against the rebuild the site's own
// application runs (rust/crates/web/src/server.rs), which makes every read model again with the
// infrastructure's rebuild (rebuild_read_models.rs), over Postgres. Not a harness of cargo's:
// cucumber reads the feature and calls these, and there are no tests besides (AI.md section 1).
//
// Each scenario has a site of its own, built as the site runs, with the site's own events and read
// models and the test control, over a database of its own, since what the scenario empties and
// makes again is that database's. What the scenario starts from is made through the control, as
// the TypeScript steps make it, so that it is kept and projected as the site keeps and projects
// it. A page is opened in a browser, on the scenario's site served on a socket of its own.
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
use croquetscores_infrastructure::rebuild_read_models::{RebuildProgress, tables_made_again};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_infrastructure::tournaments_by_account::TournamentsByAccount;
use croquetscores_web::languages::english::ENGLISH;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::{World, given, then, when};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};

// The token the scenarios' sites are given, which the control is asked with. Nothing a reader
// sends, so nothing secret.
const TOKEN: &str = "a-token-for-rebuilding-read-models";

// The control's addresses for making an account, giving one a role, linking one to a Google
// account and making a tournament.
const ACCOUNTS: &str = "/__test/accounts";
const ACCOUNTS_ROLE: &str = "/__test/accounts/role";
const ACCOUNTS_GOOGLE: &str = "/__test/accounts/google";
const TOURNAMENTS: &str = "/__test/tournaments";

// The year the scenarios' tournaments start in, which an account's list of them is asked for.
const THE_YEAR: i32 = 2026;

// More than any answer of the control's could be.
const BODY_LIMIT: usize = 1024 * 1024;

#[derive(World, Default)]
struct Rebuilding {
    built: Option<Built<SiteEvents>>,
    // The website the site is served as, which the browser says it is addressing.
    host: Option<String>,
    // The browser, opened on the scenario's site the first time a page is opened.
    browsing: Option<Browsing>,
    // Each tournament the scenario made, by its name, with the id the control told.
    tournaments: HashMap<String, String>,
    // The events, and the streams, counted before a rebuild, to be compared with after it.
    events_counted: Option<i64>,
    streams_counted: Option<i64>,
    // What a watched rebuild said of how far it had got, as it said it.
    told: Vec<String>,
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
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built.as_mut().expect("The site was not started.")
    }

    // `body` sent to the control at `path`, with the site's token, answered with `status`; and
    // what it answered, read whole.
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

    async fn connection(&mut self) -> PgConnection {
        self.built().database().connect().await
    }

    async fn counted(&mut self, sql: &str) -> i64 {
        let mut connection = self.connection().await;
        sqlx::query_scalar(AssertSqlSafe(sql))
            .fetch_one(&mut connection)
            .await
            .expect("counted")
    }

    // The account the email address belongs to, as the read model of email addresses finds it,
    // hashed with the key the site hashes them with.
    async fn account_found(&mut self, address: &str) -> AccountId {
        let application = self.built().application();
        let read_model = AccountsByEmailAddress::new(
            Arc::clone(&application.unit_of_work),
            Arc::new(KeyedEmailAddressHasher::new(
                &application.config.account_email_address_hash_key,
            )),
        );
        let address = EmailAddress::from(address).expect("an email address");
        application
            .unit_of_work
            .in_read_only_transaction(|| read_model.find(&address))
            .await
            .expect("the account looked for")
            .unwrap_or_else(|| panic!("No account is found for {address:?}."))
    }

    // How many times the account for `address` is held with `role`, which a feature names as
    // "Administrator" and the table keeps as "administrator".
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

    async fn rebuild(&mut self, progress: &mut dyn RebuildProgress) {
        self.built()
            .application()
            .rebuild_read_models(progress)
            .await
            .expect("the read models made again");
    }

    fn browsing(&self) -> &Browsing {
        self.browsing.as_ref().expect("No page was opened.")
    }
}

// A role as a feature names it, "Administrator" or "World Ranking Officer", and as the account
// keeps it.
fn role_called(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

// A rebuild watched by nothing, for a scenario that asks only what it made.
struct Unwatched;

#[async_trait]
impl RebuildProgress for Unwatched {
    async fn streams(&mut self, _total: u64) {}

    async fn stream_done(&mut self, _completed: u64) {}
}

// A rebuild watched, with what it says kept as it says it.
struct Watched<'told>(&'told mut Vec<String>);

#[async_trait]
impl RebuildProgress for Watched<'_> {
    async fn streams(&mut self, total: u64) {
        self.0.push(format!("streams {total}"));
    }

    async fn stream_done(&mut self, completed: u64) {
        self.0.push(format!("done {completed}"));
    }
}

// The site and what it starts with -----------------------------------------------------------

// Given the test control, which what the scenario starts with is made through, and what the site's
// pages send and ask, since a scenario opens a tournament's page. It believes what this machine
// says it forwarded, so that the browser can say which website it is addressing, as the
// TypeScript harness's browser says it.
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

#[given(expr = "{string} has an account, confirmed, called {string}")]
async fn has_an_account_confirmed_called(world: &mut Rebuilding, address: String, name: String) {
    let body = json!({ "emailAddress": address, "name": name });
    world.controlled(ACCOUNTS, body, StatusCode::CREATED).await;
}

#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(world: &mut Rebuilding, address: String, role: String) {
    let body = json!({ "emailAddress": address, "role": role_called(&role) });
    world.controlled(ACCOUNTS_ROLE, body, StatusCode::OK).await;
}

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

// What a tournament is when the scenario says nothing else, as the TypeScript step makes it: in
// croquet, from 3 to 5 October 2026, in Victoria, so that it is found at /2026/ac/ and its name.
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

// Every table a rebuild fills, as the rebuild reads them from the database, so that a read model
// added later is emptied with the rest.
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

#[given("the events kept are counted")]
async fn the_events_kept_are_counted(world: &mut Rebuilding) {
    world.events_counted = Some(world.counted("select count(*) from events").await);
}

#[given("the streams kept are counted")]
async fn the_streams_kept_are_counted(world: &mut Rebuilding) {
    world.streams_counted = Some(streams_kept(world).await);
}

async fn streams_kept(world: &mut Rebuilding) -> i64 {
    world
        .counted("select count(distinct stream_id) from events")
        .await
}

// The rebuild ---------------------------------------------------------------------------------

#[when("the read models are rebuilt from the events")]
async fn the_read_models_are_rebuilt(world: &mut Rebuilding) {
    world.rebuild(&mut Unwatched).await;
}

#[when("the read models are rebuilt from the events, watched")]
async fn the_read_models_are_rebuilt_watched(world: &mut Rebuilding) {
    let mut told = Vec::new();
    world.rebuild(&mut Watched(&mut told)).await;
    world.told = told;
}

#[then("the rebuild was told there are as many streams as were counted")]
fn told_as_many_streams_as_counted(world: &mut Rebuilding) {
    let counted = world
        .streams_counted
        .expect("The streams were not counted.");
    assert_eq!(
        world.told.first().map(String::as_str),
        Some(format!("streams {counted}").as_str())
    );
}

#[then("the rebuild was told each stream was done in turn")]
async fn told_each_stream_done_in_turn(world: &mut Rebuilding) {
    let total = streams_kept(world).await;
    assert!(total > 0, "No stream is kept.");
    let done: Vec<&str> = world
        .told
        .iter()
        .map(String::as_str)
        .filter(|each| each.starts_with("done "))
        .collect();
    let in_turn: Vec<String> = (1..=total).map(|each| format!("done {each}")).collect();
    assert_eq!(done, in_turn);
}

#[then("the rebuild was told how many streams there are before any was done")]
fn told_how_many_before_any_was_done(world: &mut Rebuilding) {
    let (first, rest) = world
        .told
        .split_first()
        .expect("The rebuild was told nothing.");
    assert!(
        first.starts_with("streams "),
        "It was told {first:?} first."
    );
    assert!(
        rest.iter().all(|each| each.starts_with("done ")),
        "It was told {rest:?} after."
    );
}

#[then("the events kept are as many as were counted")]
async fn the_events_kept_are_as_many(world: &mut Rebuilding) {
    let counted = world.events_counted.expect("The events were not counted.");
    assert_eq!(world.counted("select count(*) from events").await, counted);
}

// What the read models hold ---------------------------------------------------------------------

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

#[then(expr = "the account for {string} is found by its email address")]
async fn the_account_is_found_by_its_email_address(world: &mut Rebuilding, address: String) {
    world.account_found(&address).await;
}

#[then(expr = "the account for {string} is found holding the role {string}")]
async fn the_account_is_found_holding_the_role(
    world: &mut Rebuilding,
    address: String,
    role: String,
) {
    assert!(world.held_role(&address, &role).await >= 1);
}

#[then(expr = "the account for {string} is found holding the role {string} once")]
async fn the_account_holds_the_role_once(world: &mut Rebuilding, address: String, role: String) {
    assert_eq!(world.held_role(&address, &role).await, 1);
}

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

// Opened on the scenario's own site, served on a socket the first time a page is opened, with the
// browser saying it is addressing the website the site is served as.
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

#[then(expr = "the header names the tournament {string}")]
async fn the_header_names_the_tournament(world: &mut Rebuilding, name: String) {
    let named = world
        .browsing()
        .page
        .locator("header.site-bar .site-tournament")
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
            "/../../../specs/rust/web-units/rebuilding_read_models.feature"
        ))
        .await;
    scenario_database::finish().await;
    // Stopped whatever the run said, for the reason in support/browser.rs.
    browser::stop().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
