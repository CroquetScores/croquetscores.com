//! The steps of `signing_in_with_google.feature`: the sign in page's offer to sign in with Google.
//! How an offer is measured and pressed is shared with the register page's
//! (`support/google_offer.rs`); what is here is which offer is meant.
use cucumber::{given, then, when};
use playwright_rs::WaitUntil;

use crate::support::control::encoded;
use crate::support::google_offer::{
    line_is_beneath_the_offer, message_is_above_the_offer, offer_carries_googles_icon, offer_count,
    offer_is_a_button, offer_is_above_the_email_address_field,
    offer_is_as_wide_as_the_email_address_field, offer_is_beneath_the_title_bar,
    offer_is_in_the_dialog, offer_looks_like_a_button, press_the_offer,
};
use crate::support::world::WebWorld;

// Known by where it goes and which page it says sent the reader, whatever it carries after that
// about where they go back to.
const OFFER: &str = r#"a[href^="/auth/google?from=sign-in"]"#;

#[then("the page offers signing in with Google")]
async fn the_page_offers_signing_in_with_google(world: &mut WebWorld) {
    assert_eq!(offer_count(world, OFFER).await, 1);
}

#[then("the page does not offer signing in with Google")]
async fn the_page_does_not_offer_signing_in_with_google(world: &mut WebWorld) {
    // Any way to Google at all, so that an offer that lost its page would still be found.
    assert_eq!(offer_count(world, r#"a[href^="/auth/google"]"#).await, 0);
}

#[then("the offer to sign in with Google is a button")]
async fn the_offer_is_a_button(world: &mut WebWorld) {
    offer_is_a_button(world, OFFER).await;
}

#[then("the offer to sign in with Google looks like a button other than the submit button")]
async fn the_offer_looks_like_a_button(world: &mut WebWorld) {
    offer_looks_like_a_button(world, OFFER).await;
}

#[then("the offer to sign in with Google carries Google's icon")]
async fn the_offer_carries_googles_icon(world: &mut WebWorld) {
    offer_carries_googles_icon(world, OFFER).await;
}

#[then("the offer to sign in with Google is in the dialog")]
async fn the_offer_is_in_the_dialog(world: &mut WebWorld) {
    offer_is_in_the_dialog(world, OFFER).await;
}

#[then("the offer to sign in with Google is beneath the dialog's title bar")]
async fn the_offer_is_beneath_the_title_bar(world: &mut WebWorld) {
    offer_is_beneath_the_title_bar(world, OFFER).await;
}

#[then("the offer to sign in with Google is above the email address field")]
async fn the_offer_is_above_the_email_address_field(world: &mut WebWorld) {
    offer_is_above_the_email_address_field(world, OFFER).await;
}

#[then("the offer to sign in with Google is as wide as the email address field")]
async fn the_offer_is_as_wide_as_the_email_address_field(world: &mut WebWorld) {
    offer_is_as_wide_as_the_email_address_field(world, OFFER).await;
}

#[then(expr = "the message for {string} is above the offer to sign in with Google")]
async fn the_message_is_above_the_offer(world: &mut WebWorld, code: String) {
    message_is_above_the_offer(world, &code, OFFER).await;
}

#[then(expr = "the line saying {string} is beneath the offer to sign in with Google")]
async fn the_line_is_beneath_the_offer(world: &mut WebWorld, said: String) {
    line_is_beneath_the_offer(world, &said, OFFER).await;
}

#[when("the reader signs in with Google")]
async fn the_reader_signs_in_with_google(world: &mut WebWorld) {
    press_the_offer(world, OFFER).await;
}

#[given("the reader has signed in with Google")]
async fn the_reader_has_signed_in_with_google(world: &mut WebWorld) {
    press_the_offer(world, OFFER).await;
}

// Straight to the way to Google, as a link on another site would send the reader, so that nothing
// the sign in page does stands between what the link asks to go back to and the way to Google that
// is asked to take it.
#[when(
    expr = "the reader follows a link from elsewhere to sign in with Google, to go back to {string}"
)]
async fn the_reader_follows_a_link_from_elsewhere(world: &mut WebWorld, go_back: String) {
    let page = world.page();
    page.goto(
        &format!(
            "{}/auth/google?from=sign-in&return={}",
            world.base_url,
            encoded(&go_back)
        ),
        None,
    )
    .await
    .unwrap_or_else(|failure| panic!("The link could not be followed: {failure}"));
    // As when the offer is pressed: what the page landed on asks for itself renews the session
    // cookie, and must be done before the scenario goes on.
    page.wait_for_load_state(Some(WaitUntil::NetworkIdle))
        .await
        .unwrap_or_else(|failure| panic!("The page never fell quiet: {failure}"));
}
