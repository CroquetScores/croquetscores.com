//! The data deletion policy, read as the site sends it, without a browser. The TypeScript steps
//! were `specs/web/public/data-deletion-policy/dataDeletionPolicy.steps.ts`.
use cucumber::{then, when};
use regex::Regex;

use crate::support::looking::{look, looked_at};
use crate::support::world::WebWorld;

#[when("the data deletion policy is opened")]
async fn the_data_deletion_policy_is_opened(world: &mut WebWorld) {
    look(world, "/data-deletion-policy").await;
}

#[then("the page is the data deletion policy")]
async fn the_page_is_the_data_deletion_policy(world: &mut WebWorld) {
    let page = looked_at(world);
    assert!(
        Regex::new(r#"<article class="help"[^>]* data-page="data-deletion-policy""#)
            .expect("the pattern")
            .is_match(page),
        "The page is not the data deletion policy: {page}"
    );
}

#[then(expr = "the policy links to {string}")]
async fn the_policy_links_to(world: &mut WebWorld, address: String) {
    assert!(
        looked_at(world).contains(&format!(r#"href="{address}""#)),
        "The policy does not link to {address}."
    );
}

#[then(expr = "the policy links to send email to {string}")]
async fn the_policy_links_to_send_email_to(world: &mut WebWorld, email_address: String) {
    assert!(
        looked_at(world).contains(&format!(
            r#"<a href="mailto:{email_address}">{email_address}</a>"#
        )),
        "The administrator is not linked."
    );
}
