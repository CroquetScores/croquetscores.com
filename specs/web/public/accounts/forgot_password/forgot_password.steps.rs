//! A reader who has forgotten their password, in a real browser: asking for a way back in,
//! following the link that arrives, and choosing a new password.
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use cucumber::{given, then, when};
use playwright_rs::APIResponse;
use playwright_rs::protocol::FetchOptions;
use url::Url;

use crate::support::asking::headers::telling;
use crate::support::browsing::browser::with_scripting;
use crate::support::browsing::network::network_idle;
use crate::support::locales::languages::unmarked;
use crate::support::locales::words::words_for;
use crate::support::on_pages::pages::{loaded, opened};
use crate::support::running::control::{
    QueuedEmail, actions_judged, ask_for_a_way_back, check_password_of, emails_for, latest_link_to,
    say_ways_back_were_asked, tokens_judged,
};
use crate::support::stand_ins::recaptcha::action_asked_for;
use crate::support::world::WebWorld;

const FORGOT_PASSWORD: &str = "/account/forgot-password";
const SET_NEW_PASSWORD: &str = "/account/set-new-password";
const DIALOG: &str = "section.dialog";

// What Google is told the form is.
const ACTION: &str = "forgot_password";

// The field Google's script fills in, and a token it might have: for a form sent by the scenario
// and not by the page, which has no script to fill it.
const TOKEN_FIELD: &str = "recaptchaToken";
const A_TOKEN: &str = "a token reCAPTCHA's script filled in";

// Opening it ---------------------------------------------------------------------------------

async fn open(world: &WebWorld) {
    opened(world, FORGOT_PASSWORD).await;
}

// The scenarios' browser has scripting switched off unless a step asks for it back, so this is only
// the opening; it is said because it is what the scenario is about. Waited for until the refresh
// that takes the reader away has, so that a step after it reads the page they came to.
#[given("the reader is sent from the forgot password page to be told why")]
#[when("the forgot password page is opened with scripting off")]
async fn the_forgot_password_page_is_opened_with_scripting_off(world: &mut WebWorld) {
    world
        .page()
        .goto(&format!("{}{FORGOT_PASSWORD}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{FORGOT_PASSWORD} would not open: {failure}"));
    world
        .page()
        .wait_for_url("**/account/java-script-required*", None)
        .await
        .unwrap_or_else(|failure| panic!("The reader was not sent away: {failure}"));
}

// A header saying the request was forwarded from somewhere else, which the scenarios' application
// is told to believe.
#[given("the forgot password page is open with scripting on from another IP address")]
async fn the_forgot_password_page_is_open_from_another_ip_address(world: &mut WebWorld) {
    with_scripting(world, None).await;
    telling(world, "x-forwarded-for", "198.51.100.7").await;
    open(world).await;
}

#[then("the forgot password page is shown")]
async fn the_forgot_password_page_is_shown(world: &mut WebWorld) {
    // Still there once the page has settled: a refresh that was going to happen would have by then.
    network_idle(world).await;
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), FORGOT_PASSWORD);
    let heading = world
        .page()
        .locator("main h1")
        .text_content()
        .await
        .expect("the heading read")
        .unwrap_or_default();
    assert_eq!(unmarked(&heading), words_for("forgotPassword.title"));
}

// Asking -------------------------------------------------------------------------------------

/// Where the scenario's form was sent from, so that a second asking is the same one again, and
/// the address it asked for.
struct Asked {
    action: String,
    address: String,
}

