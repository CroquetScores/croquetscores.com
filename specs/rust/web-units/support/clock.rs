//! The server's clock, as a scenario sets it: what it reads, and the zone the server is in, which
//! it reads in. On its own rather than in the application's harness, because not everything that
//! reads the server's clock needs the application built, as what sends the email queue does not,
//! and a scenario of either says what the clock reads in the same words.
//!
//! The zone is the clock's, and not the process's as it is in the TypeScript steps, which set `TZ`:
//! setting the environment is unsafe code in Rust, which the workspace forbids, and it would be
//! shared by every scenario running beside this one. It is where the zone could reach the site in
//! any case, since the site reads the time only from its clock (`requested_at.rs`).
//!
//! Included by the runners that set the clock, as `scenario_clock`. It defines no steps, since a
//! step belongs to one world.
use std::sync::{Arc, Mutex};

use croquetscores_web::requested_at::Clock;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

struct Reading {
    now: Timestamp,
    zone: TimeZone,
}

/// What the server's clock reads, and where. The scenario moves it; nothing else does.
#[derive(Clone)]
pub struct ScenarioClock(Arc<Mutex<Reading>>);

impl std::fmt::Debug for ScenarioClock {
    /// Writes what the clock reads, and the zone it reads in.
    ///
    /// # Panics
    ///
    /// Where a step panicked while it was setting the clock.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let reading = self.0.lock().expect("the clock");
        write!(
            formatter,
            "{} in {:?}",
            reading.now,
            reading.zone.iana_name()
        )
    }
}

// Reading a fixed moment until the scenario sets it, as the TypeScript clock does, so that a step
// which sets the clock and a step which builds what reads it can come in either order; and in UTC
// until it is told otherwise, so that no scenario passes or fails by where it was run.
impl Default for ScenarioClock {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Reading {
            now: "2026-09-17T09:00:00Z".parse().expect("a moment"),
            zone: TimeZone::UTC,
        })))
    }
}

impl ScenarioClock {
    /// Sets it to read `moment`, written as an instant is, `2026-09-18T09:00:00Z`.
    ///
    /// # Panics
    ///
    /// Where `moment` is not written as an instant is, or where a step panicked while it was
    /// setting the clock.
    pub fn reads(&self, moment: &str) {
        let now = moment
            .parse()
            .unwrap_or_else(|_| panic!("{moment} is not a moment."));
        self.0.lock().expect("the clock").now = now;
    }

    /// Puts the server in the zone named `zone`, as the zone database names it.
    ///
    /// # Panics
    ///
    /// Where the zone database has no zone named `zone`, or where a step panicked while it was
    /// setting the clock.
    pub fn is_in(&self, zone: &str) {
        let zone = TimeZone::get(zone).unwrap_or_else(|_| panic!("{zone} is not a time zone."));
        self.0.lock().expect("the clock").zone = zone;
    }

    /// Moves it on by `by`.
    ///
    /// # Panics
    ///
    /// Where moving it on by `by` takes it past the last moment a clock can read, or before the
    /// first, or where a step panicked while it was setting the clock.
    pub fn move_on(&self, by: SignedDuration) {
        let mut reading = self.0.lock().expect("the clock");
        reading.now += by;
    }

    /// The clock the server is handed, which reads whatever this has been set to as it is read.
    ///
    /// # Panics
    ///
    /// Where the clock it answers is read after a step panicked while it was setting this one: the
    /// reading panics, though answering the clock does not.
    pub fn clock(&self) -> Clock {
        let reading = Arc::clone(&self.0);
        Arc::new(move || {
            let reading = reading.lock().expect("the clock");
            reading.now.to_zoned_datetime(reading.zone.clone())
        })
    }
}
