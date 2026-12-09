// The steps of test_control.feature, carried out against the site's test control
// (rust/crates/web/src/test_control.rs) on the application as the composition root builds it
// (rust/crates/web/src/server.rs), over Postgres. Not a harness of cargo's: cucumber reads the
// feature and calls these, and there are no tests besides (AI.md section 1).
//
// The site is asked in process, as a reader would ask it, so that no socket is opened. It is built
// as the site runs, with the site's own events and read models, since what the control makes of an
// account is kept as the site keeps one.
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

use application::{Built, start_over};
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, COOKIE};
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use croquetscores_infrastructure::site_events::SiteEvents;
use croquetscores_web::escape::escape;
use croquetscores_web::public::profile::PROFILE_PATH;
use croquetscores_web::session::SESSION_COOKIE;
use croquetscores_web::test_control::TEST_CONTROL_HEADER;
use cucumber::{World, given, then, when};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

// The control's address for the time the site believes it is, which is what this feature asks.
const THE_CLOCK: &str = "/__test/clock";

// The control's address for forgetting what the site kept.
const THE_RESET: &str = "/__test/reset";

// The control's address for the sign ins that failed.
const FAILED_SIGN_INS: &str = "/__test/signins/failed";

// The control's address for making an account.
const ACCOUNTS: &str = "/__test/accounts";

// The control's address for whether an account is there.
const ACCOUNTS_COUNTED: &str = "/__test/accounts/count";

// The control's address for what an account is called, and whether it is confirmed.
const ACCOUNTS_NAMED: &str = "/__test/accounts/name";

// The control's address for giving an account a role, and taking one away.
const ACCOUNTS_ROLE: &str = "/__test/accounts/role";

// The control's address for linking an account to a Google account.
const ACCOUNTS_GOOGLE: &str = "/__test/accounts/google";

// The control's address for asking an account to forget itself.
const ACCOUNTS_ASKED_TO_FORGET: &str = "/__test/accounts/ask-to-forget";

// The control's address for the emails the site has queued.
const EMAILS: &str = "/__test/emails";

// The control's address for askings for a way back in, said to have been made.
const ASKINGS: &str = "/__test/askings";

// The control's address for asking for a way back in to an account.
const ACCOUNTS_WAY_BACK: &str = "/__test/accounts/way-back";

// The control's address for forgetting an account.
const ACCOUNTS_FORGOTTEN: &str = "/__test/accounts/forget";

// The control's address for a session for an account.
const SESSIONS: &str = "/__test/sessions";

// The control's address for whose a session is.
const SESSIONS_ACCOUNT: &str = "/__test/sessions/account";

// The control's address for how many sessions an account has.
const ACCOUNTS_SESSIONS: &str = "/__test/accounts/sessions";

// The control's address for whether the sessions the site keeps hold a cookie.
const SESSIONS_HOLD: &str = "/__test/sessions/holds";

// The control's address for emails said to have been written to an account.
const EMAILS_WRITTEN: &str = "/__test/emails/written";

// The control's address for whether the API may read the events.
const API_READS: &str = "/__test/event-store/api-reads";

// The control's address for taking down the services the site asks, and bringing them back.
const SERVICES: &str = "/__test/services";

// The control's address for telling reCAPTCHA how to judge.
const RECAPTCHA: &str = "/__test/recaptcha";

// The control's address for the tokens reCAPTCHA was asked to judge.
const RECAPTCHA_TOKENS: &str = "/__test/recaptcha/tokens";

// The control's address for whether a password is an account's.
const ACCOUNTS_PASSWORD: &str = "/__test/accounts/password";

// The control's address for whether the site may use its database.
const DATABASE_ACCESS: &str = "/__test/database-access";

// The control's address for making a tournament.
const TOURNAMENTS: &str = "/__test/tournaments";

// The control's address for starting a commentary on a tournament.
const COMMENTARIES: &str = "/__test/tournaments/commentaries";

// The control's address for adding a comment to a commentary.
const COMMENTS: &str = "/__test/commentaries/comments";

// The control's address for editing a comment.
const COMMENTS_EDITED: &str = "/__test/commentaries/comments/edit";

