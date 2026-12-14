//! Who is signed in, for the scenarios that need somebody to be. The account is made by the
//! site's own control and signed in to for real, with a session the browser holds as it would
//! after signing in, so that a scenario about what a signed-in reader sees is about a reader the
//! site could have. The TypeScript harness's was `specs/web/support/readers.ts`.
use std::time::{SystemTime, UNIX_EPOCH};

use cucumber::{given, then, when};
use playwright_rs::protocol::{ClearCookiesOptions, Cookie};
use serde_json::json;
use url::Url;

use super::control::{
    AccountToMake, Method, Who, account_of_session, accounts_for, call, change_role,
    details_of_account, failed_sign_ins_as, make_account, say_failed_sign_ins_happened,
    session_for,
};
use super::evaluate_with::evaluate_with;
use super::languages::unmarked;
use super::marks::unmarked_within;
use super::pages::wait_for_address;
use super::words::words_for;
use super::world::WebWorld;

// As the site sets it, 90 days and all: a cookie with no end is one a browser drops when it is
// closed.
const SESSION_LASTS: u64 = 90 * 24 * 60 * 60;

/// Has this scenario's browser ask as a reader signed in as `address`, having made the account
/// first, with `roles`, where `make_it`.
///
/// # Panics
///
/// Where the scenario has no browser, or the site will not make the account or sign in to it.
pub async fn sign_in_as(world: &WebWorld, address: &str, roles: &[&str], make_it: bool) {
    let context = world
        .context
        .as_ref()
        .unwrap_or_else(|| panic!("This scenario has no browser."));
    if make_it {
        make_account(&AccountToMake {
            email_address: address.to_owned(),
            roles: Some(roles.iter().map(|&role| role.to_owned()).collect()),
            ..AccountToMake::default()
        })
        .await;
    }
    let session = session_for(address).await;
    // Counted from the machine's clock, because that is the clock the browser counts it by.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs();
    #[expect(
        clippy::cast_precision_loss,
        reason = "seconds since 1970 are far below where a double stops holding every whole number"
    )]
    let expires = (now + SESSION_LASTS) as f64;
    // Given by the site's address, which says its domain and path, and so with neither of its own:
    // Playwright refuses a cookie that says both.
    let cookie = Cookie::new("session", session)
        .url(world.base_url.clone())
        .http_only(true)
        .secure(true)
        .same_site("Lax")
        .expires(expires);
    context
        .add_cookies(&[cookie])
        .await
        .expect("the browser given the session");
}

#[given(expr = "a reader signed in as {string}")]
async fn a_reader_signed_in_as(world: &mut WebWorld, address: String) {
    // An account the scenario made is signed in to, and one it did not is made first, as signing
    // in to one assumes.
    let make_it = !world.account_names.contains_key(&address);
    sign_in_as(world, &address, &[], make_it).await;
}

#[given("nobody is signed in")]
async fn nobody_is_signed_in(world: &mut WebWorld) {
    if let Some(context) = &world.context {
        context
            .clear_cookies(ClearCookiesOptions::default().name("session"))
            .await
            .expect("the session forgotten by the browser");
    }
    world.api_session = None;
}

// An account that is there, whether or not anybody is signed in to it.
#[given(expr = "{string} has an account, confirmed")]
async fn has_an_account_confirmed(world: &mut WebWorld, address: String) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    // Said of an account a signed in reader already has, it is that one.
    if accounts_for(&address).await > 0 {
        return;
    }
    make_account(&AccountToMake {
        email_address: address,
        ..AccountToMake::default()
    })
    .await;
}

// An account with a name and a password a scenario goes on to sign in with.
#[given(expr = "{string} has an account, confirmed, called {string}, with the password {string}")]
async fn has_an_account_confirmed_called_with_the_password(
    world: &mut WebWorld,
    address: String,
    name: String,
    password: String,
) {
    world.account_names.insert(address.clone(), name.clone());
    make_account(&AccountToMake {
        email_address: address,
        name: Some(name),
        password: Some(password),
        ..AccountToMake::default()
    })
    .await;
}

#[given(expr = "{string} has an account, confirmed, with the password {string}")]
async fn has_an_account_confirmed_with_the_password(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    make_account(&AccountToMake {
        email_address: address,
        password: Some(password),
        ..AccountToMake::default()
    })
    .await;
}

// Signed in as the account's owner would be, which the site holds as a session. The password is
// the one the account was made with, and what is said is that the reader knows it: a session is
// what signing in with it comes to.
// A scenario with no browser holds the session as the cookie its plain requests carry
// (plain_requests.rs).
#[given(expr = "the reader has signed in as {string} with the password {string}")]
async fn the_reader_has_signed_in_as_with_the_password(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    // An account the scenario has not made is made with that password, as signing in to one
    // assumes it is there.
    if !world.account_names.contains_key(&address) {
        make_account(&AccountToMake {
            email_address: address.clone(),
            password: Some(password),
            ..AccountToMake::default()
        })
        .await;
    }
    if world.context.is_none() {
        world.api_session = Some(session_for(&address).await);
        return;
    }
    sign_in_as(world, &address, &[], false).await;
}

