//! The steps of `session.feature`: a reader coming back, in a real browser, and a second browser
//! standing in for another device.
//!
//! What a scenario asks of the session is asked of the browser and of the table: whether the
//! browser is signed in is what its cookie is worth, and what is kept is looked at directly, since
//! the whole point of keeping a hash is that what is kept is not what is sent.
use cucumber::{given, then, when};
use playwright_rs::BrowserContext;
use playwright_rs::protocol::{Cookie, WaitForOptions, WaitForState};

use crate::support::already_there::sessions::another_browser;
use crate::support::asking::http::client;
use crate::support::browsing::network::open_page;
use crate::support::running::control::{
    account_of_session, details_of_account, sessions_hold, sessions_of,
};
use crate::support::running::time::passes;
use crate::support::world::WebWorld;

const HOME: &str = "/";
const SESSION_COOKIE: &str = "session";

const A_DAY: i64 = 24 * 60 * 60 * 1000;

/// What the answer to the home page asked for again set, every `Set-Cookie` of it on a line.
struct SetCookies(String);

/// The session id the browser was given before anybody signed in.
struct Planted(String);

/// The copy taken of the session's cookie.
struct Copy(Cookie);

/// The browser the scenario opened last, standing in for another device.
fn other_of(world: &WebWorld) -> &BrowserContext {
    world
        .other_browsers
        .last()
        .expect("This scenario has only one browser.")
}

/// The account the browser's session cookie belongs to, as the site says.
async fn signed_in_account(context: &BrowserContext) -> Option<String> {
    let cookie = cookie_of(context).await?;
    account_of_session(&cookie.value).await
}

async fn account_id_for(address: &str) -> String {
    details_of_account(address).await.id
}

/// The session cookie this browser holds, if any.
async fn cookie_of(context: &BrowserContext) -> Option<Cookie> {
    context
        .cookies(None)
        .await
        .expect("the browser's cookies")
        .into_iter()
        .find(|each| each.name == SESSION_COOKIE)
}

async fn open_home(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{HOME}", world.base_url), None)
        .await
        .expect("the home page opened");
}

// Asked of the site directly, carrying the session the browser holds. Not through the page,
// because what a page was shown says nothing about what the answer to it said: a browser keeps
// what it is given and shows neither the header nor, over plain HTTP, a Secure cookie it declines
// to send back.
#[when("the home page is asked for again")]
async fn the_home_page_is_asked_for_again(world: &mut WebWorld) {
    let cookie = cookie_of(world.context())
        .await
        .expect("The browser holds no session.");
    let mut request = client()
        .get(format!("{}{HOME}", world.base_url))
        .header("cookie", format!("{}={}", cookie.name, cookie.value));
    for (name, value) in &world.extra_headers {
        request = request.header(name, value);
    }
    let answer = request
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The home page was not answered: {failure}"));
    let said: Vec<String> = answer
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .map(str::to_owned)
        .collect();
    // Read to the end, so the connection is left clean.
    let _ = answer.bytes().await;
    world.keep(SetCookies(said.join("\n")));
}

