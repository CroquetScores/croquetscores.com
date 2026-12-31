//! The API keys page of the administrator (`api_keys.feature`), in a real browser. A key is named
//! as the page heads it, by its account's name and its label, which is how a reader finds one
//! among many.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::FilterOptions;

use crate::admin_home_tournaments::answer_to;
use crate::support::asking::http::client;
use crate::support::locales::languages::unmarked;
use crate::support::locales::words::words_for;
use crate::support::on_pages::pressed_twice::press_twice_at_once;
use crate::support::running::control::session_for;
use crate::support::running::held_back::hold_back;
use crate::support::world::WebWorld;

const PAGE: &str = "/admin/administrator/api-keys";

async fn open(world: &WebWorld) {
    world
        .page()
        .goto(&format!("{}{PAGE}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("The API keys page did not open: {failure}"));
}

#[given("the API keys administrator page is open")]
async fn the_api_keys_administrator_page_is_open(world: &mut WebWorld) {
    open(world).await;
}

#[when("the API keys administrator page is opened")]
async fn the_api_keys_administrator_page_is_opened(world: &mut WebWorld) {
    open(world).await;
}

/// Makes a key as its owner makes one, by the page that makes them, so that nothing of the site's
/// code is named here: a reader's own session and the form's own fields, sent as a browser sends
/// them.
///
/// # Panics
///
/// Where the site will not make the key.
async fn make_key(world: &WebWorld, address: &str, label: &str, write: bool) {
    let session = session_for(address).await;
    let mut form = vec![("label", label)];
    if write {
        form.push(("write", "on"));
    }
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(form)
        .finish();
    let answer = client()
        .post(format!("{}/account/api-keys/new", world.base_url))
        .header("cookie", format!("session={session}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The page that makes keys did not answer: {failure}"));
    let status = answer.status().as_u16();
    assert_eq!(status, 200, "The site would not make the key: {status}.");
}

#[given(expr = "{string} has made a key labelled {string}")]
async fn has_made_a_key_labelled(world: &mut WebWorld, address: String, label: String) {
    make_key(world, &address, &label, false).await;
}

#[given(expr = "{string} has made a key labelled {string} that may write")]
async fn has_made_a_key_labelled_that_may_write(
    world: &mut WebWorld,
    address: String,
    label: String,
) {
    make_key(world, &address, &label, true).await;
}

/// A key as a feature names it, "Sam Someone: `CroquetUniverse`": its account's name, then its
/// label. It is the row of the account's table with that label.
fn key_called(world: &WebWorld, heading: &str) -> Locator {
    let (owner, label) = heading.split_once(": ").unwrap_or((heading, ""));
    let page = world.page();
    page.locator("section[data-owner]")
        .filter(
            FilterOptions::default().has(
                page.locator("h2")
                    .filter(FilterOptions::default().has_text(owner)),
            ),
        )
        .locator("tr[data-key]")
        .filter(
            FilterOptions::default().has(
                page.locator("[data-label]")
                    .filter(FilterOptions::default().has_text(label)),
            ),
        )
}

fn field(world: &WebWorld, heading: &str, name: &str) -> Locator {
    key_called(world, heading).locator(format!(r#"input[name="{name}"]"#))
}

/// Waits for the key named `heading` to be on the page.
///
/// # Panics
///
/// Where it never comes.
async fn key_shown(world: &WebWorld, heading: &str) {
    key_called(world, heading)
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The key {heading} is not on the page: {failure}"));
}

#[then("the page says no keys work")]
async fn the_page_says_no_keys_work(world: &mut WebWorld) {
    let said = world
        .page()
        .locator("[data-none]")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    assert_eq!(
        unmarked(&said.unwrap_or_default()),
        words_for("admin.apiKeys.none")
    );
}

#[given(expr = "the key {string} is on the page")]
#[then(expr = "the key {string} is on the page")]
async fn the_key_is_on_the_page(world: &mut WebWorld, heading: String) {
    key_shown(world, &heading).await;
    let count = key_called(world, &heading)
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The keys could not be counted: {failure}"));
    assert_eq!(count, 1, "The page has {count} keys {heading}.");
}

async fn scope_of(world: &WebWorld, heading: &str) -> String {
    key_called(world, heading)
        .locator("[data-scope]")
        .get_attribute("data-scope")
        .await
        .unwrap_or_else(|failure| panic!("The key's scope could not be read: {failure}"))
        .unwrap_or_default()
}

#[then(expr = "the key {string} may only read")]
async fn the_key_may_only_read(world: &mut WebWorld, heading: String) {
    assert_eq!(scope_of(world, &heading).await, "read");
}

#[then(expr = "the key {string} may read and write")]
async fn the_key_may_read_and_write(world: &mut WebWorld, heading: String) {
    assert_eq!(scope_of(world, &heading).await, "write");
}

async fn value_of(world: &WebWorld, heading: &str, name: &str) -> String {
    key_shown(world, heading).await;
    field(world, heading, name)
        .input_value(None)
        .await
        .unwrap_or_else(|failure| panic!("The key's {name} could not be read: {failure}"))
}

#[then(expr = "the requests a minute of the key {string} are {string}")]
async fn the_requests_a_minute_of_the_key_are(
    world: &mut WebWorld,
    heading: String,
    value: String,
) {
    assert_eq!(value_of(world, &heading, "perMinute").await, value);
}

#[then(expr = "the requests a day of the key {string} are {string}")]
async fn the_requests_a_day_of_the_key_are(world: &mut WebWorld, heading: String, value: String) {
    assert_eq!(value_of(world, &heading, "perDay").await, value);
}

async fn type_into(world: &WebWorld, heading: &str, name: &str, value: &str) {
    field(world, heading, name)
        .fill(value, None)
        .await
        .unwrap_or_else(|failure| panic!("The key's {name} could not be typed in: {failure}"));
}

#[given(expr = "{string} is typed for the requests a minute of the key {string}")]
async fn is_typed_for_the_requests_a_minute_of_the_key(
    world: &mut WebWorld,
    value: String,
    heading: String,
) {
    type_into(world, &heading, "perMinute", &value).await;
}

#[given(expr = "{string} is typed for the requests a day of the key {string}")]
async fn is_typed_for_the_requests_a_day_of_the_key(
    world: &mut WebWorld,
    value: String,
    heading: String,
) {
    type_into(world, &heading, "perDay", &value).await;
}

// Until what pressing it sent has been answered, watched for before the press so that the answer
// cannot be missed.
#[given(expr = "Save is pressed for the key {string}")]
#[when(expr = "Save is pressed for the key {string}")]
async fn save_is_pressed_for_the_key(world: &mut WebWorld, heading: String) {
    let answered = answer_to(world.page(), |path, _| path == "/api/site/api-keys/limits").await;
    key_called(world, &heading)
        .locator(r#"button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("Save could not be pressed: {failure}"));
    answered.status().await;
}

// As another administrator would, whose page this one knows nothing of.
#[given(expr = "the requests a minute of the key {string} have been changed to {int} elsewhere")]
async fn the_requests_a_minute_of_the_key_have_been_changed_elsewhere(
    world: &mut WebWorld,
    heading: String,
    value: u32,
) {
    let id = key_called(world, &heading)
        .get_attribute("data-key")
        .await
        .unwrap_or_else(|failure| panic!("The key could not be read: {failure}"))
        .expect("the key's id");
    let session = session_for("admin@example.com").await;
    let answer = client()
        .post(format!("{}/api/site/api-keys/limits", world.base_url))
        .header("cookie", format!("session={session}"))
        .header("content-type", "application/json")
        .body(serde_json::json!({ "keyId": id, "perMinute": value, "perDay": 10000 }).to_string())
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The limits were not answered: {failure}"));
    let status = answer.status().as_u16();
    assert!(
        status < 300,
        "The site would not change the limits: {status}."
    );
}

#[given("the next list of the keys is held back")]
async fn the_next_list_of_the_keys_is_held_back(world: &mut WebWorld) {
    // The page's own first list is let come, or it would be the one held back.
    key_called(world, "Sam Someone: CroquetUniverse")
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The keys are not on the page: {failure}"));
    hold_back(world, "GET", |path| path == "/api/site/api-keys").await;
}

// The page asks as soon as a save is answered, and nothing on it says that it has.
#[given("the page has asked for the keys again")]
#[when("the page has asked for the keys again")]
async fn the_page_has_asked_for_the_keys_again(_world: &mut WebWorld) {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
}

#[given(expr = "Save is pressed twice at once for the key {string}")]
#[when(expr = "Save is pressed twice at once for the key {string}")]
async fn save_is_pressed_twice_at_once_for_the_key(world: &mut WebWorld, heading: String) {
    let save = key_called(world, &heading).locator(r#"button[type="submit"]"#);
    press_twice_at_once(&save, &format!("Save for {heading}")).await;
}

#[then(expr = "the key {string} is refused with {string}")]
async fn the_key_is_refused_with(world: &mut WebWorld, heading: String, code: String) {
    let message =
        key_called(world, &heading).locator(format!(r#".field-message[data-refused~="{code}"]"#));
    message.wait_for(None).await.unwrap_or_else(|failure| {
        panic!("The key {heading} is not refused with {code}: {failure}")
    });
    let count = message
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The refusals could not be counted: {failure}"));
    assert_eq!(
        count, 1,
        "The key {heading} is refused {count} times with {code}."
    );
}

#[then(expr = "the page says it was refused with {string}")]
async fn the_page_says_it_was_refused_with(world: &mut WebWorld, code: String) {
    let said = world.page().locator(".people-refused");
    said.wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("The page says nothing was refused: {failure}"));
    let refused = said
        .get_attribute("data-refused")
        .await
        .unwrap_or_else(|failure| panic!("The refusal could not be read: {failure}"));
    assert_eq!(refused.as_deref(), Some(code.as_str()));
}

async fn headings_for_accounts(world: &WebWorld) -> usize {
    world
        .page()
        .locator("section[data-owner]")
        .first()
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("No account is on the page: {failure}"));
    world
        .page()
        .locator("section[data-owner] h2")
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The headings could not be counted: {failure}"))
}

#[then(expr = "the page has {int} heading for accounts")]
async fn the_page_has_heading_for_accounts(world: &mut WebWorld, count: usize) {
    assert_eq!(headings_for_accounts(world).await, count);
}

#[then(expr = "the page has {int} headings for accounts")]
async fn the_page_has_headings_for_accounts(world: &mut WebWorld, count: usize) {
    assert_eq!(headings_for_accounts(world).await, count);
}
