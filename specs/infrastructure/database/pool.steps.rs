//! The steps of `pool.feature`, carried out against the pool the site makes for its database. Not a
//! harness of cargo's: cucumber reads the feature and calls them, and there are no tests besides
//! (AI.md section 1).
//!
//! What a pool connects to is read off the pool and not off a connection made with it: nothing here
//! needs a database, which is what keeps these scenarios quick. A pool connects only when it is
//! first used, so the one made here never does.
use croquetscores_infrastructure::database::pool::{PoolSettings, connected_to, create_pool};
use cucumber::{World, given, then, when};
use sqlx::PgPool;
use sqlx::postgres::PgConnectOptions;
use url::Url;

#[derive(Default, World)]
struct Pools {
    address: Option<String>,
    limit: Option<u32>,
    /// The address the driver was handed. The driver gives back every part of it but the password,
    /// so the password is read from here, and the rest from the pool.
    handed: Option<String>,
    made: Option<Result<PgPool, sqlx::Error>>,
}

impl std::fmt::Debug for Pools {
    // Not the address, which holds a password.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Pools").finish_non_exhaustive()
    }
}

impl Pools {
    /// An address is made here from what a scenario says of it, so that the scenarios say a
    /// password and not how an address spells one. The password is the development database's
    /// unless the scenario says another.
    ///
    /// # Panics
    ///
    /// Never in practice: the address it starts from is a literal that parses and has a host, so a
    /// password can be set on it.
    fn on_localhost(&mut self, password: Option<&str>, asked: Option<(&str, &str)>) {
        let mut address =
            Url::parse("postgres://postgres:postgres@localhost:5432/croquet_scores_development")
                .expect("an address");
        if password.is_some() {
            address.set_password(password).expect("a password");
        }
        if let Some((name, value)) = asked {
            address.query_pairs_mut().append_pair(name, value);
        }
        self.address = Some(address.into());
    }

    /// The pool that was made.
    ///
    /// # Panics
    ///
    /// Where no pool was made yet, or where the database driver refused to make it.
    fn pool(&self) -> &PgPool {
        self.made
            .as_ref()
            .expect("No pool was made.")
            .as_ref()
            .expect("The database driver refused to make the pool.")
    }

    /// The address the driver was handed, without its password.
    ///
    /// # Panics
    ///
    /// Where no pool was made yet.
    fn handed(&self) -> &str {
        self.handed.as_deref().expect("No pool was made.")
    }
}

#[given(expr = "the database address {string}")]
fn the_database_address(world: &mut Pools, address: String) {
    world.address = Some(address);
}

/// Has the database be on localhost, asked for with the password `password`.
///
/// # Panics
///
/// Never in practice: the address it is made from parses and has a host, so a password can be set
/// on it, as `Pools::on_localhost` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a database on localhost with the password {string}")]
fn with_the_password(world: &mut Pools, password: String) {
    world.on_localhost(Some(&password), None);
}

/// Has the database be on localhost, asked for with the application name `name`.
///
/// # Panics
///
/// Never in practice, as `Pools::on_localhost` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a database on localhost asked for with the application name {string}")]
fn with_the_application_name(world: &mut Pools, name: String) {
    world.on_localhost(None, Some(("application_name", &name)));
}

/// Has the database be on localhost, asked to be connected to with encryption.
///
/// # Panics
///
/// Never in practice, as `Pools::on_localhost` says.
#[given(expr = "a database on localhost that is connected to with encryption")]
fn with_encryption(world: &mut Pools) {
    world.on_localhost(None, Some(("sslmode", "require")));
}

/// Has the database be on localhost, asked to be connected to without encryption.
///
/// # Panics
///
/// Never in practice, as `Pools::on_localhost` says.
#[given(expr = "a database on localhost that is connected to without encryption")]
fn without_encryption(world: &mut Pools) {
    world.on_localhost(None, Some(("sslmode", "disable")));
}

#[given(expr = "the pool is allowed {int} connections")]
fn is_allowed(world: &mut Pools, limit: u32) {
    world.limit = Some(limit);
}

