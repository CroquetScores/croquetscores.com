//! The steps of `google.feature`: the register page's offer to register with Google, the round
//! trip to Google's stand-in and back, and what the site does with a way back it did not send the
//! reader along. How an offer is measured and pressed is shared with the sign in page's
//! (`support/google_offer.rs`); what is here is which offer is meant, and the way back.
use std::time::{SystemTime, UNIX_EPOCH};

use cucumber::{given, then, when};
use playwright_rs::FetchOptions;
use playwright_rs::protocol::{Cookie, Response};
use serde_json::{Value, json};
use url::Url;

use crate::support::control::{Method, call, encoded};
use crate::support::evaluate_with::evaluate_with;
use crate::support::google_offer::{
    CALLBACK, box_of, line_is_beneath_the_offer, line_saying, lines_saying,
    message_is_above_the_offer, offer_carries_googles_icon, offer_count, offer_is_a_button,
    offer_is_above_the_email_address_field, offer_is_as_wide_as_the_email_address_field,
    offer_is_beneath_the_title_bar, offer_is_in_the_dialog, offer_looks_like_a_button,
    press_the_offer, ways_back_followed,
};
use crate::support::google_stand_in::{
    GOOGLE_CREDENTIALS_FOR_SCENARIOS, Misbehaving, a_code_nobody_was_sent_for, misbehave,
};
use crate::support::site::{logged_since, mark_the_log, site_told};
use crate::support::time::passes;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

/// What the site keeps the way back for, as it says so itself (`src/web/auth/google.ts`).
const PENDING_SECONDS: i64 = 10 * 60;
/// The number the log writes information as.
const INFORMATION: i64 = 30;
/// The number the log writes a warning as.
const WARNING: i64 = 40;

const OFFER: &str = r#"a[href="/auth/google"]"#;

// Not the form's own box, which agrees to the terms for registering by email address; this one
// belongs to the offer (google.feature).
const BOX_BENEATH_THE_OFFER: &str =
    r#"section.dialog input[type="checkbox"][name="termsOfUseForGoogle"]"#;
const FORMS_BOX: &str = r#"section.dialog input[type="checkbox"][name="termsOfUse"]"#;

const DIALOG: &str = "section.dialog";

