//! What the fakes of the services outside the site have in common: reading what they were asked off
//! a connection, and writing an answer back. Each fake is a real server on a port of its
//! own rather than something put in the place of the client, so that what the site puts on the wire
//! is what the scenarios look at. Included by the steps of every feature with such a fake.
use std::collections::HashMap;

use serde_json::Value;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

/// What is sent back: an answer, or nothing, the connection dropped as a service that hangs up
/// drops it.
pub enum Answer {
    Said(String),
    #[allow(dead_code)]
    HangUp,
}

pub fn said(status: &str, headers: &str, body: &str) -> Answer {
    Answer::Said(format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    ))
}

pub fn said_json(status: &str, body: &Value) -> Answer {
    said(
        status,
        "Content-Type: application/json\r\n",
        &body.to_string(),
    )
}

/// What a form, or the part of an address after its question mark, says, each name with its value.
///
/// # Panics
///
/// Never in practice: an address with any text after its question mark parses, since what an
/// address cannot hold there is escaped rather than refused.
pub fn pairs_of(encoded: &str) -> HashMap<String, String> {
    reqwest::Url::parse(&format!("http://fake/?{encoded}"))
        .expect("a form")
        .query_pairs()
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect()
}

/// The method, the target and the body of what was asked, or nothing where the connection ended
/// before the whole of it arrived.
///
/// # Panics
///
/// Never in practice: where what was asked says it has a body so long that its length and the
/// headers' together are more than a `usize` holds, which no client of a fake sends.
pub async fn asked(stream: &mut TcpStream) -> Option<(String, String, String)> {
    let mut read = Vec::new();
    let mut buffer = [0_u8; 4096];
    let headers_end = loop {
        if let Some(end) = read.windows(4).position(|window| window == b"\r\n\r\n") {
            break end + 4;
        }
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return None,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    };
    let headers = String::from_utf8_lossy(&read[..headers_end]).into_owned();
    let length: usize = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0);
    while read.len() < headers_end + length {
        match stream.read(&mut buffer).await {
            Ok(0) | Err(_) => return None,
            Ok(count) => read.extend_from_slice(&buffer[..count]),
        }
    }
    let mut first = headers.split_whitespace();
    Some((
        first.next()?.to_owned(),
        first.next()?.to_owned(),
        String::from_utf8_lossy(&read[headers_end..headers_end + length]).into_owned(),
    ))
}
