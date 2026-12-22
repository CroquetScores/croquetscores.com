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
//! range, is the config loader's, and is all `trusted_proxy.feature` holds. Following the
//! forwarded addresses back through the proxies believed is done here: the first limit to count
//! by it is the one on the site's files, so it is held by `assets.feature`, and by the
//! scenarios that ask the running site (`specs/web/common/trusted_proxy`).

use std::net::{IpAddr, Ipv6Addr, SocketAddr};

use axum::extract::ConnectInfo;
use axum::http::HeaderMap;
use axum::http::request::Parts;
use croquetscores_application::mediator::failure::Failure;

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
/// address here, as it is none to the config loader. So counting stops at one, which is the
/// way that is merely useless: the address before it is counted, at worst the proxy's own.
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

/// The proxies a forwarded address is believed from, read from the setting once rather than for
/// each request.
#[derive(Debug)]
pub struct Believed {
    ranges: Vec<Range>,
}

/// An address and how many of its leading bits are fixed: all of them where the setting named an
/// address alone.
#[derive(Debug)]
struct Range {
    network: IpAddr,
    bits: u32,
}

impl Believed {
    /// The proxies `trusted` names, or none where it names none, as [`senders_believed`] says.
    ///
    /// # Panics
    ///
    /// Where one of `trusted` is neither an address nor a range. The loader of the site's
    /// settings refuses those before anything is built, so one here is a mistake in the code and
    /// not in a setting, and believing less than the site was told would hide it.
    #[must_use]
    pub fn of(trusted: &[String]) -> Option<Self> {
        let ranges = senders_believed(trusted)?
            .iter()
            .map(|named| {
                let (address, bits) = named
                    .split_once('/')
                    .map_or((named.as_str(), None), |(address, bits)| {
                        (address, Some(bits))
                    });
                let network: IpAddr = address
                    .parse()
                    .unwrap_or_else(|_| panic!("{named} is not an IP address or a range."));
                let most = if network.is_ipv4() { 32 } else { 128 };
                let bits = bits.map_or(most, |bits| {
                    bits.parse()
                        .ok()
                        .filter(|bits| *bits <= most)
                        .unwrap_or_else(|| panic!("{named} is not an IP address or a range."))
                });
                Range { network, bits }
            })
            .collect();
        Some(Self { ranges })
    }

    /// Whether `ip_address` is one of the proxies believed.
    #[must_use]
    pub fn believes(&self, ip_address: IpAddr) -> bool {
        self.ranges.iter().any(|range| range.holds(ip_address))
    }
}

impl Range {
    // An IPv4 address may arrive written as IPv6, as it does to a server listening for both, and
    // is the same address either way;, it is held to a range in whichever way the range is
    // written.
    fn holds(&self, ip_address: IpAddr) -> bool {
        let fixed = |network: u128, address: u128, width: u32| {
            // Shifting by the whole width is no shift at all to Rust, so a range that fixes no
            // bits, which the loader refuses, is said here to hold everything, as it would.
            let shift = width - self.bits;
            network.checked_shr(shift).unwrap_or(0) == address.checked_shr(shift).unwrap_or(0)
        };
        match (self.network, ip_address) {
            (IpAddr::V4(network), IpAddr::V4(address)) => {
                fixed(u32::from(network).into(), u32::from(address).into(), 32)
            }
            (IpAddr::V4(network), IpAddr::V6(address)) => {
                address.to_ipv4_mapped().is_some_and(|address| {
                    fixed(u32::from(network).into(), u32::from(address).into(), 32)
                })
            }
            (IpAddr::V6(network), IpAddr::V4(address)) => {
                fixed(network.into(), address.to_ipv6_mapped().into(), 128)
            }
            (IpAddr::V6(network), IpAddr::V6(address)) => {
                fixed(network.into(), address.into(), 128)
            }
        }
    }
}