fn email_address_field() -> String {
    format!(r#"{DIALOG} label.field-box[for="field-emailAddress"]"#)
}

#[given("a site that has not been given Google's credentials")]
async fn a_site_that_has_not_been_given_googles_credentials(world: &mut WebWorld) {
    world.base_url = site_told(&[("GOOGLE_CLIENT_ID", ""), ("GOOGLE_CLIENT_SECRET", "")])
        .await
        .base_url;
}

#[then("the page offers registering with Google")]
async fn the_page_offers_registering_with_google(world: &mut WebWorld) {
    assert_eq!(offer_count(world, OFFER).await, 1);
}

#[then("the page does not offer registering with Google")]
async fn the_page_does_not_offer_registering_with_google(world: &mut WebWorld) {
    assert_eq!(offer_count(world, OFFER).await, 0);
}

#[then("the offer to register with Google is a button")]
async fn the_offer_is_a_button(world: &mut WebWorld) {
    offer_is_a_button(world, OFFER).await;
}

#[then("the offer to register with Google looks like a button other than the submit button")]
async fn the_offer_looks_like_a_button(world: &mut WebWorld) {
    offer_looks_like_a_button(world, OFFER).await;
}

#[then("the offer to register with Google carries Google's icon")]
async fn the_offer_carries_googles_icon(world: &mut WebWorld) {
    offer_carries_googles_icon(world, OFFER).await;
}

#[then("the offer to register with Google is in the dialog")]
async fn the_offer_is_in_the_dialog(world: &mut WebWorld) {
    offer_is_in_the_dialog(world, OFFER).await;
}

#[then("the offer to register with Google is beneath the dialog's title bar")]
async fn the_offer_is_beneath_the_title_bar(world: &mut WebWorld) {
    offer_is_beneath_the_title_bar(world, OFFER).await;
}

#[then("the offer to register with Google is above the email address field")]
async fn the_offer_is_above_the_email_address_field(world: &mut WebWorld) {
    offer_is_above_the_email_address_field(world, OFFER).await;
}

#[then("the offer to register with Google is as wide as the email address field")]
async fn the_offer_is_as_wide_as_the_email_address_field(world: &mut WebWorld) {
    offer_is_as_wide_as_the_email_address_field(world, OFFER).await;
}

#[then(expr = "the message for {string} is above the offer to register with Google")]
async fn the_message_is_above_the_offer(world: &mut WebWorld, code: String) {
    message_is_above_the_offer(world, &code, OFFER).await;
}

#[then(expr = "the line saying {string} is beneath the offer to register with Google")]
async fn the_line_is_beneath_the_offer(world: &mut WebWorld, said: String) {
    line_is_beneath_the_offer(world, &said, OFFER).await;
}

// Said of whichever offer the page makes, since what the line is measured against is the field
// and the dialog, and not the offer.

#[then(expr = "the line saying {string} is above the email address field")]
async fn the_line_is_above_the_email_address_field(world: &mut WebWorld, said: String) {
    let line = line_saying(world, &said).await;
    let field = box_of(world, &email_address_field()).await;
    assert!(
        line.y + line.height <= field.y + 0.5,
        "{said} does not end above the email address field."
    );
}

#[then(expr = "the line saying {string} is centred in the dialog")]
async fn the_line_is_centred_in_the_dialog(world: &mut WebWorld, said: String) {
    let line = line_saying(world, &said).await;
    let shape = box_of(world, DIALOG).await;
    let left = line.x - shape.x;
    let right = shape.x + shape.width - (line.x + line.width);
    assert!(
        (left - right).abs() <= 1.0,
        "{said} has {} pixels to its left and {} to its right.",
        left.round(),
        right.round()
    );
}

#[then(expr = "the dialog has no line saying {string}")]
async fn the_dialog_has_no_line_saying(world: &mut WebWorld, said: String) {
    let found = lines_saying(world, &said).await;
    assert!(
        found.is_empty(),
        "{} lines in the dialog say {said}.",
        found.len()
    );
}

// The scenario's own stand-in, which its application was pointed at when the scenario began.
#[given("Google will take a code more than once")]
async fn google_will_take_a_code_more_than_once(_world: &mut WebWorld) {
    misbehave(Misbehaving {
        takes_codes_again: Some(true),
        ..Misbehaving::default()
    });
}

/// Presses the offer as a reader who means to register presses it, having agreed to the terms of
/// use first (google.feature).
async fn register_with_google(world: &mut WebWorld) {
    world
        .page()
        .locator(BOX_BENEATH_THE_OFFER)
        .check(None)
        .await
        .unwrap_or_else(|failure| {
            panic!("The box beneath the offer could not be ticked: {failure}")
        });
    press_the_offer(world, OFFER).await;
}

#[when("the reader registers with Google")]
async fn the_reader_registers_with_google(world: &mut WebWorld) {
    register_with_google(world).await;
}

#[given("the reader has registered with Google")]
async fn the_reader_has_registered_with_google(world: &mut WebWorld) {
    register_with_google(world).await;
}

#[when(
    "the reader registers with Google having agreed to the terms of use only beneath the email address field"
)]
async fn the_reader_registers_having_ticked_only_the_forms_box(world: &mut WebWorld) {
    world
        .page()
        .locator(FORMS_BOX)
        .check(None)
        .await
        .unwrap_or_else(|failure| panic!("The form's box could not be ticked: {failure}"));
    press_the_offer(world, OFFER).await;
}

/// What the page has of the box beneath the offer: the words of its label, and whether it is
/// drawn beneath the offer. Where its label links to is read too, as the TypeScript harness reads
/// it, and asked about by a step of its own.
#[derive(serde::Deserialize)]
struct BoxFound {
    label: String,
    below: bool,
}

