//! A reader whose link has expired, asking for another, in a real browser. The TypeScript is
//! `specs/web/public/new-confirmation-link/newConfirmationLink.steps.ts`.
use std::collections::HashMap;

use cucumber::{given, then, when};
use playwright_rs::protocol::FetchOptions;
use url::Url;

use crate::support::control::{
    QueuedEmail, details_of_account, emails_for, latest_link_to, say_emails_were_written,
};
use crate::support::languages::unmarked;
use crate::support::links::alter_link_to_name;
use crate::support::words::words_for;
use crate::support::world::WebWorld;

const NEW_CONFIRMATION_LINK: &str = "/account/new-confirmation-link";

/// Where the scenario's button sent the form.
struct DrawnWith(String);

fn link_in_hand(world: &WebWorld) -> String {
    world
        .link_in_hand
        .clone()
        .expect("The scenario has no link.")
}

async fn loaded(world: &WebWorld) {
    world
        .page()
        .wait_for_load_state(None)
        .await
        .unwrap_or_else(|failure| panic!("The page did not load: {failure}"));
}

async fn opened(world: &WebWorld, path: &str) {
    world
        .page()
        .goto(&format!("{}{path}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{path} would not open: {failure}"));
}

// The page as the reader reaches it: the link they hold, on this scenario's application rather
// than on the address the emails are written with.
async fn open_for(world: &WebWorld, link: &str) {
    let followed = Url::parse(link).unwrap_or_else(|failure| panic!("{link}: {failure}"));
    let search = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    opened(world, &format!("{NEW_CONFIRMATION_LINK}{search}")).await;
}

// Opening it ---------------------------------------------------------------------------------

#[given("the new confirmation link page is opened for the link")]
#[when("the new confirmation link page is opened for the link")]
async fn the_new_confirmation_link_page_is_opened_for_the_link(world: &mut WebWorld) {
    open_for(world, &link_in_hand(world)).await;
}

// The scenarios' browser has scripting switched off unless a step asks for it back; the scenario
// says so because what it is about is that the page works without it.
#[when("the new confirmation link page is opened for the link with scripting off")]
async fn the_new_confirmation_link_page_is_opened_for_the_link_with_scripting_off(
    world: &mut WebWorld,
) {
    open_for(world, &link_in_hand(world)).await;
}

#[when("the new confirmation link page is opened")]
async fn the_new_confirmation_link_page_is_opened(world: &mut WebWorld) {
    opened(world, NEW_CONFIRMATION_LINK).await;
}

// From the page the expired link opened, as a reader gets here.
#[when("the link to the new confirmation link page is followed")]
async fn the_link_to_the_new_confirmation_link_page_is_followed(world: &mut WebWorld) {
    world
        .page()
        .locator(format!(r#"main a[href^="{NEW_CONFIRMATION_LINK}"]"#))
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The link could not be followed: {failure}"));
    loaded(world).await;
}

#[then("the new confirmation link page is shown")]
async fn the_new_confirmation_link_page_is_shown(world: &mut WebWorld) {
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), NEW_CONFIRMATION_LINK);
    let heading = world
        .page()
        .locator("main h1")
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("The heading could not be read: {failure}"))
        .unwrap_or_default();
    assert_eq!(unmarked(&heading), words_for("newConfirmationLink.title"));
}

// Asking -------------------------------------------------------------------------------------

