//! The steps of `test_control.feature` that give the site accounts and ask what it keeps of them:
//! counting accounts and sessions, roles, Google accounts, forgetting, the sessions a cookie is,
//! the emails and askings it was told of, and what the control tells of each.

use axum::body::Body;
use axum::http::header::COOKIE;
use axum::http::{Method, Request, StatusCode};
use croquetscores_web::public::profile::PROFILE_PATH;
use croquetscores_web::session::SESSION_COOKIE;
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::{
    ACCOUNTS, ACCOUNTS_ASKED_TO_FORGET, ACCOUNTS_COUNTED, ACCOUNTS_FORGOTTEN, ACCOUNTS_GOOGLE,
    ACCOUNTS_NAMED, ACCOUNTS_PASSWORD, ACCOUNTS_ROLE, ACCOUNTS_SESSIONS, ACCOUNTS_WAY_BACK,
    ASKINGS, Answer, EMAILS, EMAILS_WRITTEN, SESSIONS, SESSIONS_ACCOUNT, SESSIONS_HOLD,
    TestControlSite, with_the_address,
};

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
#[expect(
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
#[expect(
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
#[expect(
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
