//! Keeping a database's address and password out of what a script says.

use percent_encoding::percent_decode_str;
use url::Url;

/// `text` with neither the database's address nor its password said in it, whatever the failure's
/// own words were: a connection that is refused names where it was trying to reach. Each part of
/// the address is hidden on its own as well as the whole, since a failure says the host without
/// the rest, and the longest first so that a part inside another does not leave the other broken
/// in two.
///
/// Where there is no address there is nothing to hide, and where what is given cannot be read as
/// an address it is hidden whole and not in parts.
#[must_use]
pub fn without_address(text: &str, address: Option<&str>) -> String {
    let Some(address) = address.filter(|address| !address.is_empty()) else {
        return text.to_owned();
    };
    let mut hidden = vec![address.to_owned()];
    if let Ok(url) = Url::parse(address) {
        let hostname = url.host_str().unwrap_or_default();
        let host = url
            .port()
            .map_or_else(|| hostname.to_owned(), |port| format!("{hostname}:{port}"));
        for part in [
            url.password().unwrap_or_default(),
            &host,
            hostname,
            url.username(),
        ] {
            // As it was written and as an address spells it, since a failure may say either.
            let decoded = percent_decode_str(part).decode_utf8_lossy().into_owned();
            for each in [decoded, part.to_owned()] {
                if !each.is_empty() && !hidden.contains(&each) {
                    hidden.push(each);
                }
            }
        }
    }
    hidden.sort_by_key(|part| std::cmp::Reverse(part.len()));
    hidden.iter().fold(text.to_owned(), |said, part| {
        said.replace(part, "(a database)")
    })
}
