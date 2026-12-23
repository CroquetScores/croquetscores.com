//! The steps of `remembered_sorting.feature` that are its own: the way back to a list's usual
//! order, and what the cookie that remembers the sorting holds. The lists and their columns are
//! `support/on_pages/tournament_lists.rs`'s.
use cucumber::{given, then, when};
use playwright_rs::Locator;

use crate::support::on_pages::tournament_lists::list;
use crate::support::world::WebWorld;

// Where the way back is: beneath the table of the list it puts back.
fn way_back(world: &WebWorld, name: &str) -> Locator {
    list(world, name).locator("p.tournament-list-usual a")
}

/// `text` with its escapes read as JavaScript's `decodeURIComponent` reads them: a `+` stays a
/// `+`, and an escape that is not one is left as it is, where `decodeURIComponent` would throw,
/// since the cookie was written by the site and a cookie that could not be read names nobody.
/// The cookie that remembers the visited tournaments is read with it too.
pub fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escape = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(byte) = escape {
            out.push(byte);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[given(
    regex = r"^the way back to the usual order of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|found tournaments|found competitions) is pressed$"
)]
#[when(
    regex = r"^the way back to the usual order of the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|found tournaments|found competitions) is pressed$"
)]
async fn the_way_back_to_the_usual_order_is_pressed(world: &mut WebWorld, name: String) {
    way_back(world, &name)
        .click(None)
        .await
        .unwrap_or_else(|failure| panic!("The way back could not be pressed: {failure}"));
    world
        .page()
        .wait_for_load_state(None)
        .await
        .expect("the page loaded");
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|found tournaments|found competitions) offer the way back to their usual order$"
)]
async fn the_list_offers_the_way_back_to_its_usual_order(world: &mut WebWorld, name: String) {
    let count = way_back(world, &name).count().await.expect("the ways back");
    assert_eq!(count, 1);
}

#[then(
    regex = r"^the (recent results|upcoming tournaments|year's tournaments|sport's tournaments|found tournaments|found competitions) offer no way back to their usual order$"
)]
async fn the_list_offers_no_way_back_to_its_usual_order(world: &mut WebWorld, name: String) {
    let count = way_back(world, &name).count().await.expect("the ways back");
    assert_eq!(count, 0);
}

// The cookie is read from the browser, which is where the reader has it, rather than from what the
// server sent: it is what comes back that matters.
#[then(expr = "the cookie that remembers the sorting does not name {string}")]
async fn the_cookie_that_remembers_the_sorting_does_not_name(
    world: &mut WebWorld,
    address: String,
) {
    let cookies = world
        .context()
        .cookies(None)
        .await
        .expect("the browser's cookies");
    let sorting = cookies
        .iter()
        .find(|cookie| cookie.name == "sorting")
        .expect("No cookie remembers the sorting.");
    assert!(
        !decoded(&sorting.value).contains(&address),
        "The cookie names the reader."
    );
}
