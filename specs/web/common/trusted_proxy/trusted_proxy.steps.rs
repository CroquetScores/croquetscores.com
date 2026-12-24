//! The steps of `trusted_proxy.feature`: which proxies the site believes when they say whom a
//! request was forwarded for, found by what the site counts a request as coming from.
use std::net::{IpAddr, Ipv6Addr};

use cucumber::{given, then};

use crate::support::asking::headers::telling;
use crate::support::browsing::browser::with_scripting;
use crate::support::locales::languages::unmarked;
use crate::support::locales::words::words_for;
use crate::support::running::control::say_ways_back_were_asked;
use crate::support::running::site::site_told;
use crate::support::world::WebWorld;

/// The addresses a scenario says its request was forwarded through, the reader's first, as each
/// proxy in turn appends the address it was reached from.
#[derive(Default)]
struct Chain(Vec<String>);

#[given("the site is told nothing forwards requests to it")]
async fn the_site_is_told_nothing_forwards_requests_to_it(world: &mut WebWorld) {
    world.base_url = site_told(&[("TRUSTED_PROXY", "")]).await.base_url;
}

#[given(expr = "the site is told requests are forwarded by {string}")]
async fn the_site_is_told_requests_are_forwarded_by(world: &mut WebWorld, proxies: String) {
    world.base_url = site_told(&[("TRUSTED_PROXY", &proxies)]).await.base_url;
}

#[given(expr = "it says it was forwarded from {string}")]
async fn it_says_it_was_forwarded_from(world: &mut WebWorld, ip_address: String) {
    world.kept_mut::<Chain>().0.push(ip_address);
}

// Each hop after the reader's own address, in the order the proxies that wrote them come: the one
// nearest this site is written last.
#[given(expr = "it says that was forwarded on by {string}")]
async fn it_says_that_was_forwarded_on_by(world: &mut WebWorld, ip_address: String) {
    world.kept_mut::<Chain>().0.push(ip_address);
}

// The address is counted when the limit spent from it is the one the site holds the request to:
// ten askings for a way back in were made from that address and from none other, so the page says
// to try again later only if the request was counted as coming from it.
#[then(expr = "it is counted as coming from {string}")]
async fn it_is_counted_as_coming_from(world: &mut WebWorld, ip_address: String) {
    say_ways_back_were_asked(&kept_as(&ip_address), 10, 5).await;
    let chain = world.kept_mut::<Chain>().0.join(", ");
    if !chain.is_empty() {
        telling(world, "x-forwarded-for", &chain).await;
    }
    // The page sends a reader without scripting away before they can ask.
    with_scripting(world, None).await;
    let page = world.page();
    page.goto(&format!("{}/account/forgot-password", world.base_url), None)
        .await
        .expect("the page to ask for a way back in opened");
    page.locator(r#"section.dialog input[name="emailAddress"]"#)
        .fill("nobody@example.com", None)
        .await
        .expect("the email address filled in");
    page.locator(r#"section.dialog button[type="submit"]"#)
        .click(None)
        .await
        .expect("the button pressed");
    page.wait_for_load_state(None)
        .await
        .expect("the page loaded");
    let content = unmarked(
        &page
            .locator("main")
            .text_content()
            .await
            .expect("the page's content")
            .unwrap_or_default(),
    );
    assert!(
        content.contains(words_for("forgotPassword.tryAgainLater")),
        "The request was not counted as coming from {ip_address}."
    );
}

/// The address as the site keeps the askings made from it: an IPv6 address by the network it is
/// in, its first 64 bits, and anything else as it is written (`assets.feature`). The askings are
/// written straight into the site's store, so they have to be written as the site writes them for
/// the limit to find them.
fn kept_as(ip_address: &str) -> String {
    match ip_address.parse::<IpAddr>() {
        Ok(IpAddr::V6(address)) => {
            let network = Ipv6Addr::from(u128::from(address) & !(u128::MAX >> 64));
            format!("{network}/64")
        }
        _ => ip_address.to_owned(),
    }
}
