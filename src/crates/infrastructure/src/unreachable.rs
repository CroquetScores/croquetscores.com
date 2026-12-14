//! Whether a failure is the database being out of reach, as opposed to the database being there
//! and refusing what it was asked (`database_unavailable.feature`), as `unreachable.ts` tells it for
//! the TypeScript site.
//!
//! The second is a mistake in what the site asked, and calling it unreachable would tell a reader
//! to try again later about something trying again will not mend. So this names what is
//! unreachable rather than treating every failure of the driver as it.

use std::error::Error;
use std::io;

use croquetscores_application::database_unreachable::DATABASE_UNREACHABLE;
use croquetscores_domain::refused::Refused;

// What Postgres says when it is there and will not take the connection, or ended the one it had:
// shutting down or restarting (57P01, 57P02), not accepting connections yet or at all (57P03), out
// of connections (53300), and a connection that failed, was refused or was lost (08001, 08003,
// 08004, 08006, 08007). Not the rest of class 08: 08P01 is a protocol violation, which is something
// the site sent, and trying again will not mend it.
const SQL_STATES: [&str; 9] = [
    "57P01", "57P02", "57P03", "53300", "08001", "08003", "08004", "08006", "08007",
];

// What Postgres says, under a code too general to be taken for this on its own: 55000 is any
// object not being in the state a statement needs, and this is what it says for a database that
// has been closed to connections, which is not 57P03 whatever its name would suggest. Found by
// taking one away, as the TypeScript site found it, and not read from the documentation.
const POSTGRES_SAYINGS: [&str; 4] = [
    "is not currently accepting connections",
    "the database system is starting up",
    "the database system is shutting down",
    "the database system is in recovery mode",
];

// What the network says when nothing is there to talk to, or when what was there has gone:
// refused, timed out, reset, aborted, no route, or the other end closing part way.
fn is_lost(failure: &io::Error) -> bool {
    use io::ErrorKind::{
        BrokenPipe, ConnectionAborted, ConnectionRefused, ConnectionReset, HostUnreachable,
        NetworkUnreachable, NotConnected, TimedOut, UnexpectedEof,
    };
    matches!(
        failure.kind(),
        ConnectionRefused
            | ConnectionReset
            | ConnectionAborted
            | TimedOut
            | HostUnreachable
            | NetworkUnreachable
            | NotConnected
            | BrokenPipe
            | UnexpectedEof
    )
        // A name that could not be looked up has no kind of its own that can be matched, so it is
        // told by what the operating system says of it.
        || failure
            .to_string()
            .contains("failed to lookup address information")
}

fn is_unreachable_itself(failure: &(dyn Error + 'static)) -> bool {
    if let Some(refused) = failure.downcast_ref::<Refused>() {
        return refused.code() == DATABASE_UNREACHABLE;
    }
    if let Some(lost) = failure.downcast_ref::<io::Error>() {
        return is_lost(lost);
    }
    let Some(failure) = failure.downcast_ref::<sqlx::Error>() else {
        return false;
    };
    match failure {
        sqlx::Error::Io(lost) => is_lost(lost),
        // Given up waiting for a connection, which is the database being out of reach unless the
        // pool simply had none free, which the unit of work tells apart, since only it knows how
        // the pool stood.
        sqlx::Error::PoolTimedOut => true,
        sqlx::Error::Database(said) => {
            let code = said.code();
            code.as_deref()
                .is_some_and(|code| SQL_STATES.contains(&code))
                || (code.is_some()
                    && POSTGRES_SAYINGS
                        .iter()
                        .any(|saying| said.message().contains(saying)))
        }
        _ => false,
    }
}

/// Whether `failure`, or anything it was caused by, is the database being out of reach.
#[must_use]
pub fn is_unreachable(failure: &(dyn Error + 'static)) -> bool {
    let mut looking_at = Some(failure);
    while let Some(failure) = looking_at {
        if is_unreachable_itself(failure) {
            return true;
        }
        looking_at = failure.source();
    }
    false
}
