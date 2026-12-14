//! The pool the site's connections to its database are taken from (`pool.feature`).
//!
//! A database named localhost is on the computer the site runs on, so `127.0.0.1` reaches the same
//! one. It is said that way because localhost is looked up as `::1` before `127.0.0.1` where a computer
//! lists them in that order, Windows with Docker Desktop among them, and nothing answers on `::1`, so
//! every new connection waits there first. That was about a fifth of the time the TypeScript site's
//! scenarios spent, and the address is read here as that site reads it, so that one setting names
//! one database to both.
//!
//! Only localhost, and only by name: any other host was chosen by whoever set the site up. Not done
//! for production alone because nothing here says which is which, and it is the same computer either
//! way. The one way it could go wrong is a Postgres that listens on `::1` and not on IPv4, which its
//! default of listening on localhost does not do.
//!
//! Nor where the connection is encrypted: it may check the name it connects to against the name its
//! certificate was made out to, and a certificate made out to localhost does not match `127.0.0.1`.
//! Every mode but `disable` is left, the ones that check no name included, as the TypeScript site
//! leaves them: a wait is better than working out which modes a driver checks under.

use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use url::Url;

/// How long a request waits for a connection before it is told the database cannot be reached. Ten
/// seconds is long enough for a database to take a connection on a busy day and short enough that
/// nobody is left looking at a page that will not come; whatever runs for long on purpose, an import
/// or a rebuild, can say its own.
pub const DEFAULT_CONNECTION_TIMEOUT: Duration = Duration::from_secs(10);

/// How many connections a pool holds when the site is not told. It is the TypeScript site's number,
/// said here so that the setting means the same to both when it is left out.
pub const DEFAULT_CONNECTION_LIMIT: u32 = 10;

/// What a pool is made with besides its address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolSettings {
    /// How long a request waits for a connection.
    pub connection_timeout: Duration,
    /// How many connections the pool holds at most.
    pub connection_limit: u32,
}

impl Default for PoolSettings {
    fn default() -> Self {
        Self {
            connection_timeout: DEFAULT_CONNECTION_TIMEOUT,
            connection_limit: DEFAULT_CONNECTION_LIMIT,
        }
    }
}

// The settings an address asks for encryption by: the one Postgres's own programs read, the two
// ways the Rust driver spells it, and the TypeScript driver's own, which the Rust one passes over
// and which still says what whoever wrote the address meant.
//
// Any of them asking is enough where a setting is written twice, since the driver takes the last
// and the TypeScript site reads the first, and a wait costs less than a connection refused.
//
// Only the address is read, as the TypeScript site reads only the address: a mode named by the
// PGSSLMODE of the environment, which the driver falls back on, is not seen here. Whoever wants
// localhost connected to by name says so in the address.
fn asks_for_encryption(url: &Url) -> bool {
    url.query_pairs().any(|(name, value)| match &*name {
        "sslmode" | "ssl-mode" => value != "disable",
        "ssl" => value == "true" || value == "1",
        _ => false,
    })
}

/// The address a pool made for `address` connects to: `address` itself, but for a database named
/// localhost that is connected to without encryption, which is connected to as `127.0.0.1`.
///
/// An address that cannot be read is given back as it came, so that the failure is the database
/// driver's, in its own words, and names the setting at fault.
#[must_use]
pub fn connected_to(address: &str) -> String {
    let Ok(mut url) = Url::parse(address) else {
        return address.to_owned();
    };
    let named_localhost = url
        .host_str()
        .is_some_and(|host| host.eq_ignore_ascii_case("localhost"));
    if !named_localhost || asks_for_encryption(&url) {
        return address.to_owned();
    }
    if url.set_host(Some("127.0.0.1")).is_err() {
        return address.to_owned();
    }
    url.into()
}

/// A pool for the database at `address`, which connects when it is first used.
///
/// Made inside the runtime that will run its connections, as everything that waits on the database
/// is: the driver starts the pool's upkeep as the pool is made, and panics where there is no
/// runtime to start it on.
///
/// The TypeScript site's pool is also told what to do when a connection sitting idle fails, since
/// its driver ends the process otherwise. This driver discards such a connection and opens another
/// when one is next wanted, so there is nothing to be told.
///
/// # Errors
///
/// The database driver's own failure where `address` is not one it reads.
pub fn create_pool(address: &str, settings: PoolSettings) -> Result<PgPool, sqlx::Error> {
    // Left to itself a request could wait for a connection for as long as the operating system
    // takes to give up on a database that drops what it is sent. A request that is still waiting is
    // no use to the reader, who would rather be told the site cannot answer.
    PgPoolOptions::new()
        .max_connections(settings.connection_limit)
        .acquire_timeout(settings.connection_timeout)
        .connect_lazy(&connected_to(address))
}