async fn sign_in_on(world: &WebWorld, context: &BrowserContext, address: &str, password: &str) {
    let page = context.new_page().await.expect("another tab");
    page.goto(&format!("{}/account/sign-in", world.base_url), None)
        .await
        .expect("the sign in page opened");
    page.locator(r#"section.dialog input[name="emailAddress"]"#)
        .fill(address, None)
        .await
        .expect("the email address filled in");
    page.locator(r#"section.dialog input[name="password"]"#)
        .fill(password, None)
        .await
        .expect("the password filled in");
    page.locator(r#"section.dialog button[type="submit"]"#)
        .click(None)
        .await
        .expect("the button pressed");
    page.wait_for_load_state(None)
        .await
        .expect("the page loaded");
    let _ = page.close().await;
}

// Another device ----------------------------------------------------------------------------------

#[given(
    expr = "the reader has signed in on another browser as {string} with the password {string}"
)]
async fn the_reader_has_signed_in_on_another_browser(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    let context = another_browser(world).await;
    sign_in_on(world, &context, &address, &password).await;
}

#[when(expr = "the reader signs in on another browser as {string} with the password {string}")]
async fn the_reader_signs_in_on_another_browser(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    let context = another_browser(world).await;
    sign_in_on(world, &context, &address, &password).await;
}

#[then("the other browser is signed out")]
async fn the_other_browser_is_signed_out(world: &mut WebWorld) {
    assert_eq!(
        signed_in_account(other_of(world)).await,
        None,
        "The other browser still has a session."
    );
}

#[then(expr = "the reader is signed in on the other browser to the account for {string}")]
async fn the_reader_is_signed_in_on_the_other_browser(world: &mut WebWorld, address: String) {
    assert_eq!(
        signed_in_account(other_of(world)).await,
        Some(account_id_for(&address).await)
    );
}

// Coming back -------------------------------------------------------------------------------------

// Once every so many days for a stretch of them, each visit starting the session's life again:
// what a reader who keeps coming back does.
#[given(expr = "the home page has been opened every {int} days for {int} days")]
async fn the_home_page_has_been_opened_every_days_for_days(
    world: &mut WebWorld,
    every: i64,
    stretch: i64,
) {
    // Until the stretch is behind it rather than until the next visit would pass it: a loop that
    // stopped short would say 400 days and try 360.
    let mut passed = 0;
    while passed < stretch {
        passes(every * A_DAY).await;
        open_home(world).await;
        passed += every;
    }
}

// A browser closed and opened again keeps what it was given to keep, and forgets what it was not:
// a cookie with no life of its own goes with the window it was given in.
#[when("the browser is closed and opened again")]
async fn the_browser_is_closed_and_opened_again(world: &mut WebWorld) {
    let kept: Vec<Cookie> = world
        .context()
        .cookies(None)
        .await
        .expect("the browser's cookies")
        .into_iter()
        .filter(|cookie| cookie.expires > 0.0)
        .collect();
    let opened = another_browser(world).await;
    opened.add_cookies(&kept).await.expect("the cookies kept");
    if let Some(first) = world.context.take() {
        let _ = first.close().await;
    }
    open_page(world, &opened).await;
    world.context = Some(opened);
}

// What is kept ------------------------------------------------------------------------------------

#[then("no row of the sessions table contains the session's id")]
async fn no_row_of_the_sessions_table_contains_the_sessions_id(world: &mut WebWorld) {
    let cookie = cookie_of(world.context())
        .await
        .expect("The browser holds no session.");
    assert!(
        !sessions_hold(&cookie.value).await,
        "A row of the sessions holds the session's id."
    );
}

#[then(regex = r#"^the account for "([^"]*)" has (\d+) sessions?$"#)]
async fn the_account_for_has_sessions(_world: &mut WebWorld, address: String, count: usize) {
    assert_eq!(sessions_of(&address).await, count);
}

// An id of somebody else's making, planted in the browser before anybody signs in: signing in must
// not carry it on.
#[given("the browser holds a session id it was given before signing in")]
async fn the_browser_holds_a_session_id_it_was_given_before_signing_in(world: &mut WebWorld) {
    let host = url::Url::parse(&world.base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| "127.0.0.1".to_owned());
    let planted = "an id somebody else chose";
    world.keep(Planted(planted.to_owned()));
    world
        .context()
        .add_cookies(&[Cookie::new(SESSION_COOKIE, planted).domain(host)])
        .await
        .expect("the cookie planted");
}

#[then("the browser's session id is not the one it held before")]
async fn the_browsers_session_id_is_not_the_one_it_held_before(world: &mut WebWorld) {
    let now = cookie_of(world.context())
        .await
        .expect("The browser holds no session.");
    assert_ne!(
        Some(&now.value),
        world.kept::<Planted>().map(|Planted(planted)| planted)
    );
}

// Signing out -------------------------------------------------------------------------------------

// From the menu, as a reader does: the menu is opened, and the button in it pressed. It is a form
// that posts, never a link, so that another site cannot sign a reader out by putting the link in
// an image.
#[given("the reader signs out")]
#[when("the reader signs out")]
async fn the_reader_signs_out(world: &mut WebWorld) {
    open_home(world).await;
    let page = world.page();
    page.locator("details.account-menu > summary")
        .click(None)
        .await
        .expect("the account menu opened");
    let button = page
        .locator(r#"details.account-menu form[action="/account/sign-out"] button[type="submit"]"#);
    button
        .wait_for(
            WaitForOptions::builder()
                .state(WaitForState::Visible)
                .build(),
        )
        .await
        .expect("the button to sign out shown");
    button.click(None).await.expect("the button pressed");
    page.wait_for_load_state(None)
        .await
        .expect("the page loaded");
}

#[given("a copy of the session's cookie has been taken")]
async fn a_copy_of_the_sessions_cookie_has_been_taken(world: &mut WebWorld) {
    let cookie = cookie_of(world.context())
        .await
        .expect("The browser holds no session.");
    world.keep(Copy(cookie));
}

#[when("the home page is opened with the copy of the cookie")]
async fn the_home_page_is_opened_with_the_copy_of_the_cookie(world: &mut WebWorld) {
    let Copy(copy) = world.kept::<Copy>().expect("No copy was taken.");
    world
        .context()
        .add_cookies(std::slice::from_ref(copy))
        .await
        .expect("the copy put back");
    open_home(world).await;
}

// Said of the answer rather than of the jar: a browser counts a cookie's life from when it was
// given it, so a cookie sent again with its whole life is the only thing that keeps a reader who
// comes back signed in.
#[then("the answer gives the session's cookie its 90 days again")]
async fn the_answer_gives_the_sessions_cookie_its_90_days_again(world: &mut WebWorld) {
    let said = world
        .kept::<SetCookies>()
        .map_or_default(|SetCookies(said)| said.as_str());
    assert!(
        said.contains(&format!("{SESSION_COOKIE}=")),
        "The answer set no session cookie: {said}"
    );
    assert!(
        said.contains(&format!("Max-Age={}", 90 * 24 * 60 * 60)),
        "The cookie was not given its 90 days: {said}"
    );
}