// The control's address for deleting a comment.
const COMMENTS_DELETED: &str = "/__test/commentaries/comments/delete";

// The control's address for putting an entry in the server's log.
const LOG_ENTRIES: &str = "/__test/log-entries";

// An address the site has nothing at, to hold what the control's refusal is like to.
const NOT_THERE: &str = "/there-is-no-page-here";

// More than any answer here could be.
const BODY_LIMIT: usize = 1024 * 1024;

// An answer, read whole, so that two can be held to each other.
#[derive(Debug, PartialEq, Eq)]
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

#[derive(Debug, Default, World)]
struct TestControlSite {
    built: Option<Built<SiteEvents>>,
    answer: Option<Answer>,
    // The address the answer was to, with its query where it had one.
    asked: Option<String>,
    // Kept apart from `built`, since a site refused its token is never built, and these are all
    // a scenario of the refusal has of it. The token is kept for a site given one, too, which is
    // what a call that sets up the site carries.
    token: Option<String>,
    database_url: Option<String>,
    refusal: Option<String>,
    // The session the control gave, as a browser holds it as its cookie.
    session: Option<String>,
    // The id of the tournament the control made, the commentary it started on it, and the comment
    // it added to that, each as the control told it, which the steps after name them by.
    tournament: Option<String>,
    commentary: Option<String>,
    comment: Option<String>,
}

impl TestControlSite {
    fn built(&mut self) -> &mut Built<SiteEvents> {
        self.built.as_mut().expect("The site was not started.")
    }

    fn answer(&self) -> &Answer {
        self.answer
            .as_ref()
            .expect("Nothing was asked of the site.")
    }

    // The token the site was given, which a call that sets it up carries.
    fn token(&self) -> String {
        self.token.clone().expect("The site was given no token.")
    }

    async fn ask(&mut self, method: Method, path: &str, token: Option<&str>) -> Answer {
        self.send(method, path, token, None).await
    }

    // Asked as `ask` is, with `body` sent as JSON where there is one.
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
        let response = self
            .built()
            .ask(request.body(body).expect("a request"))
            .await;
        let (parts, body) = response.into_parts();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: to_bytes(body, BODY_LIMIT).await.expect("the answer's body"),
        }
    }
}

#[given("a site given no token")]
async fn a_site_given_no_token(world: &mut TestControlSite) {
    world.built = Some(Built::stand_up_as_the_site().await);
}

#[given(expr = "a site given the token {string}")]
async fn a_site_given_the_token(world: &mut TestControlSite, token: String) {
    world.built = Some(Built::stand_up_as_the_site_given_the_token(&token).await);
    world.token = Some(token);
}

#[given(expr = "a token {string}")]
fn a_token(world: &mut TestControlSite, token: String) {
    world.token = Some(token);
}

// Named, and on a server nobody runs, since what the site is to refuse is the name, before it
// connects to anything. The name is written into the address as it is, so it has to be a plain
// one: a slash, a question mark or a hash in it would make the address name another database.
#[given(expr = "a database called {string}")]
fn a_database_called(world: &mut TestControlSite, name: String) {
    assert!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "A database called {name:?} cannot be written into an address as it is."
    );
    world.database_url = Some(format!("postgres://nobody@localhost:5432/{name}"));
}

#[when("the site is started over that database")]
fn the_site_is_started_over_that_database(world: &mut TestControlSite) {
    let database_url = world
        .database_url
        .as_deref()
        .expect("No database was called anything.");
    let token = world.token.as_deref().expect("No token was given.");
    world.refusal = start_over(database_url, token).err();
}

#[when(expr = "the clock is asked for with the token {string}")]
async fn the_clock_is_asked_for_with_the_token(world: &mut TestControlSite, token: String) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

