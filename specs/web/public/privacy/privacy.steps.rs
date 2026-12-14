//! The privacy statement, read as a page without a browser. The TypeScript was
//! `specs/web/public/privacy/privacy.steps.ts`.
use cucumber::{then, when};

use crate::support::looking::{look, looked_at};
use crate::support::world::WebWorld;

fn matches(pattern: &str, text: &str) -> bool {
    regex::Regex::new(pattern)
        .expect("the pattern")
        .is_match(text)
}

#[when("the privacy statement is opened")]
async fn the_privacy_statement_is_opened(world: &mut WebWorld) {
    look(world, "/privacy").await;
}

#[then("the page is the privacy statement")]
async fn the_page_is_the_privacy_statement(world: &mut WebWorld) {
    assert!(
        matches(
            r#"<article class="help"[^>]* data-page="privacy""#,
            looked_at(world)
        ),
        "The page is not the privacy statement."
    );
}

#[then("the statement is in Welsh")]
async fn the_statement_is_in_welsh(world: &mut WebWorld) {
    assert!(
        matches(r#"<article class="help" lang="cy""#, looked_at(world)),
        "The statement is not in Welsh."
    );
}

#[then("the footer links to the privacy statement")]
async fn the_footer_links_to_the_privacy_statement(world: &mut WebWorld) {
    assert!(
        matches(
            r#"(?s)<footer.*<a href="/privacy">.*</footer>"#,
            looked_at(world)
        ),
        "The footer does not link to the privacy statement."
    );
}

// As the page writes it, which is escaped: the address is text in a page and a value in an
// attribute, and what is asked is that neither is broken by what is in it.
#[then(expr = "the statement links to send email to {string}")]
async fn the_statement_links_to_send_email_to(world: &mut WebWorld, email_address: String) {
    let written = email_address.replace('&', "&amp;");
    assert!(
        looked_at(world).contains(&format!(r#"<a href="mailto:{written}">{written}</a>"#)),
        "The address is not linked as written."
    );
}