/// Posts to `url` with the browser's own request context, which sends what the browser would,
/// its cookies among them, and does not draw what it is answered.
async fn posted(world: &WebWorld, url: &str, headers: &[(&str, &str)], follow: bool) -> u16 {
    let headers: HashMap<String, String> = headers
        .iter()
        .map(|&(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let mut options = FetchOptions::builder().headers(headers).build();
    if !follow {
        options.max_redirects = Some(0);
    }
    world
        .context()
        .request()
        .await
        .expect("the browser's request context")
        .post(url, options)
        .await
        .unwrap_or_else(|failure| panic!("{url} was not answered: {failure}"))
        .status()
}

#[given("a new link is asked for")]
#[when("a new link is asked for")]
async fn a_new_link_is_asked_for(world: &mut WebWorld) {
    let button = world.page().locator(r#"form.asking button[type="submit"]"#);
    let buttons = button
        .count()
        .await
        .unwrap_or_else(|failure| panic!("The page could not be read: {failure}"));
    if buttons > 0 {
        // What the button was drawn with, which a second press sends again.
        let action = world
            .page()
            .locator("form.asking")
            .get_attribute("action")
            .await
            .unwrap_or_else(|failure| panic!("The form could not be read: {failure}"))
            .unwrap_or_default();
        world.keep(DrawnWith(action));
        button
            .click(None)
            .await
            .unwrap_or_else(|failure| panic!("The button could not be pressed: {failure}"));
        loaded(world).await;
        return;
    }

    // No button on the page, because the link is worth nothing. Asked anyway, the way somebody
    // who wrote the request themselves would: what the scenario is about is that nothing is sent
    // for it.
    let url = world.page().url();
    let origin = Url::parse(&url)
        .expect("the page's address")
        .origin()
        .ascii_serialization();
    posted(world, &url, &[("origin", &origin)], true).await;
}

// The one that has just been sent, which is the newest queued for the address.
#[given("the new link is followed")]
#[when("the new link is followed")]
async fn the_new_link_is_followed(world: &mut WebWorld) {
    let address = world.address_in_hand.clone().unwrap_or_default();
    let link = latest_link_to(&address, None).await;
    let followed = Url::parse(&link).unwrap_or_else(|failure| panic!("{link}: {failure}"));
    let search = followed
        .query()
        .map_or_else(String::new, |query| format!("?{query}"));
    world.link_in_hand = Some(link.clone());
    opened(world, &format!("{}{search}", followed.path())).await;
}

// A link somebody has changed to name another account, its signature left alone: what the page
// must not act on.
#[given(expr = "the link has been altered to name the account for {string}")]
async fn the_link_has_been_altered_to_name_the_account_for(world: &mut WebWorld, address: String) {
    let account = details_of_account(&address).await.id;
    world.link_in_hand = Some(alter_link_to_name(&link_in_hand(world), &account));
}

// What has been sent -------------------------------------------------------------------------

async fn sent_to(address: &str) -> Vec<QueuedEmail> {
    emails_for(address)
        .await
        .into_iter()
        .filter(|email| !email.given_up)
        .collect()
}

// The same form posted again, to the same address it was drawn with, which is what a second press
// of the button does. Sent from the scenario and not pressed, because a browser sent back to the
// page draws it again with an id of its own, and what is asked is what the site does with the one
// it was first given.
#[when("the button is pressed again")]
async fn the_button_is_pressed_again(world: &mut WebWorld) {
    let DrawnWith(action) = world
        .kept::<DrawnWith>()
        .expect("The button was never pressed.");
    let status = posted(
        world,
        &format!("{}{action}", world.base_url),
        &[("sec-fetch-site", "same-origin")],
        false,
    )
    .await;
    assert!(status < 500, "It was answered {status}.");
}

#[then(expr = "one new link has been emailed to {string}")]
async fn one_new_link_has_been_emailed_to(_world: &mut WebWorld, address: String) {
    let sent = sent_to(&address)
        .await
        .into_iter()
        .filter(|email| email.kind == "Email.ConfirmAddressAgain")
        .count();
    assert_eq!(sent, 1, "{sent} new links were sent.");
}

#[then(expr = "a new link is emailed to {string}")]
async fn a_new_link_is_emailed_to(_world: &mut WebWorld, address: String) {
    let emails = sent_to(&address).await;
    let last = emails
        .last()
        .unwrap_or_else(|| panic!("Nothing is queued for {address}."));
    assert_eq!(last.kind, "Email.ConfirmAddressAgain");
}

// Nothing a page could have sent: the link registering emailed is still queued, and is not what
// any of these scenarios is asking about.
#[then(expr = "nothing more is sent to {string}")]
async fn nothing_more_is_sent_to(_world: &mut WebWorld, address: String) {
    let sent: Vec<QueuedEmail> = sent_to(&address)
        .await
        .into_iter()
        .filter(|email| email.kind != "Email.ConfirmAddress")
        .collect();
    assert!(sent.is_empty(), "More was sent to {address}: {sent:?}");
}

// What the site has written to an account already, which the limit counts with whatever is asked
// for now.
#[given(expr = "{string} has been emailed {int} times in the last hour")]
async fn has_been_emailed_times_in_the_last_hour(
    _world: &mut WebWorld,
    address: String,
    times: u32,
) {
    // A few minutes ago, so that they are inside the hour whatever moment the scenario is at.
    say_emails_were_written(&address, "Email.ConfirmAddressAgain", times, 5).await;
}

// What the page shows ------------------------------------------------------------------------

#[given("the email address is confirmed")]
#[when("the email address is confirmed")]
async fn the_email_address_is_confirmed(world: &mut WebWorld) {
    let page = world.page();
    for (field, value) in [
        ("name", "Sam Someone"),
        ("password", "correct horse battery staple"),
        ("passwordConfirmation", "correct horse battery staple"),
    ] {
        page.locator(format!(r#"section.dialog input[name="{field}"]"#))
            .fill(value, None)
            .await
            .unwrap_or_else(|failure| panic!("The {field} could not be typed: {failure}"));
    }
    page.locator(r#"section.dialog button[type="submit"]"#)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The dialog's button could not be pressed: {failure}"));
    loaded(world).await;
}