#[when("the clock is asked for with no token")]
async fn the_clock_is_asked_for_with_no_token(world: &mut TestControlSite) {
    world.answer = Some(world.ask(Method::GET, THE_CLOCK, None).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Where the time is part of what a scenario starts from, it is seen to have been set, since a
// scenario that went on from a clock that was never set would say nothing of it: one that has it
// put back would pass whether or not it was.
#[given(expr = "the clock is set to {string}")]
async fn the_clock_has_been_set_to(world: &mut TestControlSite, moment: String) {
    the_clock_is_set_to(world, moment).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
}

// Not asserted here, since what the site answers a time it cannot set is for a scenario's own Then.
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

// Written straight into the site's database, as the TypeScript step writes it, since what is said
// is that it is forgotten, and not how it came to be kept.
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
#[when("the site is told to forget what it kept")]
async fn the_site_is_told_to_forget_what_it_kept(world: &mut TestControlSite) {
    let token = world.token();
    let answer = world.ask(Method::POST, THE_RESET, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(THE_RESET.to_owned());
}

// How many rows the table `table`, one of those named in these steps, holds.
async fn kept_in(world: &mut TestControlSite, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select count(*) from {table}")))
        .fetch_one(&world.built().application().pool)
        .await
        .expect("the rows counted")
}

// Not asserted here, where the TypeScript step asserts it, since a When only acts (AI.md section 2),
// and a saying that was refused leaves the count that follows it short.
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
#[when(expr = "the failures to sign in as {string} are counted")]
async fn the_failures_to_sign_in_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(FAILED_SIGN_INS, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

#[given(expr = "an account for {string} made through the control")]
async fn an_account_made_through_the_control(world: &mut TestControlSite, address: String) {
    made_through_the_control(world, json!({ "emailAddress": address })).await;
}

#[given(expr = "an account for {string} called {string} made through the control")]
async fn an_account_called_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
    name: String,
) {
    made_through_the_control(world, json!({ "emailAddress": address, "name": name })).await;
}

#[given(expr = "an account for {string} brought over from the old site with the password {string}")]
async fn an_account_brought_over(world: &mut TestControlSite, address: String, password: String) {
    let body = json!({ "emailAddress": address, "password": password, "fromTheOldSite": true });
    made_through_the_control(world, body).await;
}

#[given(expr = "an account for {string} with no password made through the control")]
async fn an_account_with_no_password(world: &mut TestControlSite, address: String) {
    let body = json!({ "emailAddress": address, "noPassword": true });
    made_through_the_control(world, body).await;
}

// An account the control is asked to bring over, with nothing asserted of the answer, since the
// scenario says what it is, as the TypeScript step leaves it to.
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

#[given(expr = "an unconfirmed account for {string} made through the control")]
async fn an_unconfirmed_account_made_through_the_control(
    world: &mut TestControlSite,
    address: String,
) {
    let body = json!({ "emailAddress": address, "confirmed": false });
    made_through_the_control(world, body).await;
}

// An account the control is asked to make as `body` says. Asserted here, as the TypeScript steps
// assert it, since what a scenario says of the account is said of one that is there, and one the
// control refused to make would leave it saying nothing.
async fn made_through_the_control(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    let answer = world
        .send(Method::POST, ACCOUNTS, Some(&token), Some(body))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
    world.answer = Some(answer);
    world.asked = Some(ACCOUNTS.to_owned());
}

// The account that manages the tournament, and so starts its commentary and writes its comments,
// as the TypeScript steps name it.
const MANAGER: &str = "manager@example.com";

// What the tournament is said to be besides its name, in the form's own words, as the TypeScript
// step says it.
fn a_tournament_called(name: &str) -> Value {
    json!({
        "name": name,
        "starts": "2026-10-03T00:00:00Z",
        "finishes": "2026-10-05T00:00:00Z",
        "format": "Standard",
        "sport": "ac",
        "country": "au",
        "region": "vic",
    })
}

// Asserted where it is made, as the TypeScript step keeps what it made only where it was made, and
// a scenario that goes on to start a commentary would otherwise say nothing of the tournament it
// asks about.
#[given(expr = "{string} is made the manager of a tournament called {string} through the control")]
async fn a_tournament_is_made_through_the_control(
    world: &mut TestControlSite,
    manager: String,
    name: String,
) {
    let body = json!({ "manager": manager, "tournament": a_tournament_called(&name) });
    world.tournament = Some(made_by_the_control(world, TOURNAMENTS, body).await);
}

#[given(expr = "a commentary called {string} is started through the control")]
async fn a_commentary_is_started_through_the_control(world: &mut TestControlSite, title: String) {
    let body = json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "title": title,
    });
    world.commentary = Some(made_by_the_control(world, COMMENTARIES, body).await);
}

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

// The comment the control added, named as editing or deleting it names it, by the manager.
fn the_comment(world: &TestControlSite) -> Value {
    json!({
        "manager": MANAGER,
        "tournament": world.tournament.clone().expect("No tournament was made."),
        "commentary": world.commentary.clone().expect("No commentary was started."),
        "comment": world.comment.clone().expect("No comment was added."),
    })
}

// Something the control is asked to make at `path` as `body` says, and the id it told of it.
// Asserted here, as the TypeScript steps assert it, since what a scenario goes on to do is done to
// what was made.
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

// With the token of a site given one, as the failures to sign in are counted, and the address
// written into the query as a form's field is.
#[when(expr = "the accounts for {string} are counted")]
async fn the_accounts_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_COUNTED, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

// What a counting answered, which the TypeScript steps read without its status, as these do.
fn counted(world: &TestControlSite) -> Value {
    let answer = world.answer();
    serde_json::from_slice(&answer.body).expect("the answer is a count")
}

// With the token of a site given one, and the address written into the query as a form's field
// is, as the failures to sign in are counted.
#[when(expr = "the sessions of the account for {string} are counted")]
async fn the_sessions_are_counted(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_SESSIONS, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

// By the account's id, written into the query as `accountId`.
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

#[then(regex = r"^(\d+) sessions? (?:is|are) counted$")]
fn sessions_are_counted(world: &mut TestControlSite, count: i64) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(count), "{said}");
}