async fn ask(world: &mut WebWorld, address: &str) {
    let at = Url::parse(&world.page().url()).ok();
    if at.as_ref().map(Url::path) != Some(FORGOT_PASSWORD) {
        open(world).await;
    }
    let action = world
        .page()
        .locator(format!("{DIALOG} form"))
        .get_attribute("action")
        .await
        .unwrap_or_else(|failure| panic!("The form could not be read: {failure}"))
        .unwrap_or_else(|| FORGOT_PASSWORD.to_owned());
    world.keep(Asked {
        action,
        address: address.to_owned(),
    });
    let page = world.page();
    page.locator(format!(r#"{DIALOG} input[name="emailAddress"]"#))
        .fill(address, None)
        .await
        .unwrap_or_else(|failure| panic!("The address could not be typed: {failure}"));
    page.locator(format!(r#"{DIALOG} button[type="submit"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    loaded(world).await;
}

#[given(expr = "the reader asks for a way back in for {string}")]
#[when(expr = "the reader asks for a way back in for {string}")]
async fn the_reader_asks_for_a_way_back_in_for(world: &mut WebWorld, address: String) {
    ask(world, &address).await;
}

// A form sent with nothing in the token field, which is what a browser that never ran the script
// sends. Scripting is on all the same, because a reader without it is sent away before the form
// arrives: this is the half of the rule about a form that reaches the site unjudged.
#[when(expr = "an asking for a way back in for {string} arrives without reCAPTCHA's judgement")]
async fn an_asking_arrives_without_recaptchas_judgement(world: &mut WebWorld, address: String) {
    world.recaptcha_blocked.store(true, Ordering::SeqCst);
    with_scripting(world, None).await;
    ask(world, &address).await;
}

#[then("the token was asked for as one for asking for a way back in")]
async fn the_token_was_asked_for_as_one_for_asking_for_a_way_back_in(world: &mut WebWorld) {
    assert_eq!(action_asked_for(world).await.as_deref(), Some(ACTION));
}

#[then("the token was judged as one for asking for a way back in")]
async fn the_token_was_judged_as_one_for_asking_for_a_way_back_in(_world: &mut WebWorld) {
    assert_eq!(actions_judged().await, [ACTION]);
}

#[then("reCAPTCHA judged no token")]
async fn recaptcha_judged_no_token(_world: &mut WebWorld) {
    assert_eq!(tokens_judged().await, Vec::<String>::new());
}

/// The fields of a form, written as a browser writes them, since the browser's request context is
/// given its body as text here and not as fields.
fn form_of(fields: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(fields)
        .finish()
}

/// Posts `form` to `path` with the browser's own request context, which sends what the browser
/// would and does not draw what it is answered.
async fn posted(
    world: &WebWorld,
    path: &str,
    headers: &[(&str, &str)],
    form: String,
    follow_redirects: bool,
) -> APIResponse {
    let mut sent: HashMap<String, String> = headers
        .iter()
        .map(|&(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    sent.insert(
        "content-type".to_owned(),
        "application/x-www-form-urlencoded".to_owned(),
    );
    let mut options = FetchOptions::builder()
        .headers(sent)
        .post_data(form)
        .build();
    if !follow_redirects {
        options.max_redirects = Some(0);
    }
    world
        .context()
        .request()
        .await
        .expect("the browser's request context")
        .post(&format!("{}{path}", world.base_url), options)
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"))
}

// The form the reader filled in sent again as it was drawn, which is what pressing it a second
// time does. Sent from the scenario and not pressed after going back, because a browser sent back
// to the page may draw it again with an id of its own, and what is asked is what the site does
// with the one it was first given.
#[when("the reader goes back and asks again")]
async fn the_reader_goes_back_and_asks_again(world: &mut WebWorld) {
    let Asked { action, address } = world.kept::<Asked>().expect("Nothing has been asked for.");
    let answer = posted(
        world,
        action,
        &[("sec-fetch-site", "same-origin")],
        form_of(&[("emailAddress", address), (TOKEN_FIELD, A_TOKEN)]),
        false,
    )
    .await;
    assert!(answer.ok(), "It was answered {}.", answer.status());
}

// Asked for as something in front of the site asks: the host the reader typed is forwarded from
// the proxy the site trusts, 127.0.0.1. Said to come from the site itself, as a form posted from
// its own page is, so that what the scenario is about is the website and not the guard that turns
// away other sites.
async fn asked_with_host(world: &WebWorld, address: &str, host: &str) -> APIResponse {
    posted(
        world,
        FORGOT_PASSWORD,
        &[
            ("x-forwarded-host", host),
            ("sec-fetch-site", "same-origin"),
        ],
        form_of(&[("emailAddress", address), (TOKEN_FIELD, A_TOKEN)]),
        true,
    )
    .await
}

#[when(expr = "the reader asks for a way back in for {string}, on the website {string}")]
async fn the_reader_asks_for_a_way_back_in_for_on_the_website(
    world: &mut WebWorld,
    address: String,
    host: String,
) {
    let answer = asked_with_host(world, &address, &host).await;
    assert!(answer.ok(), "The asking was answered {}.", answer.status());
}

// A host the site does not answer for, as a request can be sent by anybody who writes one.
#[when(expr = "the reader asks for a way back in for {string}, with the host {string}")]
async fn the_reader_asks_for_a_way_back_in_for_with_the_host(
    world: &mut WebWorld,
    address: String,
    host: String,
) {
    let answer = asked_with_host(world, &address, &host).await;
    assert_eq!(answer.status(), 421);
}

// What has been asked already ----------------------------------------------------------------

#[given(expr = "this IP address has asked for a way back in {int} times in the last hour")]
async fn this_ip_address_has_asked_for_a_way_back_in_times_in_the_last_hour(
    _world: &mut WebWorld,
    times: u32,
) {
    // A few minutes ago, so that they are inside the hour whatever moment the scenario is at.
    say_ways_back_were_asked("127.0.0.1", times, 5).await;
}

// A link, asked for the way the page asks and taken out of the email the way a reader takes it out
// of their mail.
#[given(expr = "a link to set a new password has been sent to {string}")]
async fn a_link_to_set_a_new_password_has_been_sent_to(world: &mut WebWorld, address: String) {
    ask_for_a_way_back(&address).await;
    world.link_in_hand = Some(latest_link_to(&address, Some("Email.SetNewPassword")).await);
    world.address_in_hand = Some(address);
}

// A link made for confirming an address, followed as though it were one for setting a password:
// what a reader would do by editing the address.
#[when("the link to confirm the email address is followed as a link to set a new password")]
async fn the_link_to_confirm_the_email_address_is_followed_as_a_link_to_set_a_new_password(
    world: &mut WebWorld,
) {
    let link = world
        .link_in_hand
        .as_deref()
        .expect("The scenario has no link.");
    let followed = Url::parse(link).unwrap_or_else(|_| panic!("{link} is no address."));
    let query = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    world
        .page()
        .goto(
            &format!("{}{SET_NEW_PASSWORD}{query}", world.base_url),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The link would not open: {failure}"));
}

// Setting it ---------------------------------------------------------------------------------

async fn type_into(world: &WebWorld, field: &str, typed: &str) {
    world
        .page()
        .locator(format!(r#"{DIALOG} input[name="{field}"]"#))
        .fill(typed, None)
        .await
        .unwrap_or_else(|failure| panic!("The {field} could not be typed: {failure}"));
}

async fn send(world: &WebWorld) {
    world
        .page()
        .locator(format!(r#"{DIALOG} button[type="submit"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    loaded(world).await;
}

/// The password set, so that what it was kept as can be asked about.
struct PasswordSet(String);

#[given(expr = "the new password {string} is set")]
#[when(expr = "the new password {string} is set")]
async fn the_new_password_is_set(world: &mut WebWorld, password: String) {
    type_into(world, "password", &password).await;
    type_into(world, "passwordConfirmation", &password).await;
    send(world).await;
    world.keep(PasswordSet(password));
}

#[given(expr = "{string} is typed as the new password")]
async fn is_typed_as_the_new_password(world: &mut WebWorld, password: String) {
    type_into(world, "password", &password).await;
}

#[given(expr = "{string} is typed as the confirm password")]
async fn is_typed_as_the_confirm_password(world: &mut WebWorld, password: String) {
    type_into(world, "passwordConfirmation", &password).await;
}

#[when("the new password is sent")]
async fn the_new_password_is_sent(world: &mut WebWorld) {
    send(world).await;
}

// What happened ------------------------------------------------------------------------------

#[then("the reader is told their password has been changed")]
async fn the_reader_is_told_their_password_has_been_changed(world: &mut WebWorld) {
    let content = unmarked(
        &world
            .page()
            .locator("main")
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
            .unwrap_or_default(),
    );
    assert!(
        content.contains(words_for("setNewPassword.changed.explanation")),
        "The page does not say the password has been changed."
    );
}

/// The words of the page's content, with the test locale's marks taken out.
///
/// # Panics
///
/// Where the page cannot be read.
async fn content_of(world: &WebWorld) -> String {
    unmarked(
        &world
            .page()
            .locator("main")
            .text_content()
            .await
            .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"))
            .unwrap_or_default(),
    )
}

#[then("the reader is told their API keys have been revoked")]
async fn the_reader_is_told_their_api_keys_have_been_revoked(world: &mut WebWorld) {
    let content = content_of(world).await;
    assert!(
        content.contains(words_for("setNewPassword.changed.explanationKeysRevoked")),
        "The page does not say the account's API keys have been revoked."
    );
}

// Read on the page that says the password has been changed, so that a page saying nothing at all
// does not pass for one that says nothing of keys.
#[then("the reader is not told about API keys")]
async fn the_reader_is_not_told_about_api_keys(world: &mut WebWorld) {
    let content = content_of(world).await;
    assert!(
        content.contains(words_for("setNewPassword.changed.explanation")),
        "The page does not say the password has been changed."
    );
    assert!(
        !content.contains(words_for("setNewPassword.changed.explanationKeysRevoked")),
        "The page says the account's API keys have been revoked."
    );
}

async fn queued_for(address: &str) -> Vec<QueuedEmail> {
    emails_for(address)
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect()
}

async fn of_kind(address: &str, kind: &str) -> Vec<QueuedEmail> {
    queued_for(address)
        .await
        .into_iter()
        .filter(|email| email.kind == kind)
        .collect()
}

async fn sent_of_kind(address: &str, kind: &str) {
    let sent = of_kind(address, kind).await;
    assert!(!sent.is_empty(), "No {kind} was sent to {address}.");
}

#[then(expr = "{string} is sent a link to set a new password")]
async fn is_sent_a_link_to_set_a_new_password(_world: &mut WebWorld, address: String) {
    sent_of_kind(&address, "Email.SetNewPassword").await;
}

#[then(expr = "one link to set a new password has been sent to {string}")]
async fn one_link_to_set_a_new_password_has_been_sent_to(_world: &mut WebWorld, address: String) {
    let sent = of_kind(&address, "Email.SetNewPassword").await;
    assert_eq!(sent.len(), 1, "{} links were sent.", sent.len());
}

#[then(expr = "{string} is sent a link to register")]
async fn is_sent_a_link_to_register(_world: &mut WebWorld, address: String) {
    sent_of_kind(&address, "Email.RegisterInstead").await;
}

#[then(expr = "{string} is sent the link to confirm the email address")]
async fn is_sent_the_link_to_confirm_the_email_address(_world: &mut WebWorld, address: String) {
    sent_of_kind(&address, "Email.ConfirmAddressAgain").await;
}

// What the asking sent, and not the link registering emailed earlier, which would pass whatever
// the asking did.
async fn sent_for_a_way_back(address: &str) -> Vec<QueuedEmail> {
    queued_for(address)
        .await
        .into_iter()
        .filter(|email| email.kind != "Email.ConfirmAddress")
        .collect()
}

// On the address of the website, whatever host the request that asked for it said it was sent
// with.
#[then(expr = "the link sent to {string} is on the address of the website {string}")]
async fn the_link_sent_to_is_on_the_address_of_the_website(
    _world: &mut WebWorld,
    address: String,
    host: String,
) {
    // The website's address is its host, written the way a browser writes one.
    let own = format!("https://{host}");
    let sent = sent_for_a_way_back(&address).await;
    assert!(!sent.is_empty(), "Nothing was sent to {address}.");
    // An email carrying no link of its own (the register-instead one) points at pages by the
    // writer's address, which is the website's by the same rule; one that carries a link carries
    // it on the website's address.
    for link in sent.iter().filter_map(|email| email.link.as_deref()) {
        assert!(
            link.starts_with(&own),
            "The link is on {link}, not on {own}."
        );
    }
}

#[then(expr = "nothing is sent to {string} for a way back in")]
async fn nothing_is_sent_to_for_a_way_back_in(_world: &mut WebWorld, address: String) {
    let sent = sent_for_a_way_back(&address).await;
    assert_eq!(sent.len(), 0, "{} emails were sent.", sent.len());
}

#[then(expr = "the account for the email address {string} has a password of today's kind")]
async fn the_account_for_the_email_address_has_a_password_of_todays_kind(
    world: &mut WebWorld,
    address: String,
) {
    // Asked of the site's own hasher, which knows a hash of today's kind from one brought over by
    // how it checks it: today's needs no making again.
    let PasswordSet(password) = world
        .kept::<PasswordSet>()
        .expect("No new password has been set.");
    let checked = check_password_of(&address, password).await;
    assert!(checked.matches, "The new password does not sign in.");
    assert!(!checked.remake);
}
