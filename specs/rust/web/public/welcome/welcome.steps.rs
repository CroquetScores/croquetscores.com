//! The welcome page, where registering ends, and the words every page that has just sent a link
//! says. The TypeScript steps are `specs/web/public/welcome/welcome.steps.ts`.
use cucumber::{then, when};
use url::Url;

use crate::support::languages::unmarked;
use crate::support::world::WebWorld;

const WELCOME: &str = "/account/welcome";

#[when("the welcome page is opened")]
async fn the_welcome_page_is_opened(world: &mut WebWorld) {
    world
        .page()
        .goto(&format!("{}{WELCOME}", world.base_url), None)
        .await
        .unwrap_or_else(|failure| panic!("{WELCOME} would not open: {failure}"));
}

async fn main_text(world: &WebWorld, selector: &str) -> String {
    world
        .page()
        .locator(selector)
        .text_content()
        .await
        .unwrap_or_else(|failure| panic!("{selector} could not be read: {failure}"))
        .unwrap_or_default()
}

// Shown to a reader with no scripting — the scenarios' browser has none — and nobody signed in,
// since nobody can be yet. Judged by what the page says and not by the status of a response this
// step did not ask for, since the reader may have arrived by registering rather than by opening
// it: a page that could not be found, or was refused, is at the same address with another heading.
#[then("the welcome page is shown")]
async fn the_welcome_page_is_shown(world: &mut WebWorld) {
    let title = "Check your email";
    let at = Url::parse(&world.page().url()).expect("the page's address");
    assert_eq!(at.path(), WELCOME);
    let heading = main_text(world, "main h1").await;
    assert_eq!(unmarked(&heading), title, "The welcome page was not shown.");
}

// Said by more than one page: where registering ends, and wherever a link has just been asked
// for. Each says it in its own words, and what the scenario is asking is that the reader was told
// to go and look.
const TOLD_TO_CHECK: [&str; 6] = [
    "An email is on its way to the address you gave. Follow the link in it to carry on.",
    "A new link is on its way. Follow it to confirm your email address. If nothing arrives in a few minutes, look in your junk or spam folder.",
    "If that address has an account, a link to set a new password is on its way. Follow it within the hour. If nothing arrives in a few minutes, look in your junk or spam folder.",
    "We have emailed a link to your account's address. It works for 15 minutes, and only while you are signed in to this account.",
    "We have emailed you a link to set a password. It works for an hour.",
    "A link to confirm the move has been sent to the new email address. Follow it, signed in, to move your account there.",
];

#[then("the reader is told to check their email")]
async fn the_reader_is_told_to_check_their_email(world: &mut WebWorld) {
    let content = unmarked(&main_text(world, "main").await);
    assert!(
        TOLD_TO_CHECK.iter().any(|each| content.contains(each)),
        "The page does not say to check email."
    );
}