#[then("one account is counted")]
fn one_account_is_counted(world: &mut TestControlSite) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(1), "{said}");
}

#[then("no account is counted")]
fn no_account_is_counted(world: &mut TestControlSite) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(0), "{said}");
}

#[when(expr = "the name of the account for {string} is asked for")]
async fn the_name_of_the_account_is_asked_for(world: &mut TestControlSite, address: String) {
    let token = world.token.clone();
    let path = with_the_address(ACCOUNTS_NAMED, &address);
    world.answer = Some(world.ask(Method::GET, &path, token.as_deref()).await);
    world.asked = Some(path);
}

// Asserted here, as the TypeScript steps assert it, since a role taken away from an account that
// was never given it would be taken away from nothing, and the scenario would say nothing.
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
#[when(expr = "the role {string} is taken away from {string} through the control")]
async fn the_role_is_taken_away_through_the_control(
    world: &mut TestControlSite,
    role: String,
    address: String,
) {
    let body = json!({ "emailAddress": address, "role": role, "taken": true });
    world.answer = Some(with_a_role(world, body).await);
}

// The control asked to give a role, or take one away, as `body` says, with the site's token.
async fn with_a_role(world: &mut TestControlSite, body: Value) -> Answer {
    let token = world.token();
    world.asked = Some(ACCOUNTS_ROLE.to_owned());
    world
        .send(Method::POST, ACCOUNTS_ROLE, Some(&token), Some(body))
        .await
}

// Asserted where it sets a scenario up, where the TypeScript steps do not assert it, since a second
// Google account refused for want of a first would read as the refusal the scenario is about.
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

// The control asked to link the account for `address` to the Google account `subject`, with the
// site's token.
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

// The profile page, which only a reader signed in is shown, asked as a browser holding `session` as
// its cookie asks it, or holding none, as a browser the control gave no session holds none. The site serves the public pages from the first time it is
// asked for one, with the reader told by the session their cookie names, as the site tells it.
async fn the_profile_page_is_asked_for(world: &mut TestControlSite, session: Option<String>) {
    world.built().serve_the_public_pages();
    let mut request = Request::builder().method(Method::GET).uri(PROFILE_PATH);
    if let Some(session) = session {
        request = request.header(COOKIE, format!("{SESSION_COOKIE}={session}"));
    }
    let response = world
        .built()
        .ask(request.body(Body::empty()).expect("a request"))
        .await;
    let (parts, body) = response.into_parts();
    world.answer = Some(Answer {
        status: parts.status,
        headers: parts.headers,
        body: to_bytes(body, BODY_LIMIT).await.expect("the answer's body"),
    });
    world.asked = Some(PROFILE_PATH.to_owned());
}

