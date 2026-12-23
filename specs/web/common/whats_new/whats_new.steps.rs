//! The steps of `whats_new.feature`: the alert that tells a reader there is something new, the
//! pages of what's new it is about, and how what the reader chose is kept.
use cucumber::{given, then, when};
use playwright_rs::Locator;
use playwright_rs::protocol::{BoundingBox, Cookie, FilterOptions, FulfillOptions};

use crate::support::asking::http::client;
use crate::support::browsing::page_reads::count_of;
use crate::support::locales::help_folders::{PageToWrite, help_folder_of, write_page};
use crate::support::locales::languages::unmarked;
use crate::support::locales::marks::unmarked_within;
use crate::support::world::WebWorld;

// The two pages of what's new, by what they are for, and the name each has in the help: one for
// everybody, and one for the people who run tournaments.
fn name_of(which: &str) -> &'static str {
    match which {
        "public" => "whats-new",
        "admin" => "admin/whats-new",
        _ => panic!("There is no {which} what's new."),
    }
}

// The page as the scenario says it is: English only, since a language that has not written its page
// has none, as in the real help. Written again where a scenario releases again part-way through,
// which the site reads afresh with the next request, as it does after a deploy.
async fn release(world: &mut WebWorld, which: &str, released: Option<String>) {
    let folder = help_folder_of(world).await;
    write_page(
        &folder,
        &PageToWrite {
            tag: "en".to_owned(),
            name: name_of(which).to_owned(),
            title: "What's new".to_owned(),
            html: "<h1>What's new</h1>".to_owned(),
            released,
        },
    )
    .await;
}

#[given(expr = "the {word} what's new was released on {string}")]
async fn the_whats_new_was_released_on(world: &mut WebWorld, which: String, date: String) {
    release(world, &which, Some(date)).await;
}

#[given(expr = "the {word} what's new does not say when it was released")]
async fn the_whats_new_does_not_say_when_it_was_released(world: &mut WebWorld, which: String) {
    release(world, &which, None).await;
}

// A visit ends when the browser is closed, and what a browser forgets then is the cookies given no
// lifetime. Only those of the alert are looked at, so that the reader stays who they were.
#[given("the reader's visit has ended")]
async fn the_readers_visit_has_ended(world: &mut WebWorld) {
    let context = world.context();
    let held = context.cookies(None).await.expect("the browser's cookies");
    context
        .clear_cookies(None)
        .await
        .expect("the browser's cookies cleared");
    let kept: Vec<Cookie> = held
        .into_iter()
        .filter(|cookie| !(cookie.name.starts_with("whats-new") && cookie.expires < 0.0))
        .collect();
    if !kept.is_empty() {
        context
            .add_cookies(&kept)
            .await
            .expect("the cookies put back");
    }
}

// The alert ---------------------------------------------------------------------------------------

const ALERT: &str = ".whats-new";

fn choices_of(world: &WebWorld) -> Locator {
    world.page().locator(format!("{ALERT} a, {ALERT} button"))
}

/// What within the alert, of `kind`, says `offer`, as Playwright's `hasText` finds it.
fn offered(world: &WebWorld, kind: &str, offer: &str) -> Locator {
    world
        .page()
        .locator(format!("{ALERT} {kind}"))
        .filter(FilterOptions::default().has_text(offer))
}

async fn count(found: &Locator) -> usize {
    count_of(found, "The page could not be counted").await
}

#[then("the page has the alert about what's new")]
async fn the_page_has_the_alert_about_whats_new(world: &mut WebWorld) {
    assert_eq!(count(&world.page().locator(ALERT)).await, 1);
}

#[then("the page has no alert about what's new")]
async fn the_page_has_no_alert_about_whats_new(world: &mut WebWorld) {
    assert_eq!(count(&world.page().locator(ALERT)).await, 0);
}

#[then(expr = "the alert offers {string}")]
async fn the_alert_offers(world: &mut WebWorld, offer: String) {
    let offered: Vec<String> = choices_of(world)
        .all_text_contents()
        .await
        .expect("the alert's choices read")
        .iter()
        .map(|text| unmarked(text).trim().to_owned())
        .collect();
    assert!(
        offered.contains(&offer),
        "The alert offers {}.",
        offered.join(", ")
    );
}

#[then(expr = "the alert's {string} leads to {string}")]
async fn the_alerts_leads_to(world: &mut WebWorld, offer: String, address: String) {
    let href = offered(world, "a", &offer)
        .get_attribute("href")
        .await
        .unwrap_or_else(|failure| panic!("{offer} could not be read: {failure}"));
    assert_eq!(href, Some(address));
}

#[given(expr = "the alert's {string} is followed")]
async fn the_alerts_is_followed(world: &mut WebWorld, offer: String) {
    offered(world, "a", &offer)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{offer} could not be followed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page loaded");
}

#[given(expr = "the alert's {string} is chosen")]
#[when(expr = "the alert's {string} is chosen")]
async fn the_alerts_is_chosen(world: &mut WebWorld, offer: String) {
    offered(world, "button", &offer)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("{offer} could not be chosen: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page loaded");
}

#[then("every word in the alert is in the test locale")]
async fn every_word_in_the_alert_is_in_the_test_locale(world: &mut WebWorld) {
    let stray = unmarked_within(world, ALERT, &[]).await;
    assert_eq!(
        stray,
        Vec::<String>::new(),
        "Words in the alert came from elsewhere."
    );
}