/// Makes a pool for the address given, allowed as many connections as the scenario said, and keeps
/// the address the driver was handed.
///
/// # Panics
///
/// Where no address was given.
#[when(expr = "a pool is made for it")]
fn a_pool_is_made(world: &mut Pools) {
    let address = world.address.clone().expect("No address was given.");
    let settings = world
        .limit
        .map_or_else(PoolSettings::default, |limit| PoolSettings {
            connection_limit: limit,
            ..PoolSettings::default()
        });
    world.handed = Some(connected_to(&address));
    world.made = Some(create_pool(&address, settings));
}

/// The whole of the address: what the driver was handed, and that the pool it made of it connects
/// where the driver would connect for the address expected.
///
/// # Panics
///
/// Where no pool was made yet or the driver refused to make it, where `expected` is not an address
/// the driver reads, or where the pool was handed another address or connects anywhere else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pool connects to {string}")]
fn connects_to(world: &mut Pools, expected: String) {
    assert_eq!(world.handed(), expected);
    let wanted: PgConnectOptions = expected.parse().expect("an address the driver reads");
    let options = world.pool().connect_options();
    assert_eq!(options.get_host(), wanted.get_host());
    assert_eq!(options.get_port(), wanted.get_port());
    assert_eq!(options.get_username(), wanted.get_username());
    assert_eq!(options.get_database(), wanted.get_database());
}

/// Checks the pool connects to the host `host`.
///
/// # Panics
///
/// Where no pool was made yet or the driver refused to make it, or where it connects to another
/// host.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pool connects to the host {string}")]
fn connects_to_the_host(world: &mut Pools, host: String) {
    assert_eq!(world.pool().connect_options().get_host(), host);
}

/// Checks the pool was handed the password `password`, as an address spells it.
///
/// # Panics
///
/// Where no pool was made yet or the driver refused to make it, or where it was handed another
/// password. Never otherwise in practice: the address handed is one the driver read, so it parses
/// and takes a password.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pool connects with the password {string}")]
fn connects_with_the_password(world: &mut Pools, password: String) {
    // Made sure of first, since a pool the driver refused would have been handed a password too.
    let _ = world.pool();
    let handed = Url::parse(world.handed()).expect("an address");
    // Compared as an address spells it, which is how the driver is handed it.
    let mut wanted = handed.clone();
    wanted.set_password(Some(&password)).expect("a password");
    assert_eq!(handed.password(), wanted.password());
}

/// Checks the pool connects with the application name `name`.
///
/// # Panics
///
/// Where no pool was made yet or the driver refused to make it, or where it connects with another
/// application name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the pool connects with the application name {string}")]
fn connects_with_the_application_name(world: &mut Pools, name: String) {
    assert_eq!(
        world.pool().connect_options().get_application_name(),
        Some(name.as_str())
    );
}

/// Checks the pool holds at most `limit` connections.
///
/// # Panics
///
/// Where no pool was made yet or the driver refused to make it, or where it holds another number.
#[then(expr = "the pool holds at most {int} connections")]
fn holds_at_most(world: &mut Pools, limit: u32) {
    assert_eq!(world.pool().options().get_max_connections(), limit);
}

/// Checks the driver was handed the address `expected`.
///
/// # Panics
///
/// Where no pool was made yet, or the driver was handed another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the database driver is handed {string}")]
fn the_driver_is_handed(world: &mut Pools, expected: String) {
    assert_eq!(world.handed(), expected);
}

/// Checks the driver refused to make the pool.
///
/// # Panics
///
/// Where no pool was made yet, or the driver made it.
#[then(expr = "the database driver refuses to make the pool")]
fn the_driver_refuses(world: &mut Pools) {
    assert!(
        world.made.as_ref().expect("No pool was made.").is_err(),
        "The database driver made a pool of it."
    );
}

// On tokio, since a pool is made inside the runtime that will run its connections, though none is
// opened here.
/// What the runner carries out of these steps: `pool.feature`, on the runner's runtime.
pub fn carried_out() -> crate::runner::Carried {
    crate::runner::Carried::with(
        "specs/infrastructure/database/pool.feature",
        |features, filter| {
            crate::on_tokio(async move {
                // Run to the end and say what happened, and fail when a step has no definition, since a
                // scenario that quietly did nothing would read as one that passed.
                let writer = Pools::cucumber()
                    .with_default_cli()
                    .fail_on_skipped()
                    .filter_run(features, filter)
                    .await;
                !cucumber::writer::Stats::execution_has_failed(&writer)
            })
        },
    )
}