#[when("the profile page is asked for with that session")]
async fn the_profile_page_is_asked_for_with_that_session(world: &mut TestControlSite) {
    let session = world.session.clone();
    the_profile_page_is_asked_for(world, session).await;
}

#[when("the profile page is asked for with no session")]
async fn the_profile_page_is_asked_for_with_no_session(world: &mut TestControlSite) {
    the_profile_page_is_asked_for(world, None).await;
}

// Sent somewhere else, by any of the ways a site sends a reader on, as the TypeScript step holds it:
// where to is the profile page's to say, in its own feature.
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

// An account the control is asked to make, with nothing asserted of the answer, since the
// scenario says what it is.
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

#[then("the site answers that it was made")]
fn the_site_answers_that_it_was_made(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");
}

// An entry that says something, at a moment, at the severity the scenario names, as the
// TypeScript step writes one, so that the severity is the one thing the entry can be refused for.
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

// With the token of a site given one, and the cookie written into the query of `path`, one of the
// control's addresses for sessions, as a form's field is, as the TypeScript steps ask it.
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

async fn whose_session(world: &mut TestControlSite, cookie: &str) {
    asked_of_a_cookie(world, SESSIONS_ACCOUNT, cookie).await;
}

#[when("the account the session belongs to is asked for")]
async fn the_account_the_session_belongs_to(world: &mut TestControlSite) {
    let session = world.session.clone().expect("No session was given.");
    whose_session(world, &session).await;
}

#[when("the sessions are asked whether any holds the session's cookie")]
async fn the_sessions_are_asked_whether_any_holds(world: &mut TestControlSite) {
    let session = world.session.clone().expect("No session was given.");
    asked_of_a_cookie(world, SESSIONS_HOLD, &session).await;
}

// Held to `false` itself, so that an answer that says nothing of holding is not read as one that
// says none holds it.
#[then("none is told to hold it")]
fn none_is_told_to_hold_it(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer is JSON");
    assert_eq!(said.get("holds"), Some(&Value::Bool(false)), "{said}");
}

#[when("the account a made up session belongs to is asked for")]
async fn the_account_a_made_up_session_belongs_to(world: &mut TestControlSite) {
    whose_session(world, "made-up").await;
}

// The account told, as the control's answer names it, or nothing where it names none.
fn account_told(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer is JSON");
    said.get("accountId")
        .cloned()
        .expect("the answer names an account, or none")
}

// Held to the account's id as the control tells it when asked what the account is called, as the
// TypeScript steps hold it.
#[then(expr = "the account told is the account for {string}")]
async fn the_account_told_is(world: &mut TestControlSite, address: String) {
    let told = account_told(world);
    assert!(told.is_string(), "No account was told: {told}");
    let id = id_of(world, &address).await;
    assert_eq!(told, Value::String(id));
}

// The id of the account for `address`, as the control tells it when asked what the account is
// called, as the TypeScript steps find it. Asked without keeping the answer, which is the step's
// that asks.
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

#[then("no account is told")]
fn no_account_is_told(world: &mut TestControlSite) {
    assert_eq!(account_told(world), Value::Null);
}

// With the token of a site given one, and the address written into the query as `to`, as the
// TypeScript steps ask it.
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

// What the control said of a password. Its status is asserted, where the TypeScript steps read the
// body alone, so that an account the control did not find fails as that and not as a field missing.
fn checked(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    serde_json::from_slice(&answer.body).expect("the answer tells of a password")
}

// Both asserted together, as the TypeScript step asserts them, since each is half of what the step
// says.
#[then("the password is told to match and not to need making again")]
fn the_password_is_told_to_match_and_not_to_need_making_again(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said, json!({ "matches": true, "remake": false }));
}

#[then("the password is told to match and to need making again")]
fn the_password_is_told_to_match_and_to_need_making_again(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said, json!({ "matches": true, "remake": true }));
}