// How it is kept ----------------------------------------------------------------------------------

async fn kept(world: &WebWorld) -> Vec<Cookie> {
    let cookies: Vec<Cookie> = world
        .context()
        .cookies(None)
        .await
        .expect("the browser's cookies")
        .into_iter()
        .filter(|cookie| cookie.name.starts_with("whats-new"))
        .collect();
    assert!(!cookies.is_empty(), "Nothing was kept for the alert.");
    cookies
}

#[then(regex = r"^what the reader (?:chose|has read) is kept in a cookie marked Secure$")]
async fn what_the_reader_chose_is_kept_in_a_cookie_marked_secure(world: &mut WebWorld) {
    for cookie in kept(world).await {
        assert!(cookie.secure, "{} is not Secure.", cookie.name);
    }
}

#[then(regex = r"^what the reader (?:chose|has read) is kept in a cookie marked HttpOnly$")]
async fn what_the_reader_chose_is_kept_in_a_cookie_marked_http_only(world: &mut WebWorld) {
    for cookie in kept(world).await {
        assert!(cookie.http_only, "{} is not HttpOnly.", cookie.name);
    }
}

// Another site ------------------------------------------------------------------------------------

// Served into the browser by the scenario rather than by a second server: the address is made up,
// and the browser treats it as the separate site it names.
const ELSEWHERE: &str = "http://elsewhere.example/";

#[given(expr = "a page on another site with a button that posts {string} to the alert here")]
async fn a_page_on_another_site_with_a_button_that_posts_to_the_alert_here(
    world: &mut WebWorld,
    choice: String,
) {
    let target = format!("{}/whats-new", world.base_url);
    let body = format!(
        r#"<!doctype html>
<title>Something else entirely</title>
<form method="post" action="{target}">
  <input type="hidden" name="alert" value="public" />
  <input type="hidden" name="choice" value="{choice}" />
  <input type="hidden" name="return" value="/" />
  <button type="submit">Claim your prize</button>
</form>"#
    );
    // Only the one address is routed, which is a pattern of the whole of it with nothing in it
    // that a pattern reads as more than itself.
    world
        .page()
        .route(ELSEWHERE, move |route| {
            let body = body.clone();
            async move {
                route
                    .fulfill(
                        FulfillOptions::builder()
                            .content_type("text/html")
                            .body_string(body)
                            .build(),
                    )
                    .await
            }
        })
        .await
        .unwrap_or_else(|failure| panic!("The page could not be routed: {failure}"));
    world.elsewhere = Some(ELSEWHERE.to_owned());
}

// Where the reader is sent back to is read from the answer to the post, rather than worked out
// again here, so that what is held to the rule is the route.
fn choice_value(offer: &str) -> &'static str {
    match offer {
        "Remind me next time" => "later",
        "Never show me this alert" => "never",
        _ => panic!("There is no choice called {offer}."),
    }
}

/// Where the answer to the post sent the reader, where it said.
struct SentTo(Option<String>);

#[when(expr = "a return to {string} is asked for with the choice {string}")]
async fn a_return_is_asked_for_with_the_choice(world: &mut WebWorld, asked: String, offer: String) {
    let value = choice_value(&offer);
    let response = client()
        .post(format!("{}/whats-new", world.base_url))
        .header("x-forwarded-host", "croquetscores.com")
        .form(&[("alert", "public"), ("choice", value), ("return", &asked)])
        .send()
        .await
        .unwrap_or_else(|failure| panic!("The choice was not answered: {failure}"));
    assert_eq!(response.status().as_u16(), 303);
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    // Read to the end, so the connection is left clean.
    let _ = response.bytes().await;
    world.keep(SentTo(location));
}

#[then(expr = "the reader is sent to {string}")]
async fn the_reader_is_sent_to(world: &mut WebWorld, path: String) {
    let sent = world.kept::<SentTo>().and_then(|SentTo(sent)| sent.clone());
    assert_eq!(sent, Some(path));
}

// Where it sits, by where it is drawn: the years the admin draws, the alert the server said, and
// the panel of what the page is for.
async fn box_of(world: &WebWorld, selector: &str) -> BoundingBox {
    let locator = world.page().locator(selector).first();
    locator
        .wait_for(None)
        .await
        .unwrap_or_else(|failure| panic!("{selector} was not drawn: {failure}"));
    locator
        .bounding_box()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be measured: {failure}"))
        .unwrap_or_else(|| panic!("{selector} has no box."))
}

#[then("the alert is beneath the years")]
async fn the_alert_is_beneath_the_years(world: &mut WebWorld) {
    let years = box_of(world, "nav.years").await;
    let found = box_of(world, ALERT).await;
    assert!(
        found.y >= years.y + years.height - 1.0,
        "The alert is at {} and the years end at {}.",
        found.y,
        years.y + years.height
    );
}

#[then("the alert is above the admin's content")]
async fn the_alert_is_above_the_admins_content(world: &mut WebWorld) {
    let found = box_of(world, ALERT).await;
    let content = box_of(world, "main .panel").await;
    assert!(
        found.y + found.height <= content.y + 1.0,
        "The alert ends at {} and the content begins at {}.",
        found.y + found.height,
        content.y
    );
}
