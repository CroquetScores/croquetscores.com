//! The steps of `canonical_link.feature`: the canonical links in the markup of the page last asked
//! for, read as the site sent it.
use std::sync::LazyLock;

use cucumber::then;
use regex::Regex;

use crate::support::on_pages::public_pages::page_asked;
use crate::support::world::WebWorld;

static CANONICAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<link rel="canonical" href="([^"]*)""#).expect("the pattern"));

fn canonical_links(world: &WebWorld) -> Vec<String> {
    CANONICAL
        .captures_iter(&page_asked(world).body)
        // As an address is written in markup: the ampersand of a query is not one.
        .map(|found| found[1].replace("&amp;", "&"))
        .collect()
}

#[then(expr = "its canonical link is {string}")]
async fn its_canonical_link_is(world: &mut WebWorld, address: String) {
    assert_eq!(canonical_links(world), [address]);
}

#[then("it has one canonical link")]
async fn it_has_one_canonical_link(world: &mut WebWorld) {
    let links = canonical_links(world);
    assert_eq!(links.len(), 1, "{links:?}");
}

#[then("it has no canonical link")]
async fn it_has_no_canonical_link(world: &mut WebWorld) {
    assert_eq!(canonical_links(world), Vec::<String>::new());
}