#[then("the password is told not to match")]
fn the_password_is_told_not_to_match(world: &mut TestControlSite) {
    let said = checked(world);
    assert_eq!(said["matches"].as_bool(), Some(false), "{said}");
}

// Not asserted, as the TypeScript steps do not assert it, since it is what the scenario's `Then` is
// about.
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

// Nothing in the body, as the TypeScript step sends it, which names neither on nor a number of
// minutes off.
#[when("database access is switched through the control saying nothing")]
async fn database_access_is_switched_saying_nothing(world: &mut TestControlSite) {
    switch_database_access(world, json!({})).await;
}

// Asserted here, where it is a Given, since a scenario that goes on from access that was never
// turned off would say nothing of turning it on.
#[given(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_has_been_turned_off(world: &mut TestControlSite, minutes: i64) {
    database_access_is_turned_off(world, minutes).await;
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

// Not asserted here, since what the site answers a switch it cannot make is for a scenario's own
// Then.
#[when(expr = "database access is turned off for {int} minutes through the control")]
async fn database_access_is_turned_off(world: &mut TestControlSite, minutes: i64) {
    switch_database_access(world, json!({ "minutes": minutes })).await;
}

#[when("database access is turned on through the control")]
async fn database_access_is_turned_on(world: &mut TestControlSite) {
    switch_database_access(world, json!({ "off": false })).await;
}

async fn switch_database_access(world: &mut TestControlSite, body: Value) {
    let token = world.token();
    world.asked = Some(DATABASE_ACCESS.to_owned());
    world.answer = Some(
        world
            .send(Method::POST, DATABASE_ACCESS, Some(&token), Some(body))
            .await,
    );
}

// A service taken down, or brought back, as the TypeScript steps send it, with the token as the
// API's reads are told.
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
#[then(regex = r"^the control says database access is (on|off)$")]
async fn the_control_says_database_access_is(world: &mut TestControlSite, which: String) {
    let token = world.token();
    let answer = world.ask(Method::GET, DATABASE_ACCESS, Some(&token)).await;
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of access");
    assert_eq!(said["off"].as_bool(), Some(which == "off"), "{said}");
}

#[when(expr = "{string} is taken down")]
async fn is_taken_down(world: &mut TestControlSite, service: String) {
    take_down(world, &service, true).await;
}

#[when(expr = "{string} is brought back")]
async fn is_brought_back(world: &mut TestControlSite, service: String) {
    take_down(world, &service, false).await;
}

// With the token of a site given one, and none for a site given none, as the API's reads are told,
// so that a site with no control is asked as any reader would ask it.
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
#[then("no token is told")]
fn no_token_is_told(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer tells of tokens");
    assert_eq!(said["tokens"], json!([]), "{said}");
}

// The emails the control told of. Its status is asserted, where the TypeScript steps read the body
// alone, so that a call the control did not answer fails as that and not as a list missing.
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

#[then("no email is told")]
fn no_email_is_told(world: &mut TestControlSite) {
    let emails = emails_told(world);
    assert!(emails.is_empty(), "{emails:?}");
}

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

// What the control told of an account. Its status is asserted, where the TypeScript steps read the
// body alone, so that an account the control did not find fails as that and not as a field missing.
fn told(world: &TestControlSite) -> Value {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    serde_json::from_slice(&answer.body).expect("the answer tells of an account")
}

// Told as text, which an id always is, where the TypeScript step asks only that one is there.
#[then("an id is told")]
fn an_id_is_told(world: &mut TestControlSite) {
    let said = told(world);
    assert!(said["id"].as_str().is_some(), "{said}");
}

#[then(expr = "the name told is {string}")]
fn the_name_told_is(world: &mut TestControlSite, name: String) {
    let said = told(world);
    assert_eq!(said["name"].as_str(), Some(name.as_str()), "{said}");
}

#[then("the account is told to be confirmed")]
fn the_account_is_told_to_be_confirmed(world: &mut TestControlSite) {
    let said = told(world);
    assert_eq!(said["confirmed"].as_bool(), Some(true), "{said}");
}

