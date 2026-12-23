//! The steps of reading a tournament's events, over the world of the application's features about
//! accounts and tournaments: readings asked through the mediator the application's tournaments are
//! stood up in, of a tournament found where the scenario says or where the tournament it names is
//! found now, and what they answered. Included by the steps of reading a tournament's events.
use croquetscores_application::operations::tournaments::itself::events_of_tournament::{
    EventsOfTournament, EventsOfTournamentAnswered, KeptTournamentEvent,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Asks the mediator, as the account registered at `address`, for the events of the tournament
    /// found at `at`, and keeps what it answered.
    ///
    /// # Panics
    ///
    /// Where `address` is not an email address or no account was registered at it, or no part of
    /// the application has been stood up, or asking the mediator panics, as `Mediator::query` says.
    async fn read_the_events(&mut self, address: &str, at: String) {
        let account = self.account_id_for(address);
        let outcome = self
            .mediator()
            .query(EventsOfTournament {
                account: account.value().to_owned(),
                address: at,
                website: self.website_asked_from(),
            })
            .await;
        self.tournaments.events_read = self.answered_or_refused(outcome);
    }

    /// The events answered, once reading was not refused: a step reading them from a refused
    /// request would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused.
    fn the_events_read(&self) -> &EventsOfTournamentAnswered {
        self.tournaments
            .events_read
            .as_ref()
            .unwrap_or_else(|| panic!("Reading was refused: {:?}", self.failure))
    }

    /// The events the last reading answered, in their order.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused.
    fn the_events_answered(&self) -> &[KeptTournamentEvent] {
        &self.the_events_read().events
    }

    /// The kind of each event answered, in their order.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused.
    fn kinds_answered(&self) -> Vec<&str> {
        self.the_events_answered()
            .iter()
            .map(|event| event.kind.as_str())
            .collect()
    }

    /// The first event answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused, or no event is answered.
    fn the_first_event_answered(&self) -> &KeptTournamentEvent {
        self.the_events_answered()
            .first()
            .expect("No event is answered.")
    }

    /// The first event answered that is of `kind`.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused, or no event answered is of
    /// `kind`.
    fn the_event_answered_of_kind(&self, kind: &str) -> &KeptTournamentEvent {
        self.the_events_answered()
            .iter()
            .find(|event| event.kind == kind)
            .unwrap_or_else(|| panic!("The events answered are {:?}.", self.kinds_answered()))
    }

    /// Where in the events answered the first of `kind` is.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused, or no event answered is of
    /// `kind`.
    fn place_of(&self, kind: &str) -> usize {
        self.kinds_answered()
            .iter()
            .position(|each| *each == kind)
            .unwrap_or_else(|| panic!("The events answered are {:?}.", self.kinds_answered()))
    }
}

/// Where the tournament called `name` is found now, as its page is asked for it.
///
/// # Panics
///
/// Where no tournament called `name` was created, nothing keeps tournaments, reading it from the
/// store fails, nothing is kept of it, `address` is not an email address or no account was
/// registered at it, or no part of the application has been stood up, or asking the mediator
/// panics, as `Mediator::query` says.
#[when(expr = "the reader signed in to the account for {string} reads the events of {string}")]
async fn reads(world: &mut Accounts, address: String, name: String) {
    let id = world.tournament_named(&name);
    let found = world
        .tournaments_keeping()
        .tournament(&id)
        .await
        .unwrap_or_else(|| panic!("Nothing is kept of {name}."));
    world
        .read_the_events(&address, found.address().to_string())
        .await;
}

/// Reads the events of the tournament found at `at`, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or no part of the
/// application has been stood up, or asking the mediator panics, as `Mediator::query` says.
#[when(
    expr = "the reader signed in to the account for {string} reads the events of the tournament found at {string}"
)]
async fn reads_found_at(world: &mut Accounts, address: String, at: String) {
    world.read_the_events(&address, at).await;
}

/// Checks how many events are answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or another number of events are
/// answered.
#[then(regex = r"^(\d+) events? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_events_answered().len(), count);
}