/// What a limit a page keeps of its own counts the request `asked` by, as [`counted_by`] gives it:
/// from the connection's address, or, behind a proxy `believed`, the one it says it forwarded
/// for.
///
/// # Errors
///
/// Where the request carries no address of its connection. That is a server put together wrongly,
/// and is refused so that it is noticed: counted as though from one address, every reader would
/// share one reader's allowance.
pub fn address_of(asked: &Parts, believed: Option<&Believed>) -> Result<String, Failure> {
    let Some(ConnectInfo(connection)) = asked.extensions.get::<ConnectInfo<SocketAddr>>() else {
        return Err(Failure::from(
            "A limit was asked of over a connection with no address.",
        ));
    };
    Ok(counted_by(
        connection.ip(),
        &forwarded_for(&asked.headers),
        believed,
    ))
}

/// What a limit counts the request by, given the address its connection came in on and what it
/// says it was forwarded for: the address [`counted_from`] gives, where it is IPv4, and the
/// network it is in, its first 64 bits, where it is IPv6 (`assets.feature`).
///
/// A home or an office reached over IPv6 is given a network of addresses rather than one, and a
/// machine there may take a new one for each request, so counted whole, one reader would be as
/// many as it liked. What is not an address is counted as it is written, as [`counted_from`]
/// gives it.
#[must_use]
pub fn counted_by(
    connection: IpAddr,
    forwarded_for: &[&str],
    believed: Option<&Believed>,
) -> String {
    let address = counted_from(connection, forwarded_for, believed);
    // An IPv4 address written the IPv6 way is already written as IPv4 by `counted_from`, so only
    // an address that is IPv6 through and through is taken to its network.
    match address.parse::<IpAddr>() {
        Ok(IpAddr::V6(address)) => {
            let network = Ipv6Addr::from(u128::from(address) & !(u128::MAX >> 64));
            format!("{network}/64")
        }
        _ => address,
    }
}

/// What `headers` say a request was forwarded for, each header in the order it arrived, as
/// [`counted_from`] reads them. A header that is not text is no address, and is passed over.
#[must_use]
pub fn forwarded_for(headers: &HeaderMap) -> Vec<&str> {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|written| written.to_str().ok())
        .collect()
}

/// The IP address a request came from, given the address its connection came in on and what it
/// says it was forwarded for, each header in the order it arrived: the whole address, as the log
/// says it, and what [`counted_by`] takes the limits' count from.
///
/// Followed back from the connection, one forwarded address at a time, for as long as each is
/// one of the proxies believed: the last one written is where the nearest proxy says it was
/// sent from, and the one before it is what that sender says, which is believed only if the
/// sender is a proxy too. A forwarded address from anything that is not is never read.
#[must_use]
pub fn counted_from(
    connection: IpAddr,
    forwarded_for: &[&str],
    believed: Option<&Believed>,
) -> String {
    // An IPv4 reader reaching a server that listens for both is counted by the address it has,
    // and not by the IPv6 way of writing it.
    let connection = connection.to_canonical().to_string();
    let Some(believed) = believed else {
        return connection;
    };
    let mut forwarded = forwarded_for
        .iter()
        .flat_map(|written| written.split(','))
        .map(str::trim)
        .rev();
    let mut chain = vec![connection];
    while chain
        .last()
        .and_then(|sender| sender.parse::<IpAddr>().ok())
        .is_some_and(|sender| believed.believes(sender))
    {
        let Some(sent_for) = forwarded.next() else {
            break;
        };
        // Written the one way each address has, so that a reader is counted once however a
        // proxy writes them. What is not an address is kept as written, and ends the walk.
        chain.push(sent_for.parse::<IpAddr>().map_or_else(
            |_| sent_for.to_owned(),
            |address| address.to_canonical().to_string(),
        ));
    }
    let followed_to = chain.last().map_or("", String::as_str);
    ip_address_of(followed_to, Some(chain.as_slice())).to_owned()
}
