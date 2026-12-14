//! The website a site is served as.
//!
//! Croquet Scores and Gateball Scores are built from the one code, and each is
//! served as more than one website: its own, where tournaments are really run, and
//! a try website, where a reader learns the system without anything they do
//! counting. The fifth is `localhost:3000`, where development serves.
//!
//! A website is known by its host, written as a browser's address bar writes it.
//! The five are written out rather than worked out from the host, so that `try.`
//! in front of a host nobody set up does not make a try website of it, and a
//! website is one of the five and nothing else, so there is no way to make a sixth.
//! What the old site reads from the host it reads here the same way, since the
//! website of an event is kept with it and read by the old site after a rollback.

use std::fmt;
use std::str::FromStr;

/// Which of the two sites built from this code a website serves. Not the site's
/// name, which is a word of the web layer's and not the domain's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Site {
    /// Croquet Scores.
    CroquetScores,
    /// Gateball Scores.
    GateballScores,
}

/// Why a host is not a website.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebsiteError {
    /// There is no host at all.
    Missing,
    /// There is a host, and no website has it.
    Unknown,
}

impl WebsiteError {
    /// The code of the rule broken, which is the old site's.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Missing => "Website.Missing",
            Self::Unknown => "Website.Unknown",
        }
    }
}

impl fmt::Display for WebsiteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for WebsiteError {}

/// A website the site is served as: one of five, known by its host, serving one
/// of the two sites, and a try website or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Website {
    /// `croquetscores.com`.
    CroquetScores,
    /// `try.croquetscores.com`.
    TryCroquetScores,
    /// `gateballscores.com`.
    GateballScores,
    /// `try.gateballscores.com`.
    TryGateballScores,
    /// `localhost:3000`, where the site is worked on rather than somewhere readers
    /// are sent, so it is Croquet Scores as readers have it and not a try website.
    /// It keeps and reads croquetscores.com's, because the data a developer
    /// restores is a copy of that site's.
    Development,
}

impl Website {
    /// Every website there is.
    pub const ALL: [Website; 5] = [
        Website::CroquetScores,
        Website::TryCroquetScores,
        Website::GateballScores,
        Website::TryGateballScores,
        Website::Development,
    ];

    /// How it is known: its host, as a browser's address bar writes it.
    #[must_use]
    pub fn host(self) -> &'static str {
        match self {
            Self::CroquetScores => "croquetscores.com",
            Self::TryCroquetScores => "try.croquetscores.com",
            Self::GateballScores => "gateballscores.com",
            Self::TryGateballScores => "try.gateballscores.com",
            Self::Development => "localhost:3000",
        }
    }

    /// The website a request addressed to `host` is for: the website with that
    /// host, or development where `host` is `localhost` or `127.0.0.1` or `[::1]`
    /// on any port.
    ///
    /// Development is reached on whatever port is free by the development server,
    /// the admin's Vite server and the browser scenarios, so it is known by its
    /// name and not by its port. Nothing else is taken for it.
    ///
    /// A host that is nothing once it is spelled, such as `.` or `:443`, is no host
    /// at all, and is `Missing` and not `Unknown`, as it is on the old site.
    ///
    /// # Errors
    ///
    /// `Website.Missing` where there is no host, and `Website.Unknown` where it is
    /// no website's and no local address.
    pub fn addressed_to(host: &str) -> Result<Self, WebsiteError> {
        // The dot that ends a fully qualified name names the same host.
        let lowered = Self::spelled(host);
        if lowered.is_empty() {
            return Err(WebsiteError::Missing);
        }
        let name = without_port(&lowered).map_or(lowered.as_str(), |(name, _)| name);
        if matches!(name, "localhost" | "127.0.0.1" | "[::1]") {
            return Ok(Self::Development);
        }
        Self::from_str(&lowered)
    }

    /// `host` as one spelling of it: lower case, without the dot that ends a fully
    /// qualified name and without the port a browser leaves off, so that every way
    /// of writing a host is the one way it is compared. It is how a request's host
    /// is spelled, and not how `from_str` reads one: see there.
    #[must_use]
    pub fn spelled(host: &str) -> String {
        let lowered = host.to_lowercase();
        let without_dot = match without_port(&lowered) {
            // A dot before the port, as in `example.com.:443`.
            Some((name, port)) if name.ends_with('.') => {
                format!("{}:{port}", &name[..name.len() - 1])
            }
            _ => lowered
                .strip_suffix('.')
                .map_or(lowered.clone(), str::to_owned),
        };
        without_dot
            .strip_suffix(":443")
            .map_or(without_dot.clone(), str::to_owned)
    }

    /// Where it answers, as a link to one of its pages begins: `https://` and its
    /// host, or `http://` for development, which is never served over TLS. Worked
    /// out here and never from a request, whose host is whatever its sender wrote:
    /// a link made from one could be pointed at anybody's site.
    #[must_use]
    pub fn address(self) -> String {
        let scheme = if self == Self::Development {
            "http"
        } else {
            "https"
        };
        format!("{scheme}://{}", self.host())
    }

    /// Which of the two sites it serves.
    #[must_use]
    pub fn site(self) -> Site {
        match self {
            Self::GateballScores | Self::TryGateballScores => Site::GateballScores,
            _ => Site::CroquetScores,
        }
    }

    /// The website whose tournaments, accounts and the rest it keeps and reads:
    /// itself, except for development, which keeps and reads croquetscores.com's.
    #[must_use]
    pub fn counts_as(self) -> Self {
        match self {
            Self::Development => Self::CroquetScores,
            other => other,
        }
    }

    /// Whether it is where a reader learns the system rather than uses it.
    #[must_use]
    pub fn is_try(self) -> bool {
        matches!(self, Self::TryCroquetScores | Self::TryGateballScores)
    }
}

impl FromStr for Website {
    type Err = WebsiteError;

    /// The website whose host is `host`, however it is capitalised.
    ///
    /// Lowered, because a browser takes a host the same way however it is
    /// capitalised. Not trimmed or reduced from an address: a host is set by
    /// whoever deploys the site, and one written any other way is a mistake to be
    /// told about rather than guessed at.
    ///
    /// It does not spell the host as a request's is spelled: `croquetscores.com:443`
    /// is no website's host, though a request addressed to it is for one
    /// (`addressed_to`), since a host that is set up is written as it is.
    ///
    /// # Errors
    ///
    /// `Website.Missing` where there is no host, and `Website.Unknown` where no
    /// website has it.
    fn from_str(host: &str) -> Result<Self, Self::Err> {
        let lowered = host.to_lowercase();
        if lowered.is_empty() {
            return Err(WebsiteError::Missing);
        }
        Self::ALL
            .into_iter()
            .find(|website| website.host() == lowered)
            .ok_or(WebsiteError::Unknown)
    }
}

// The host and the port of what ends in a colon and digits, and nothing before
// the last colon is asked about: `example.com:8080`, `[::1]:5173`. The digits are
// the ASCII ones only, as the old site's pattern takes them.
fn without_port(host: &str) -> Option<(&str, &str)> {
    let at = host.rfind(':')?;
    let port = &host[at + 1..];
    (!port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| (&host[..at], port))
}

impl fmt::Display for Website {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.host())
    }
}