/// Checks the kind of the first event answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event is answered, or the first is
/// of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first event answered is a {string}")]
fn the_first_is_a(world: &mut Accounts, kind: String) {
    assert_eq!(world.the_first_event_answered().kind, kind);
}

/// Checks the kind of the last event answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event is answered, or the last is
/// of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last event answered is a {string}")]
fn the_last_is_a(world: &mut Accounts, kind: String) {
    let last = world
        .the_events_answered()
        .last()
        .expect("No event is answered.");
    assert_eq!(last.kind, kind);
}

/// Checks an event answered is of `kind`.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or no event answered is of `kind`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "an event answered is a {string}")]
fn one_is_a(world: &mut Accounts, kind: String) {
    world.the_event_answered_of_kind(&kind);
}

/// Checks no event answered is of `kind`.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or an event answered is of `kind`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no event answered is a {string}")]
fn none_is_a(world: &mut Accounts, kind: String) {
    assert!(
        !world.kinds_answered().contains(&kind.as_str()),
        "The events answered are {:?}.",
        world.kinds_answered()
    );
}

/// Checks when the first event answered happened.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event is answered, `at` cannot be
/// read as a moment, or the first happened at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first event answered happened at {string}")]
fn the_first_happened_at(world: &mut Accounts, at: String) {
    assert_eq!(
        world.the_first_event_answered().happened_at,
        moment(&at).to_iso_string()
    );
}

/// Checks the name the first event answered carried.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event is answered, or the first
/// carried another name, or none.
#[then(expr = "the first event answered carried the name {string}")]
fn the_first_carried_the_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world.the_first_event_answered().carried.get("name"),
        Some(&serde_json::Value::String(name))
    );
}

/// Checks the first event answered was kept in the stream of the tournament the scenario looks at.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing has been read yet, the reading was refused,
/// no event is answered, or the first was kept in another stream.
#[then(expr = "the first event answered was kept in the tournament's stream")]
fn the_first_kept_in_the_tournaments_stream(world: &mut Accounts) {
    let looking = world.tournament_looked_at();
    assert_eq!(world.the_first_event_answered().stream, looking.value());
}

// A stream is named for what it holds, before the id that tells one from another:
// "commentary/0d1e2f3a-…".
/// Checks the first event answered of `kind` was kept in a stream of the kind `stream`.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event answered is of `kind`, or the
/// first that is was kept in a stream of another kind.
fn kept_in_a(world: &Accounts, kind: &str, stream: &str) {
    let kept = &world.the_event_answered_of_kind(kind).stream;
    assert!(
        kept.starts_with(&format!("{stream}/")),
        "The {kind} event was kept in {kept}."
    );
}

/// Checks the event answered of `kind` was kept in a competition's stream.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event answered is of `kind`, or the
/// first that is was kept in a stream of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the event answered that is a {string} was kept in the competition's stream")]
fn kept_in_the_competitions_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "competition");
}

/// Checks the event answered of `kind` was kept in a commentary's stream.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event answered is of `kind`, or the
/// first that is was kept in a stream of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the event answered that is a {string} was kept in the commentary's stream")]
fn kept_in_the_commentarys_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "commentary");
}

/// Checks the event answered of `kind` was kept in a manager note's stream.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event answered is of `kind`, or the
/// first that is was kept in a stream of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the event answered that is a {string} was kept in the manager note's stream")]
fn kept_in_the_manager_notes_stream(world: &mut Accounts, kind: String) {
    kept_in_a(world, &kind, "manager-note");
}

// Said of two events there are: a step before it says so, so that this is only about their order.
/// Checks the first event answered of `sooner` comes before the first of `later`.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, no event answered is of `sooner` or of
/// `later`, or the first of `sooner` comes after the first of `later`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the event answered that is a {string} comes before the event answered that is a {string}"
)]
fn comes_before(world: &mut Accounts, sooner: String, later: String) {
    assert!(
        world.place_of(&sooner) < world.place_of(&later),
        "The events answered are {:?}.",
        world.kinds_answered()
    );
}

/// Checks the name of the tournament whose events are answered.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or they are of a tournament called
/// something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the events answered are of the tournament called {string}")]
fn of_the_tournament_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_events_read().name, name);
}