#[then(
    "the dialog asks the reader to agree to the terms of use beneath the offer to register with Google"
)]
async fn the_dialog_asks_to_agree_beneath_the_offer(world: &mut WebWorld) {
    let found: Option<BoxFound> = evaluate_with(
        world.page(),
        r#"({ boxBeneathTheOffer, offer }) => {
          const box = document.querySelector(boxBeneathTheOffer);
          const button = document.querySelector(offer);
          const label = box?.labels?.[0];
          if (!box || !button || !label) return null;
          return {
            label: label.textContent.trim(),
            href: label.querySelector("a")?.getAttribute("href") ?? null,
            below: box.getBoundingClientRect().top >= button.getBoundingClientRect().bottom - 0.5,
          };
        }"#,
        &json!({ "boxBeneathTheOffer": BOX_BENEATH_THE_OFFER, "offer": OFFER }),
    )
    .await;
    let found = found.expect("The offer has no box beneath it.");
    assert_eq!(found.label, words_for("termsOfUse.agree"));
    assert!(found.below, "The box is not beneath the offer.");
}

#[then(
    "the box beneath the offer to register with Google links to the terms of use for those who write"
)]
async fn the_box_links_to_the_terms_of_use(world: &mut WebWorld) {
    let href: Option<String> = evaluate_with(
        world.page(),
        r#"({ boxBeneathTheOffer }) =>
          document
            .querySelector(boxBeneathTheOffer)
            ?.labels?.[0]?.querySelector("a")
            ?.getAttribute("href") ?? null"#,
        &json!({ "boxBeneathTheOffer": BOX_BENEATH_THE_OFFER }),
    )
    .await;
    assert_eq!(href.as_deref(), Some("/admin/terms-of-use"));
}

#[then(
    expr = "the box beneath the offer to register with Google is above the line saying {string}"
)]
async fn the_box_is_above_the_line_saying(world: &mut WebWorld, said: String) {
    let line = line_saying(world, &said).await;
    let shape = box_of(world, BOX_BENEATH_THE_OFFER).await;
    assert!(
        shape.y + shape.height <= line.y + 0.5,
        "The box does not end above {said}."
    );
}

