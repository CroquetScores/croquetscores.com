//! The application's breached password check: Have I Been Pwned's range search, which is what lets a
//! password be asked about without leaving the site. The password is hashed with SHA-1, the first
//! five characters of the hash are sent, and the service answers with the rest of every breached
//! hash that begins with them. The check finds its own among those, so the service learns only that
//! the password is one of several hundred, and never which.
//!
//! A password is hashed as its reader meant it rather than as their keyboard spelled it, put into
//! the one form (NFC) as the password hasher puts it, so that the same password is not found
//! breached one way and clean the other.

use std::time::Duration;

use async_trait::async_trait;
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::ports::accounts::breached_passwords::BreachedPasswords;
use croquetscores_domain::refused::Refused;
use sha1::{Digest, Sha1};
use unicode_normalization::UnicodeNormalization;

/// Where the service answers a range search, with the five characters after it.
pub const PWNED_PASSWORDS_RANGE: &str = "https://api.pwnedpasswords.com/range/";

/// How long to wait for it: long enough for the service on a slow day, and short enough that a
/// reader registering is not left waiting on it rather than told to try again.
pub const DEFAULT_WAIT: Duration = Duration::from_secs(3);

// The most of an answer that is read. A few hundred hashes are some tens of kilobytes, and padded
// answers a little more; an answer that runs on past this is not the list, and is not read to its
// end to find out.
const MOST_READ: usize = 256 * 1024;

// How much of the hash leaves the site. The rest is what the check finds among the service's
// answer.
const SENT: usize = 5;

/// The SHA-1 of `password` as its reader meant it, in capitals, as the service writes hashes.
#[must_use]
pub fn sha1_of(password: &str) -> String {
    let as_meant: String = password.nfc().collect();
    hex::encode_upper(Sha1::digest(as_meant.as_bytes()))
}

// One line of the service's answer: the rest of a breached hash, a colon, and how many times it
// was seen. An answer with any other kind of line in it is not the list, a page from a proxy say,
// and is not read as one.
fn is_a_line_of_the_list(line: &str) -> bool {
    line.split_once(':').is_some_and(|(rest, seen)| {
        rest.len() == 35
            && rest
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'A'..=b'F'))
            && !seen.is_empty()
            && seen.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn unreachable(what: &str) -> Refused {
    Refused::new(
        "BreachedPasswords.Unreachable",
        format!("Have I Been Pwned {what}, so the password could not be checked."),
    )
}

/// The check, asking the service at `range` and waiting for it as long as it is told to.
#[derive(Debug)]
pub struct HaveIBeenPwnedPasswords {
    range: String,
    client: reqwest::Client,
}

impl HaveIBeenPwnedPasswords {
    /// A check asking the range search at `range`, waiting `wait` for an answer.
    ///
    /// # Errors
    ///
    /// The HTTP client's failure to be made.
    pub fn new(range: &str, wait: Duration) -> Result<Self, Failure> {
        Ok(Self {
            range: range.to_owned(),
            // The service asks every client to say what it is. Said generically: what asks has no
            // business telling an outside service whose site it is.
            // Redirects are not followed: an answer that sends the check somewhere else is not the
            // list, and following it would send the five characters wherever it pointed.
            client: reqwest::Client::builder()
                .timeout(wait)
                .redirect(reqwest::redirect::Policy::none())
                .user_agent("breached-password-check")
                .build()?,
        })
    }

    // The rest of every breached hash beginning with `prefix`.
    async fn rests_beginning(&self, prefix: &str) -> Result<Vec<String>, Refused> {
        let asked = || unreachable("could not be reached, or did not answer in time");
        let mut response = self
            .client
            .get(format!("{}{prefix}", self.range))
            .send()
            .await
            .map_err(|_| asked())?;
        if !response.status().is_success() {
            return Err(unreachable(&format!("answered {}", response.status())));
        }
        let too_much = || unreachable("answered with far more than any list holds");
        // Read a piece at a time and stopped at the most, rather than trusting what the answer says
        // of its own length, which it need not say at all.
        let mut read = Vec::new();
        while let Some(piece) = response.chunk().await.map_err(|_| asked())? {
            read.extend_from_slice(&piece);
            if read.len() > MOST_READ {
                return Err(too_much());
            }
        }
        let body = String::from_utf8(read)
            .map_err(|_| unreachable("answered with something other than a list of hashes"))?;
        let lines: Vec<&str> = body.lines().filter(|line| !line.is_empty()).collect();
        // Every five characters begin several hundred breached hashes, so an answer with nothing
        // in it is not the list either: a captive portal or a proxy answering for the service, and
        // not a password nobody has used.
        if lines.is_empty() || !lines.iter().all(|line| is_a_line_of_the_list(line)) {
            return Err(unreachable(
                "answered with something other than a list of hashes",
            ));
        }
        Ok(lines
            .iter()
            .filter_map(|line| line.split_once(':'))
            .map(|(rest, _)| rest.to_owned())
            .collect())
    }
}

#[async_trait]
impl BreachedPasswords for HaveIBeenPwnedPasswords {
    async fn is_breached(&self, password: &str) -> Result<bool, Failure> {
        let hash = sha1_of(password);
        let (sent, rest) = hash.split_at(SENT);
        let rests = self.rests_beginning(sent).await?;
        Ok(rests.iter().any(|breached| breached == rest))
    }
}
