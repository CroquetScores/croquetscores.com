//! The address a request is logged with (`address_to_log.feature`).

/// What in an address lets whoever holds it act as a reader: a signed link sent in an email,
/// and the state and code a reader brings back from Google. Nothing else the site answers is
/// asked for by these names.
const ACTING_AS_A_READER: [&str; 3] = ["link", "state", "code"];

/// What is written where a value was taken out. The log's own stream writes the same where it
/// takes a link out of a line (`server_log_stream.rs` in the infrastructure), which this crate
/// does not stand on yet, so the two are kept the same by hand.
const REMOVED: &str = "[removed]";

/// The value of the hexadecimal digit `digit`, or nothing where it is not one.
fn hexadecimal(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}

/// Whether `name`, as it was written in an address, is read as one that lets somebody act as a
/// reader. An escape is read as the character it spells, as the TypeScript site's parser reads
/// it, and the parser the Rust site is given is to be held to the same. A name with a percent
/// sign that is no escape is none of the three however it is then read, since the sign is in
/// none of them, and neither is the space a plus is read as, so a plus is left as it is.
fn lets_somebody_act_as_a_reader(name: &str) -> bool {
    let mut read = Vec::with_capacity(name.len());
    let mut bytes = name.bytes();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            read.push(byte);
            continue;
        }
        let escaped = (bytes.next().and_then(hexadecimal)).zip(bytes.next().and_then(hexadecimal));
        let Some((sixteens, ones)) = escaped else {
            return false;
        };
        read.push(sixteens * 16 + ones);
    }
    ACTING_AS_A_READER
        .iter()
        .any(|acting| acting.as_bytes() == read)
}

/// `url` with the value of every name that lets somebody act as a reader written as taken out,
/// whatever the path and however the name was spelt, and the rest of it as it was. Said as
/// taken out rather than left out, so that whoever reads the log knows there was one.
#[must_use]
pub fn address_to_log(url: &str) -> String {
    let Some((path, question)) = url.split_once('?') else {
        return url.to_owned();
    };
    let said: Vec<String> = question
        .split('&')
        .map(|pair| match pair.split_once('=') {
            Some((name, _)) if lets_somebody_act_as_a_reader(name) => format!("{name}={REMOVED}"),
            _ => pair.to_owned(),
        })
        .collect();
    format!("{path}?{}", said.join("&"))
}