#[then("the dialog has one box agreeing to the terms of use")]
async fn the_dialog_has_one_box_agreeing_to_the_terms_of_use(world: &mut WebWorld) {
    assert_eq!(
        world
            .page()
            .locator(format!(r#"{DIALOG} input[type="checkbox"]"#))
            .count()
            .await
            .expect("the boxes counted"),
        1
    );
}

#[then(expr = "the box beneath the offer to register with Google says {string}")]
async fn the_box_says(world: &mut WebWorld, words: String) {
    let said: Option<String> = evaluate_with(
        world.page(),
        r#"({ boxBeneathTheOffer }) => {
          const box = document.querySelector(boxBeneathTheOffer);
          const id = box?.getAttribute("aria-describedby");
          const message = id ? document.getElementById(id) : null;
          return message ? message.textContent.trim() : null;
        }"#,
        &json!({ "boxBeneathTheOffer": BOX_BENEATH_THE_OFFER }),
    )
    .await;
    assert_eq!(said.as_deref(), Some(words.as_str()));
}

#[when("the reader registers with Google without agreeing to the terms of use")]
async fn the_reader_registers_without_agreeing(world: &mut WebWorld) {
    press_the_offer(world, OFFER).await;
}

#[when("the reader follows the same way back from Google again")]
async fn the_reader_follows_the_same_way_back_again(world: &mut WebWorld) {
    let followed = ways_back_followed(world)
        .pop()
        .expect("No way back from Google was followed.");
    world
        .page()
        .goto(&followed, None)
        .await
        .unwrap_or_else(|failure| panic!("The way back could not be followed: {failure}"));
}

/// What the reader last came back with, so that a scenario can say the log does not hold it, and
/// what the site answered.
struct CameBackWith {
    state: String,
    code: String,
    answer: Option<Response>,
}

/// Where the log stood when the reader came back, so that what is read of it is what came of
/// that.
struct CameBackAt(usize);

/// Comes back from Google with a code Google would take, for the reader the scenario has Google
/// say. The state is the one the site gave on the way to Google where it was sent there, and one
/// made up elsewhere where it was not.
async fn arrive_back(world: &mut WebWorld, state: &str) {
    let code = a_code_nobody_was_sent_for();
    world.keep(CameBackAt(mark_the_log()));
    let answer = world
        .page()
        .goto(
            &format!(
                "{}{CALLBACK}?code={}&state={}",
                world.base_url,
                encoded(&code),
                encoded(state)
            ),
            None,
        )
        .await
        .unwrap_or_else(|failure| panic!("The way back could not be followed: {failure}"));
    world.keep(CameBackWith {
        state: state.to_owned(),
        code,
        answer,
    });
}

// Sent back here by a browser this site never sent to Google: what a page elsewhere would send a
// reader's browser along.
#[when("the reader arrives back from Google without having been sent there")]
async fn the_reader_arrives_back_without_having_been_sent_there(world: &mut WebWorld) {
    arrive_back(world, "made-up-elsewhere").await;
}

#[when("the reader arrives back from Google with a cookie the site did not make")]
async fn the_reader_arrives_back_with_a_cookie_the_site_did_not_make(world: &mut WebWorld) {
    // Where the site's own is kept, and named as it names it, but not signed by it: what comes of
    // a cookie made by somebody else, or by the site before its secret changed.
    let address = Url::parse(&world.base_url).expect("the site's address");
    let cookie = Cookie::new("google-sign-in", "not-signed-by-the-site")
        .domain(address.host_str().expect("the site's host"))
        .path("/auth/google")
        .secure(true);
    world
        .context()
        .add_cookies(&[cookie])
        .await
        .unwrap_or_else(|failure| panic!("The cookie could not be given: {failure}"));
    arrive_back(world, "made-up-elsewhere").await;
}

#[when("the reader arrives back from Google")]
async fn the_reader_arrives_back_from_google(world: &mut WebWorld) {
    let state = state_given(world);
    arrive_back(world, &state).await;
}

#[when("the reader arrives back from Google carrying another state")]
async fn the_reader_arrives_back_carrying_another_state(world: &mut WebWorld) {
    arrive_back(world, "somebody-elses").await;
}

// Longer than the cookie is kept for, which the site judges by its own clock and not the
// browser's, so that a scenario need not wait for it.
#[given("the reader takes longer than the site allows")]
async fn the_reader_takes_longer_than_the_site_allows(_world: &mut WebWorld) {
    // A minute past what the site allows, whatever that is.
    passes((PENDING_SECONDS + 60) * 1000).await;
}

/// Where the site sent the reader to ask Google, kept to be read: the address it told Google to
/// send them back to is in it.
struct SentTo(Url);

// Followed no further than the site's own answer, because the address it names is not one the
// scenarios' browser can reach. Followed as the register page sends a reader along it once they
// have ticked the box agreeing to the terms of use, since one who has not is sent back rather
// than to Google. Asked through the browser's own context, so that the cookie for the way back is
// kept where the browser keeps its cookies, as the TypeScript harness's `page.request` keeps it.
async fn follow_the_way_to_google(world: &mut WebWorld) {
    let request = world
        .context()
        .request()
        .await
        .unwrap_or_else(|failure| panic!("The browser cannot make a request: {failure}"));
    let answer = request
        .get(
            &format!("{}/auth/google?termsOfUse=on", world.base_url),
            FetchOptions::builder()
                .headers(world.extra_headers.clone())
                .max_redirects(0)
                .build(),
        )
        .await
        .unwrap_or_else(|failure| panic!("The way to Google was not answered: {failure}"));
    let location = answer
        .headers()
        .get("location")
        .unwrap_or_else(|| panic!("The site answered {}.", answer.status()))
        .clone();
    world.keep(SentTo(Url::parse(&location).unwrap_or_else(|failure| {
        panic!("{location} is no address: {failure}")
    })));
}

#[when("the way to Google is followed")]
async fn the_way_to_google_is_followed(world: &mut WebWorld) {
    follow_the_way_to_google(world).await;
}

#[given("the site has sent the reader to Google")]
#[when("the site has sent the reader to Google")]
async fn the_site_has_sent_the_reader_to_google(world: &mut WebWorld) {
    follow_the_way_to_google(world).await;
}

/// The cookie for the way back, as the browser has it, or nothing.
async fn cookie_kept(world: &WebWorld) -> Option<Cookie> {
    world
        .context()
        .cookies(None)
        .await
        .unwrap_or_else(|failure| panic!("The browser's cookies could not be read: {failure}"))
        .into_iter()
        .find(|each| each.name == "google-sign-in")
}

/// How many seconds from now the browser keeps the cookie for.
async fn seconds_kept(world: &WebWorld) -> f64 {
    let cookie = cookie_kept(world)
        .await
        .expect("The browser has no cookie for the way back.");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970")
        .as_secs_f64();
    cookie.expires - now
}

#[then("the browser keeps the cookie for the way back for no longer than an hour")]
async fn the_browser_keeps_the_cookie_for_no_longer_than_an_hour(world: &mut WebWorld) {
    let kept = seconds_kept(world).await;
    assert!(
        kept <= 60.0 * 60.0,
        "The browser keeps it for {} seconds.",
        kept.round()
    );
}

#[then("the browser no longer has the cookie for the way back")]
async fn the_browser_no_longer_has_the_cookie(world: &mut WebWorld) {
    let kept = cookie_kept(world).await;
    assert!(
        kept.is_none(),
        "The browser still has the cookie for the way back: {kept:?}."
    );
}

// Read from the browser, whose clock is the real one, because it is the browser that lets the
// cookie go: moving the site's clock on, as a scenario of a reader taking too long does, leaves
// the cookie where it was.
#[then("the browser keeps the cookie for the way back for longer than the site allows")]
async fn the_browser_keeps_the_cookie_for_longer_than_the_site_allows(world: &mut WebWorld) {
    let kept = seconds_kept(world).await;
    #[expect(
        clippy::cast_precision_loss,
        reason = "ten minutes in seconds is far inside the whole numbers an f64 holds exactly"
    )]
    let allowed = PENDING_SECONDS as f64;
    assert!(
        kept > allowed,
        "The browser keeps it for {} seconds.",
        kept.round()
    );
}

