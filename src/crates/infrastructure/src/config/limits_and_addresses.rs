//! What the site is configured with, in `config.rs`: the limits on requests and connections, the
//! world rankings' addresses, the port and the database's switch.

use crate::config::said;
use crate::database::pool::DEFAULT_CONNECTION_LIMIT;
use crate::world_rankings::website::{DEFAULT_WAIT, world_ranking_address};
use croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::num::NonZeroU32;
use std::time::Duration;

use super::outside_services::is_web_address;
use super::{WorldRankingAddresses, quoted, whole_number};

// Two a second unless told, which is quicker than anybody reads and slower than a program that is
// scanning.
const DEFAULT_PAGE_REQUESTS_A_MINUTE: u32 = 120;

// A whole number of pages, one or more, and nothing else: nought would turn every reader who is not
// signed in away, and anything that is not a whole number was meant as something else. More than
// four thousand million is refused with what is not a number, as the connection limit is, since an
// allowance so large is no allowance and whoever wrote it meant something else.
pub(super) fn read_page_requests_a_minute<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u32 {
    let key = "PAGE_REQUESTS_A_MINUTE";
    let Some(written) = said(settings, key) else {
        return DEFAULT_PAGE_REQUESTS_A_MINUTE;
    };
    match whole_number(written).and_then(|allowance| u32::try_from(allowance).ok()) {
        Some(allowance) if allowance >= 1 => allowance,
        _ => {
            problems.push(format!(
                "{key} must be a whole number of pages, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_PAGE_REQUESTS_A_MINUTE
        }
    }
}

// Where the lists are, which a deployment is told only where it must not ask the rankings' own
// site (the scenarios stand another in its place): both or neither.
pub(super) fn read_world_ranking_addresses<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> WorldRankingAddresses {
    const ASSOCIATION_CROQUET: &str = "WORLD_RANKING_AC_ADDRESS";
    const GOLF_CROQUET: &str = "WORLD_RANKING_GC_ADDRESS";
    let association_croquet = said(settings, ASSOCIATION_CROQUET);
    let golf_croquet = said(settings, GOLF_CROQUET);
    if association_croquet.is_none() && golf_croquet.is_none() {
        return WorldRankingAddresses {
            association_croquet: world_ranking_address(WorldRankingSport::AssociationCroquet)
                .to_owned(),
            golf_croquet: world_ranking_address(WorldRankingSport::GolfCroquet).to_owned(),
        };
    }
    // A list is fetched from it, so what is not an address stops the site starting and not the
    // import, long after, with nothing said about which setting it was.
    for (key, written) in [
        (ASSOCIATION_CROQUET, association_croquet),
        (GOLF_CROQUET, golf_croquet),
    ] {
        if let Some(written) = written.filter(|written| !is_web_address(written)) {
            problems.push(format!(
                "{key} must be a web address, not {}.",
                quoted(written)
            ));
        }
    }
    if association_croquet.is_none() {
        problems.push(format!(
            "{ASSOCIATION_CROQUET} is needed with {GOLF_CROQUET}."
        ));
    }
    if golf_croquet.is_none() {
        problems.push(format!(
            "{GOLF_CROQUET} is needed with {ASSOCIATION_CROQUET}."
        ));
    }
    WorldRankingAddresses {
        association_croquet: association_croquet.unwrap_or_default().to_owned(),
        golf_croquet: golf_croquet.unwrap_or_default().to_owned(),
    }
}

pub(super) fn read_world_ranking_wait<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> Duration {
    let key = "WORLD_RANKING_WAIT_MILLISECONDS";
    let Some(written) = said(settings, key) else {
        return DEFAULT_WAIT;
    };
    match whole_number(written) {
        Some(milliseconds) if milliseconds >= 1 => Duration::from_millis(milliseconds),
        _ => {
            problems.push(format!(
                "{key} must be a whole number of milliseconds, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_WAIT
        }
    }
}

// More than a pool can be told to hold is refused with what is not a number, since no database
// accepts so many and whoever wrote it meant something else.
pub(super) fn read_database_connection_limit<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u32 {
    let key = "DATABASE_CONNECTION_LIMIT";
    let Some(written) = said(settings, key) else {
        return DEFAULT_CONNECTION_LIMIT;
    };
    match whole_number(written).and_then(|limit| u32::try_from(limit).ok()) {
        Some(limit) if limit >= 1 => limit,
        _ => {
            problems.push(format!(
                "{key} must be a whole number of connections, one or more, not {}.",
                quoted(written)
            ));
            DEFAULT_CONNECTION_LIMIT
        }
    }
}

/// The port a site listens on where nobody has said another.
pub const DEFAULT_PORT: u16 = 3000;

// A port there is one of, or nothing said. Blank is nothing said, as it is for every setting here,
// and not port 0, which would have the machine choose one and leave a site that looks well and
// that nobody can find.
pub(super) fn read_port<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> u16 {
    let key = "PORT";
    let Some(written) = said(settings, key) else {
        return DEFAULT_PORT;
    };
    match whole_number(written).and_then(|port| u16::try_from(port).ok()) {
        Some(port) if port >= 1 => port,
        _ => {
            problems.push(format!(
                "{key} must be a whole number between 1 and 65535, not {}.",
                quoted(written)
            ));
            DEFAULT_PORT
        }
    }
}

/// Where the switch for database access is kept where nobody has said.
pub const DEFAULT_DATABASE_ACCESS_FILE: &str = ".database-access";

/// How long the site waits between emails saying the database cannot be reached, where nobody has
/// said otherwise: long enough that an outage of an afternoon is a handful of emails, and short
/// enough that one which begins again soon after it ended is told of.
pub const DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES: NonZeroU32 =
    NonZeroU32::new(30).expect("thirty is more than none");

// A whole number of minutes, one or more, and refused otherwise: a fraction, a unit after it or a
// word would be read by somebody as something, and the site would wait for what nobody meant.
pub(super) fn read_database_unreachable_email_interval<S: BuildHasher>(
    settings: &HashMap<String, String, S>,
    problems: &mut Vec<String>,
) -> NonZeroU32 {
    let key = "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES";
    let Some(written) = said(settings, key) else {
        return DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES;
    };
    let Some(minutes) = whole_number(written)
        .and_then(|minutes| u32::try_from(minutes).ok())
        .and_then(NonZeroU32::new)
    else {
        problems.push(format!(
            "{key} must be a whole number of minutes, one or more, not {}.",
            quoted(written)
        ));
        return DEFAULT_DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES;
    };
    minutes
}
