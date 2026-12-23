//! What the site is configured with, in `config.rs`: the log, and what is read only for the specs.

use crate::config::said;
use crate::outside::google_open_id_connect::GoogleEndpoints;
use croquetscores_application::ports::logs::server_log::Severity;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};

use super::{quoted, whole_number};

// Warnings and what is worse unless told, since the log is read for what went wrong and a line for
// every request buried it. Capitals are let through, since a level is written either way, and
// anything that is not one is refused and not read as the nearest, because a site left logging
// nothing for a misspelling would be silent about what went wrong.
pub(super) fn read_log_level<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Severity {
    const LEVELS: [Severity; 6] = [
        Severity::Trace,
        Severity::Debug,
        Severity::Info,
        Severity::Warn,
        Severity::Error,
        Severity::Fatal,
    ];
    let key = "LOG_LEVEL";
    let Some(written) = said(settings, key) else {
        return Severity::Warn;
    };
    let lowered = written.to_lowercase();
    LEVELS
        .into_iter()
        .find(|level| level.name().to_lowercase() == lowered)
        .unwrap_or_else(|| {
            let levels: Vec<String> = LEVELS
                .iter()
                .map(|level| level.name().to_lowercase())
                .collect();
            problems.push(format!(
                "{key} must be one of {}, not {}.",
                levels.join(", "),
                quoted(written)
            ));
            Severity::Warn
        })
}

// What the specs say the version is: a whole number, "none", or nothing said. Anything else stops
// the site starting, as every other setting not understood does, since a number that is not one
// would be passed on as the version.
#[expect(
    clippy::option_option,
    reason = "nothing said and \"none\" said are told apart, and the site reads the version \
              as one that may be none, put in place of the built one"
)]
fn read_test_site_version<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<Option<u64>> {
    let key = "TEST_SITE_VERSION";
    let written = said(settings, key)?;
    if written == "none" {
        return Some(None);
    }
    let version = whole_number(written);
    if version.is_none() {
        problems.push(format!(
            "{key} must be a whole number or \"none\", not {}.",
            quoted(written)
        ));
    }
    version.map(Some)
}

// A whole number of requests above none, or nothing said.
fn read_test_requests_a_day<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Option<u64> {
    let key = "TEST_API_REQUESTS_A_DAY_WITH_NO_KEY";
    let written = said(settings, key)?;
    let allowance = whole_number(written).filter(|allowance| *allowance >= 1);
    if allowance.is_none() {
        problems.push(format!(
            "{key} must be a whole number above none, not {}.",
            quoted(written)
        ));
    }
    allowance
}

// Whether a folder the specs name may be missing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Missing {
    Refused,
    // The folder emails are written in, which is made when the first is sent.
    Allowed,
}

// A folder the specs say, which has to be one, so that a name mistyped stops the site starting and
// says which setting it was, rather than a site with an empty help or its emails written somewhere
// nobody looks.
fn read_test_folder<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    key: &str,
    missing: Missing,
    problems: &mut Vec<String>,
) -> Option<PathBuf> {
    let written = said(settings, key)?;
    // What cannot be looked at is taken as not there.
    let found = Path::new(written).metadata().ok();
    let usable = found
        .as_ref()
        .map_or(missing == Missing::Allowed, std::fs::Metadata::is_dir);
    if !usable {
        problems.push(format!(
            "{key} must be a folder{}, not {}.",
            if found.is_some() {
                ""
            } else {
                " that is there"
            },
            quoted(written)
        ));
        return None;
    }
    Some(PathBuf::from(written))
}

// Where Google answers when the specs stand another in its place: one address, at which the
// stand-in answers everywhere Google does.
fn read_test_google_endpoints<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> GoogleEndpoints {
    let key = "TEST_GOOGLE_ADDRESS";
    let Some(written) = said(settings, key) else {
        return GoogleEndpoints::googles_own();
    };
    // Without a slash at the end, which the paths added below would double.
    let at = written.trim_end_matches('/');
    if at.is_empty() {
        // Nothing said is Google's own, but slashes alone are something said that names nowhere:
        // taken for nothing they would send the specs to the real Google when they meant the
        // stand-in.
        problems.push(format!(
            "{key} must be an address, not {}.",
            quoted(written)
        ));
        return GoogleEndpoints::googles_own();
    }
    GoogleEndpoints {
        issuers: vec![at.to_owned()],
        authorization: format!("{at}/authorize"),
        token: format!("{at}/token"),
        keys: format!("{at}/keys"),
    }
}

// The settings no site starts without. Read as they were written, but for the administrator's
// two, which are trimmed: a key or a password may end in a space.
pub(super) const REQUIRED: [&str; 7] = [
    "ADMINISTRATOR_EMAIL_ADDRESS",
    "DATABASE_URL",
    "SESSION_COOKIE_SECRET",
    "TOKEN_SIGNING_KEY",
    "ACCOUNT_ENCRYPTION_KEY",
    "ACCOUNT_EMAIL_ADDRESS_HASH_KEY",
    "ADMINISTRATOR_EMAIL_FROM_NAME",
];

// What only a site with the test control is told, which is not read at all for one without it, so
// that nothing written there changes such a site, or stops it starting.
pub(super) struct ForTests {
    #[expect(clippy::option_option, reason = "as `read_test_site_version` gives it")]
    pub(super) site_version: Option<Option<u64>>,
    pub(super) requests_a_day_with_no_key: Option<u64>,
    pub(super) help_search_directory: Option<PathBuf>,
    pub(super) help_directory: Option<PathBuf>,
    pub(super) email_folder: Option<PathBuf>,
    pub(super) google_endpoints: GoogleEndpoints,
}

// What a site is told for the specs, where it is `tested`, and the Google it would sign in with
// otherwise.
pub(super) fn read_for_tests<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    tested: bool,
    problems: &mut Vec<String>,
) -> ForTests {
    let test_site_version = tested
        .then(|| read_test_site_version(settings, problems))
        .flatten();
    let test_requests_a_day_with_no_key = tested
        .then(|| read_test_requests_a_day(settings, problems))
        .flatten();
    let test_help_search_directory = tested
        .then(|| {
            read_test_folder(
                settings,
                "TEST_HELP_SEARCH_DIRECTORY",
                Missing::Refused,
                problems,
            )
        })
        .flatten();
    let test_help_directory = tested
        .then(|| read_test_folder(settings, "TEST_HELP_DIRECTORY", Missing::Refused, problems))
        .flatten();
    let test_email_folder = tested
        .then(|| read_test_folder(settings, "TEST_EMAIL_FOLDER", Missing::Allowed, problems))
        .flatten();
    let google_endpoints = if tested {
        read_test_google_endpoints(settings, problems)
    } else {
        GoogleEndpoints::googles_own()
    };

    ForTests {
        site_version: test_site_version,
        requests_a_day_with_no_key: test_requests_a_day_with_no_key,
        help_search_directory: test_help_search_directory,
        help_directory: test_help_directory,
        email_folder: test_email_folder,
        google_endpoints,
    }
}