#[then("the account is told not to be confirmed")]
fn the_account_is_told_not_to_be_confirmed(world: &mut TestControlSite) {
    let said = told(world);
    assert_eq!(said["confirmed"].as_bool(), Some(false), "{said}");
}

// `path` asking about `address`, written into the query as a form's field is.
fn with_the_address(path: &str, address: &str) -> String {
    let query: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("emailAddress", address)
        .finish();
    format!("{path}?{query}")
}

#[then(regex = r"^(\d+) failures? (?:is|are) counted$")]
fn failures_are_counted(world: &mut TestControlSite, count: i64) {
    let said = counted(world);
    assert_eq!(said["count"].as_i64(), Some(count), "{said}");
}

#[then("the site has kept no failed sign in")]
async fn the_site_has_kept_no_failed_sign_in(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "failed_sign_ins").await, 0);
}

#[then("the help is still searchable")]
async fn the_help_is_still_searchable(world: &mut TestControlSite) {
    assert_eq!(kept_in(world, "help_search_state").await, 1);
}

// Not asserted here: the scenario asks for the clock next, which is what its Then reads, so this
// answer is set aside unread, and what putting the clock back does is held by what the clock then
// tells.
#[when("the clock is put back")]
async fn the_clock_is_put_back(world: &mut TestControlSite) {
    let token = world.token();
    world.answer = Some(world.ask(Method::DELETE, THE_CLOCK, Some(&token)).await);
    world.asked = Some(THE_CLOCK.to_owned());
}

// Within some seconds, since the clock goes on while the scenario runs.
#[then(expr = "the clock reads a time within {int} seconds of {string}")]
async fn the_clock_reads_a_time_within_seconds_of(
    world: &mut TestControlSite,
    seconds: i64,
    moment: String,
) {
    let moment: Timestamp = moment.parse().expect("the scenario names a moment");
    the_clock_reads_within(world, seconds, moment);
}

// Within some seconds, since the clock goes on while the scenario runs; and of now as the machine
// tells it, since a clock put back is the machine's.
#[then(expr = "the clock reads a time within {int} seconds of now")]
async fn the_clock_reads_a_time_within_seconds_of_now(world: &mut TestControlSite, seconds: i64) {
    the_clock_reads_within(world, seconds, Timestamp::now());
}

// One for both Thens, as the TypeScript steps share theirs, since the two differ only in the moment
// the clock is held to.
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

// Answered as an address the site has nothing at is answered, the same in all it says, so that
// nothing in the answer tells whoever asked that the control is there. What the site answers for
// such an address is asked here, of the same site, as what the answer is held to.
//
// The page for an address that is not there says which address it was, as the address its forms
// for the theme and the language return to (errors.rs, layout.rs), so the one difference allowed
// is that: the address the scenario asked where the page names the one it was held to, and the
// length of the body that follows from it. Every other byte, every other header and the status are
// the same, or the answer is not that of a page that is not there.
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

#[then("the site answers that it is fine")]
async fn the_site_answers_that_it_is_fine(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
}

#[then("the site answers that the request was wrong")]
async fn the_site_answers_that_the_request_was_wrong(world: &mut TestControlSite) {
    let answer = world.answer();
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{answer:?}");
}

// The code alone, as a refusal is held to it (AI.md section 3), from the body the control answers
// a refusal with.
#[then(expr = "the code it answers with is {string}")]
fn the_code_it_answers_with_is(world: &mut TestControlSite, code: String) {
    let answer = world.answer();
    let said: Value = serde_json::from_slice(&answer.body).expect("the answer says a code");
    assert_eq!(said["code"].as_str(), Some(code.as_str()), "{said}");
}

#[then("the site refuses to start")]
fn the_site_refuses_to_start(world: &mut TestControlSite) {
    assert!(world.refusal.is_some(), "The site started.");
}

// By the setting's name, as the TypeScript site's refusal is held to it: the refusal is read by
// whoever left the token in the settings, and it is the setting they have to find.
#[then("the refusal names the token")]
fn the_refusal_names_the_token(world: &mut TestControlSite) {
    let refusal = world.refusal.as_deref().expect("The site started.");
    assert!(refusal.contains("TEST_CONTROL_TOKEN"), "{refusal}");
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
