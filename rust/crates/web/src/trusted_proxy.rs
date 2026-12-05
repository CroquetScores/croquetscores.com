//! Where the IP address a request came from is read from (`trusted_proxy.feature`), which the
//! site's limits count by: how often one address may ask for a way back in, and how often
//! signing in may fail from one.
//!
//! With nothing in front of the site, it is the address the connection came in on. Behind a load
//! balancer or a reverse proxy every connection comes in from the proxy, and the reader's own
//! address is in a header the proxy wrote, a header anything that can reach the site can write
//! for itself. So the site is told which proxies forward to it, and a forwarded address is
//! believed from those and from nowhere else.
//!
//! Told nothing, it believes nobody, which is the answer that is merely useless rather than
//! dangerous: a deployment that forgets the setting counts every reader as its proxy and holds
//! them all to one reader's share of the limits, which is noticed. The other way round, every
//! request could name an address nobody had asked from before, and there would be no limit at
//! all, which is noticed by nobody.
//!
//! What may be written in the setting, and what happens to one that is neither an address nor a
//! range, is the config loader's, and is all the feature holds here. Nothing here follows the
//! forwarded addresses back through the proxies believed: that is done by whatever serves the
//! site, which has not been chosen, and is held by the scenarios that ask the running site
//! (`specs/web/common/trusted-proxy`), as these two functions are.

use std::net::IpAddr;

/// The proxies whose word for where a request came from is followed back, or none where the
/// site was told of none.
///
/// None rather than an empty list, though the two trust the same nobody: it says no forwarded
/// address is to be read at all, where an empty list would have every request's address read
/// through the forwarding headers and believed from nobody.
#[must_use]
pub fn senders_believed(trusted: &[String]) -> Option<&[String]> {
    (!trusted.is_empty()).then_some(trusted)
}

/// The IP address a request is counted as coming from. Asked here rather than worked out
/// wherever a limit needs it, so that what it means, and what it is worth, which is whatever
/// the setting is right about, is written down once.
///
/// `followed_to` is where following the forwarded addresses back ended, which is the
/// connection's own address where nobody is believed. `chain` is there only where the site was
/// told to believe somebody: the connection's address first, then each forwarded one in turn,
/// as far back as trust went.
///
/// Not `followed_to` alone, which is the end of the same walk and is whatever the last hop
/// wrote, address or not. A misconfigured proxy writing a word into its header would have the
/// limits counting by that word: the same one on every request holds every reader to one
/// reader's share.
///
/// An IPv6 address that names the interface it is reached by, after a percent sign, is no
/// address here, where the TypeScript site takes one, as it is none to the config loader. So
/// counting stops at one, which is the way that is merely useless: the address before it is
/// counted, at worst the proxy's own.
#[must_use]
pub fn ip_address_of<'request>(
    followed_to: &'request str,
    chain: Option<&'request [String]>,
) -> &'request str {
    // As far back as the chain can be read. Anything that does not parse was never in a range
    // the site trusts, so the walk stopped there and it can only be the last of them; stopping
    // here too leaves the last address before it, which is at worst the connection's own.
    chain
        .into_iter()
        .flatten()
        .take_while(|ip_address| ip_address.parse::<IpAddr>().is_ok())
        .last()
        .map_or(followed_to, String::as_str)
}