/// The state the site gave to be brought back.
fn state_given(world: &WebWorld) -> String {
    world
        .kept::<SentTo>()
        .and_then(|SentTo(url)| {
            url.query_pairs()
                .find(|(name, _)| name == "state")
                .map(|(_, value)| value.into_owned())
        })
        .filter(|state| !state.is_empty())
        .expect("The reader was not sent to Google.")
}

#[then(expr = "Google is told to send the reader back to {string}")]
async fn google_is_told_to_send_the_reader_back_to(world: &mut WebWorld, address: String) {
    let SentTo(url) = world
        .kept::<SentTo>()
        .expect("The reader was not sent to Google.");
    let told = url
        .query_pairs()
        .find(|(name, _)| name == "redirect_uri")
        .map(|(_, value)| value.into_owned());
    assert_eq!(told.as_deref(), Some(address.as_str()));
}

// What the log says about a way back that was refused -------------------------------------------

/// Where the log stood when the reader came back, or its start where they did not.
fn came_back_at(world: &WebWorld) -> usize {
    world
        .kept::<CameBackAt>()
        .map_or(0, |CameBackAt(mark)| *mark)
}

/// The lines logged since the reader came back, each read as the JSON it was written as.
fn lines_logged(world: &WebWorld) -> Vec<Value> {
    logged_since(came_back_at(world))
        .iter()
        .map(|line| {
            serde_json::from_str(line)
                .unwrap_or_else(|failure| panic!("{line} is not a logged line: {failure}"))
        })
        .collect()
}

/// The lines that are a way back refused, as the site wrote them, at whatever level it wrote them.
fn refusals_logged(world: &WebWorld) -> Vec<Value> {
    lines_logged(world)
        .into_iter()
        .filter(|line| line["err"]["code"] == "Google.NotSentFromHere")
        .collect()
}