#[given(expr = "the account for {string} has been forgotten")]
async fn the_account_for_has_been_forgotten(_world: &mut WebWorld, address: String) {
    let answer = call(
        Method::Post,
        "/accounts/forget",
        Some(json!({ "emailAddress": address })),
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "The site would not forget the account: {} {}",
        answer.status, answer.body
    );
}

// Where the reader ended up when they were not signed in.
#[then("the sign in page is shown")]
async fn the_sign_in_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), "/account/sign-in");
    let heading = unmarked(
        &world
            .page()
            .locator("main h1")
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"))
            .unwrap_or_default(),
    );
    assert_eq!(heading, "Sign in");
}

// Signed out as the account menu signs a reader out, so that the session is ended rather than
// only forgotten by the browser. Posted from the page, so that it goes with the browser's own
// cookie, which a request from outside the browser does not send to a site served over plain
// http.
#[given("the reader has signed out")]
async fn the_reader_has_signed_out(world: &mut WebWorld) {
    let page = world.page();
    // Once signing in has finished, which it has not until the browser has left the sign in page.
    wait_for_address(page, |url| url.path() != "/account/sign-in").await;
    let site = Url::parse(&world.base_url).expect("the site's address");
    if Url::parse(&page.url()).ok().map(|at| at.origin()) != Some(site.origin()) {
        page.goto(site.as_str(), None)
            .await
            .unwrap_or_else(|failure| panic!("The site would not open: {failure}"));
    }
    let status: u16 = evaluate_with(
        page,
        r#"async (path) =>
          (await fetch(path, { method: "POST", redirect: "manual" })).status"#,
        &"/account/sign-out",
    )
    .await;
    // A redirect not followed is answered to a script as status 0, and the redirect is what
    // signing out answers with.
    assert_eq!(status, 0, "Signing out answered {status}.");
}

// An account made by signing in with Google, which has no password.
#[given(expr = "{string} has an account, confirmed, with no password")]
async fn has_an_account_confirmed_with_no_password(world: &mut WebWorld, address: String) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    make_account(&AccountToMake {
        email_address: address,
        no_password: Some(true),
        ..AccountToMake::default()
    })
    .await;
}

// Signed in through the form, as a reader signs in: from the sign in page, which a scenario that
// has not opened it opens.
#[when(expr = "the reader signs in as {string} with the password {string}")]
async fn the_reader_signs_in_as_with_the_password(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    let page = world.page();
    let on_sign_in = Url::parse(&page.url()).is_ok_and(|at| at.path() == "/account/sign-in");
    if !on_sign_in {
        page.goto(&format!("{}/account/sign-in", world.base_url), None)
            .await
            .unwrap_or_else(|failure| panic!("The sign in page would not open: {failure}"));
    }
    page.locator(r#"section.dialog input[name="emailAddress"]"#)
        .fill(&address, None)
        .await
        .unwrap_or_else(|failure| panic!("The email address could not be typed: {failure}"));
    page.locator(r#"section.dialog input[name="password"]"#)
        .fill(&password, None)
        .await
        .unwrap_or_else(|failure| panic!("The password could not be typed: {failure}"));
    page.locator(r#"section.dialog button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The form could not be sent: {failure}"));
    page.wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

// An account that has registered and not yet followed the link it was sent.
#[given(expr = "{string} has an account, not confirmed")]
async fn has_an_account_not_confirmed(world: &mut WebWorld, address: String) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    make_account(&AccountToMake {
        email_address: address,
        confirmed: Some(false),
        ..AccountToMake::default()
    })
    .await;
}

// Said by more than one page: the sign in page says it above its fields, and the new
// confirmation link page says it as the whole of what it has to say.
#[then("the reader is told to try again later")]
async fn the_reader_is_told_to_try_again_later(world: &mut WebWorld) {
    let content = unmarked(
        &world
            .page()
            .locator("main")
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
            .unwrap_or_default(),
    );
    let said = [
        words_for("signIn.tryAgainLater"),
        words_for("newConfirmationLink.tooMany.explanation"),
        words_for("forgotPassword.tryAgainLater"),
        words_for("registrationsSuspended.tryAgainLater"),
    ];
    assert!(
        said.iter().any(|each| content.contains(each)),
        "No page says to try again later."
    );
}

// An account the old site had, brought over with its password kept the old way.
#[given(
    expr = "{string} has an account brought over from the old site, with the password {string}"
)]
async fn has_an_account_brought_over_from_the_old_site(
    world: &mut WebWorld,
    address: String,
    password: String,
) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    make_account(&AccountToMake {
        email_address: address,
        password: Some(password),
        from_the_old_site: Some(true),
        ..AccountToMake::default()
    })
    .await;
}

