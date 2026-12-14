//! A link with what it carries changed and its signature left alone, which is what a link somebody
//! has tampered with looks like. The TypeScript harness's was `specs/web/support/links.ts`.
//!
//! Here because what a link is made of is the site's, and shared because two features want one:
//! confirming, and the page a link opens.
//!
//! What is changed is the moment it stops working, moved ten days back, and the rest is left
//! readable: the same purpose, the same account, a moment that is still a moment. That is the
//! point of it. Scrambling a character instead would leave something that decodes to nothing, and
//! the link would be refused for carrying nonsense whether or not its signature was ever looked at,
//! so the scenarios would pass against a check that had been taken out.
//!
//! Back rather than forward, so that the altered link is stale as well as altered: one that
//! claimed a later expiry would never be old, and a scenario about an altered link being refused
//! whatever its age would pass against a check that never looked at its age at all.
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

const TEN_DAYS: i64 = 10 * 86_400_000;

/// What a link is made of: what comes before what it carries, what it carries read as its
/// purpose, its account and the moment it stops working, and its signature.
struct Parts {
    before: String,
    carried: Vec<String>,
    signature: String,
}

fn parts_of(link: &str) -> Parts {
    let mut pieces = link.split("link=");
    let (Some(before), Some(carried)) = (pieces.next(), pieces.next()) else {
        panic!("That is no link.");
    };
    let mut pieces = carried.split('.');
    let (Some(body), Some(signature)) = (pieces.next(), pieces.next()) else {
        panic!("That link carries nothing.");
    };
    // Read as Node reads base64url, which does without the padding whether it is there or not.
    let read = URL_SAFE_NO_PAD
        .decode(body.trim_end_matches('='))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    Parts {
        before: before.to_owned(),
        carried: read.split('.').map(str::to_owned).collect(),
        signature: signature.to_owned(),
    }
}

fn made_again(parts: &Parts, carried: &[&str]) -> String {
    let changed = URL_SAFE_NO_PAD.encode(carried.join("."));
    format!("{}link={changed}.{}", parts.before, parts.signature)
}

/// `link` with the moment it stops working moved ten days back, and its signature left as it was.
///
/// # Panics
///
/// Where `link` is not a link this can read.
pub fn alter_link(link: &str) -> String {
    let parts = parts_of(link);
    let [purpose, account, until, ..] = parts.carried.as_slice() else {
        panic!("That link carries nothing this can read.");
    };
    let until: i64 = until
        .parse()
        .unwrap_or_else(|_| panic!("That link stops working at {until}, which is no moment."));
    let moved = (until - TEN_DAYS).to_string();
    made_again(
        &parts,
        &[purpose.as_str(), account.as_str(), moved.as_str()],
    )
}

/// `link` altered to name `account`, with its signature left as it was: what a reader who changed
/// the account in their own link would send. Everything else it carries is left readable, for the
/// reason above.
///
/// # Panics
///
/// Where `link` is not a link this can read.
pub fn alter_link_to_name(link: &str, account: &str) -> String {
    let parts = parts_of(link);
    let [purpose, _, until, ..] = parts.carried.as_slice() else {
        panic!("That link carries nothing this can read.");
    };
    made_again(&parts, &[purpose.as_str(), account, until.as_str()])
}
