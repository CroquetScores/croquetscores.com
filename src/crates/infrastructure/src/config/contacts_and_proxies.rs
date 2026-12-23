//! What the site is configured with, in `config.rs`: the emergency contacts, the trusted proxies
//! and Google's credentials.

use crate::config::said;
use crate::outside::google_open_id_connect::GoogleCredentials;
use croquetscores_domain::accounts::value_objects::email_address::EmailAddress;
use croquetscores_domain::text::trim;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::net::IpAddr;

use super::{quoted, whole_number};

// The addresses in EMERGENCY_CONTACT_EMAIL_ADDRESSES, separated by commas. One that is not an
// address stops the site starting: a mistyped one would be an emergency asked of nobody, and nobody
// would know until it was needed.
pub(super) fn read_emergency_contacts<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Vec<String> {
    let key = "EMERGENCY_CONTACT_EMAIL_ADDRESSES";
    let mut contacts: Vec<EmailAddress> = Vec::new();
    for typed in settings.get(key).map_or("", String::as_str).split(',') {
        if trim(typed).is_empty() {
            continue;
        }
        let Ok(address) = EmailAddress::new(typed) else {
            problems.push(format!("{key} has something that is not an email address."));
            return Vec::new();
        };
        // Named twice is asked once: the same person would be emailed twice. Twice is as the
        // domain says two addresses are one, whatever their capitals and however their accents
        // were typed.
        if !contacts.contains(&address) {
            contacts.push(address);
        }
    }
    contacts
        .iter()
        .map(|address| address.as_str().to_owned())
        .collect()
}

// An address, or a range written as an address and how many of its leading bits are fixed:
// 10.0.0.0/8, 2001:db8::/32. The names some libraries take for well-known ranges, loopback and
// linklocal, are not accepted, because a deployment's proxy has an address and a name would only
// ever be a way of trusting more than was meant.
//
// A range has to fix at least one bit. /0 is every address there is, which is the answer this
// setting exists to make impossible: it would believe a forwarded address from whatever could
// reach the site, and so from everybody.
//
// An IPv6 address that names the interface it is reached by, after a percent sign, is no address
// here: a proxy is named by where it is, and the forwarded addresses it is looked for among
// never say an interface.
fn is_address_or_range(named: &str) -> bool {
    let mut parts = named.split('/');
    let (Some(address), bits, None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let Ok(address) = address.parse::<IpAddr>() else {
        return false;
    };
    let Some(bits) = bits else {
        return true;
    };
    let most = if address.is_ipv4() { 32 } else { 128 };
    // No more than three digits.
    bits.len() <= 3 && whole_number(bits).is_some_and(|bits| (1..=most).contains(&bits))
}

// Blank is a site with nothing in front of it, which believes nobody. Anything else has to name
// proxies: a misspelling left to mean nothing would leave a deployment counting every reader as
// its proxy, and the first anybody would know of it is readers told to try again later for
// something none of them had done.
pub(super) fn read_trusted_proxies<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Vec<String> {
    let key = "TRUSTED_PROXY";
    let Some(written) = said(settings, key) else {
        return Vec::new();
    };
    let named: Vec<&str> = written
        .split(',')
        .map(trim)
        .filter(|one| !one.is_empty())
        .collect();
    if named.is_empty() {
        problems.push(format!("{key} names no proxy."));
        return Vec::new();
    }
    let wrong: Vec<String> = named
        .iter()
        .filter(|one| !is_address_or_range(one))
        .map(|one| quoted(one))
        .collect();
    if !wrong.is_empty() {
        problems.push(format!(
            "{key} must be IP addresses or ranges such as \"10.0.0.0/8\", separated by commas, not {}.",
            wrong.join(", ")
        ));
    }
    named.into_iter().map(str::to_owned).collect()
}

// Both or neither: a site key with no secret cannot judge anybody, and a secret with no site
// key has nothing to judge. One without the other is read as neither rather than refused, as it
// is there. Both or neither, as reCAPTCHA's keys are: a name with no secret cannot exchange a
// code, and a secret with no name has nobody to be. A blank setting is what .env holds for a
// key nobody has filled in, so it means none.
pub(super) fn read_google_credentials<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
) -> Option<GoogleCredentials> {
    Some(GoogleCredentials {
        client_id: said(settings, "GOOGLE_CLIENT_ID")?.to_owned(),
        client_secret: said(settings, "GOOGLE_CLIENT_SECRET")?.to_owned(),
    })
}