// What has failed before, written where the page counts it, at a few minutes ago so that it is
// inside the hour whatever moment the scenario is at.
#[given(expr = "signing in as {string} has failed {int} times in the last hour")]
async fn signing_in_as_has_failed_times(_world: &mut WebWorld, address: String, times: u32) {
    say_failed_sign_ins_happened(Who::EmailAddress(&address), times, 5).await;
}

#[given(expr = "this IP address has failed to sign in {int} times in the last hour")]
async fn this_ip_address_has_failed_to_sign_in_times(_world: &mut WebWorld, times: u32) {
    say_failed_sign_ins_happened(Who::IpAddress("127.0.0.1"), times, 5).await;
}

#[then(regex = r#"^signing in as "([^"]*)" has been counted (\d+) times?$"#)]
async fn signing_in_as_has_been_counted(_world: &mut WebWorld, address: String, times: usize) {
    assert_eq!(failed_sign_ins_as(&address).await, times);
}

// The account the browser's session cookie signs in to, which the site says.
#[then(expr = "the reader is signed in to the account for {string}")]
async fn the_reader_is_signed_in_to_the_account_for(world: &mut WebWorld, address: String) {
    let cookies = match &world.context {
        Some(context) => context
            .cookies(None)
            .await
            .expect("the browser's cookies read"),
        None => Vec::new(),
    };
    let cookie = cookies
        .into_iter()
        .find(|each| each.name == "session")
        .unwrap_or_else(|| panic!("The browser holds no session."));
    assert_eq!(
        account_of_session(&cookie.value).await,
        Some(details_of_account(&address).await.id)
    );
}

#[given(expr = "{string} has been given the role {string}")]
async fn has_been_given_the_role(_world: &mut WebWorld, address: String, role: String) {
    change_role(&address, &role_called(&role), false).await;
}

#[given(expr = "{string} has had the role {string} taken away")]
async fn has_had_the_role_taken_away(_world: &mut WebWorld, address: String, role: String) {
    change_role(&address, &role_called(&role), true).await;
}

// A role as a feature names it, "Administrator" or "World Ranking Officer", and as the account
// keeps it.
fn role_called(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

// The sign in page, as a reader opens it from a link or by typing its address.
async fn open_sign_in(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}/account/sign-in", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The sign in page would not open: {failure}"));
}

#[given("the sign in page is open")]
async fn the_sign_in_page_is_open(world: &mut WebWorld) {
    open_sign_in(world).await;
}

#[when("the sign in page is opened")]
async fn the_sign_in_page_is_opened(world: &mut WebWorld) {
    open_sign_in(world).await;
}

#[then("the page links to the forgot password page once")]
async fn the_page_links_to_the_forgot_password_page_once(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(r#"main a[href="/account/forgot-password"]"#)
            .count()
            .await
            .expect("the links counted"),
        1
    );
}

// Accounts said in the words the navigation's features say them in.
#[given(expr = "an account for {string}, confirmed")]
async fn an_account_for_confirmed(world: &mut WebWorld, address: String) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    if accounts_for(&address).await > 0 {
        return;
    }
    make_account(&AccountToMake {
        email_address: address,
        ..AccountToMake::default()
    })
    .await;
}

#[given(expr = "an account for {string}, confirmed, with no password")]
async fn an_account_for_confirmed_with_no_password(world: &mut WebWorld, address: String) {
    world
        .account_names
        .insert(address.clone(), "Sam Someone".to_owned());
    make_account(&AccountToMake {
        email_address: address,
        no_password: Some(true),
        ..AccountToMake::default()
    })
    .await;
}

#[then("the last item in the header navigation is the account menu")]
async fn the_last_item_in_the_header_navigation_is_the_account_menu(world: &mut WebWorld) {
    let last = world
        .page()
        .locator("header .site-bar-inner > *")
        .last()
        .get_attribute("class")
        .await
        .expect("the header's last item read")
        .unwrap_or_default();
    assert!(
        last.contains("account-menu"),
        "The header's last item is {last}."
    );
}

#[then("every word in the navigation is in the test locale")]
async fn every_word_in_the_navigation_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, "header .menu-links", &[]).await;
    assert!(
        stray.is_empty(),
        "Words in the navigation came from elsewhere: {stray:?}"
    );
}

// An account with a name, which a scenario about people names it by.
#[given(expr = "{string} has an account, confirmed, called {string}")]
async fn has_an_account_confirmed_called(world: &mut WebWorld, address: String, name: String) {
    world.account_names.insert(address.clone(), name.clone());
    make_account(&AccountToMake {
        email_address: address,
        name: Some(name),
        ..AccountToMake::default()
    })
    .await;
}