/// The one refusal a scenario expects, which a step about it reads.
fn the_refusal(world: &WebWorld) -> Value {
    let mut refusals = refusals_logged(world);
    assert_eq!(refusals.len(), 1, "{} refusals are logged.", refusals.len());
    refusals.remove(0)
}

#[then(expr = "the log says the way back was refused for {string}")]
async fn the_log_says_the_way_back_was_refused_for(world: &mut WebWorld, reason: String) {
    assert_eq!(
        the_refusal(world)["err"]["reason"].as_str(),
        Some(reason.as_str())
    );
}

#[then("the refusal is written in the log as information")]
async fn the_refusal_is_written_as_information(world: &mut WebWorld) {
    assert_eq!(the_refusal(world)["level"].as_i64(), Some(INFORMATION));
}

#[then("the refusal is written in the log as a warning")]
async fn the_refusal_is_written_as_a_warning(world: &mut WebWorld) {
    assert_eq!(the_refusal(world)["level"].as_i64(), Some(WARNING));
}

/// What the reader came back with.
///
/// # Panics
///
/// Where they did not come back.
fn came_back_with(world: &WebWorld) -> &CameBackWith {
    world
        .kept::<CameBackWith>()
        .expect("The reader did not come back.")
}

// Searched for in every line from information up, the line each request is logged with among
// them, which is where the address the reader came back to is written.
#[then("the log does not hold the state the reader came back with")]
async fn the_log_does_not_hold_the_state(world: &mut WebWorld) {
    let back = came_back_with(world);
    assert!(
        !logged_since(came_back_at(world))
            .join("")
            .contains(&back.state),
        "The log holds the state {}.",
        back.state
    );
}

#[then("the log does not hold the code Google gave")]
async fn the_log_does_not_hold_the_code(world: &mut WebWorld) {
    let back = came_back_with(world);
    assert!(
        !logged_since(came_back_at(world))
            .join("")
            .contains(&back.code),
        "The log holds the code {}.",
        back.code
    );
}

// So that taking the state and the code out is not done by taking out the whole address, which
// would pass the two steps above.
#[then("the log says the way back from Google was asked for")]
async fn the_log_says_the_way_back_was_asked_for(world: &mut WebWorld) {
    assert!(
        lines_logged(world).iter().any(|line| line["req"]["url"]
            .as_str()
            .is_some_and(|url| url.starts_with(CALLBACK))),
        "No request for the way back is logged."
    );
}

#[then("the way back is answered as a request that could not be dealt with")]
async fn the_way_back_is_answered_as_a_bad_request(world: &mut WebWorld) {
    assert_eq!(
        came_back_with(world).answer.as_ref().map(Response::status),
        Some(400)
    );
}

#[then(expr = "the answer to the way back does not name {string}")]
async fn the_answer_to_the_way_back_does_not_name(world: &mut WebWorld, code: String) {
    let answer = came_back_with(world)
        .answer
        .as_ref()
        .expect("The reader did not come back.");
    let body = answer
        .text()
        .await
        .unwrap_or_else(|failure| panic!("The answer could not be read: {failure}"));
    assert!(!body.contains(&code), "The answer names {code}.");
}

#[given("a site that has been given Google's credentials")]
async fn a_site_that_has_been_given_googles_credentials(world: &mut WebWorld) {
    world.base_url = site_told(&[
        (
            "GOOGLE_CLIENT_ID",
            GOOGLE_CREDENTIALS_FOR_SCENARIOS.client_id,
        ),
        (
            "GOOGLE_CLIENT_SECRET",
            GOOGLE_CREDENTIALS_FOR_SCENARIOS.client_secret,
        ),
    ])
    .await
    .base_url;
}

// An account that signing in with Google has linked, as it would have left it.
#[given(expr = "the account for {string} was linked to the Google account {string}")]
async fn the_account_was_linked_to_the_google_account(
    _world: &mut WebWorld,
    address: String,
    subject: String,
) {
    let answer = call(
        Method::Post,
        "/accounts/google",
        Some(json!({ "emailAddress": address, "subject": subject })),
    )
    .await;
    assert_eq!(answer.status, 200, "{}", answer.body);
}
