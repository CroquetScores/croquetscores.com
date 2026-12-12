//! The steps of `aggregate_root.feature`, carried out against
//! `rust/crates/domain/src/aggregate_root.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::id::{Id, IdKind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

/// A thing that exists only to exercise what every thing that lasts shares. It can be opened with
/// a name and renamed, and that is all. Its two events are its own: the aggregate root is generic
/// over the kind of event, so nothing real is borrowed.
#[derive(Debug)]
struct Example;

impl IdKind for Example {
    const KIND: &'static str = "thing";
}

#[derive(Debug, Clone)]
enum ExampleEvent {
    Opened {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
    Renamed {
        name: String,
        by: AccountId,
        at: ReadOnlyDate,
    },
}

impl ExampleEvent {
    fn name(&self) -> &str {
        match self {
            Self::Opened { name, .. } | Self::Renamed { name, .. } => name,
        }
    }

    fn stamp(&self) -> (&AccountId, ReadOnlyDate) {
        match self {
            Self::Opened { by, at, .. } | Self::Renamed { by, at, .. } => (by, *at),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExampleError {
    NameMissing,
}

impl ExampleError {
    fn code(self) -> &'static str {
        match self {
            Self::NameMissing => "ExampleThing.NameMissing",
        }
    }
}

#[derive(Debug, Default)]
struct ExampleState {
    name: String,
}

impl State for ExampleState {
    type Event = ExampleEvent;
    type Kind = Example;
    type Error = ExampleError;

    fn apply(&mut self, event: &ExampleEvent) -> Result<(), ExampleError> {
        // A kept event can say anything, so a name that is nothing is not one a thing
        // can be made from.
        if event.name().is_empty() {
            return Err(ExampleError::NameMissing);
        }
        event.name().clone_into(&mut self.name);
        Ok(())
    }
}

type ExampleThing = AggregateRoot<ExampleState>;

/// Opens a thing known by `id` and called `name`, as `by` did at `at`.
///
/// # Panics
///
/// Where `name` is nothing, which a thing cannot be called, so that the thing cannot apply its own
/// opening.
fn open(id: Id<Example>, name: &str, by: AccountId, at: ReadOnlyDate) -> ExampleThing {
    let mut thing = ExampleThing::new(id, ExampleState::default());
    thing.record(ExampleEvent::Opened {
        name: name.to_owned(),
        by,
        at,
    });
    thing
}

/// Renames `thing` to `name`, as `by` did at `at`.
///
/// # Panics
///
/// Where `name` is nothing, which a thing cannot be called, so that the thing cannot apply its own
/// renaming.
fn rename(thing: &mut ExampleThing, name: &str, by: AccountId, at: ReadOnlyDate) {
    thing.record(ExampleEvent::Renamed {
        name: name.to_owned(),
        by,
        at,
    });
}

/// Who is doing things to the example thing and when, the stream it is rebuilt from, and what
/// came of it.
#[derive(Debug, Default, World)]
struct Things {
    account: Option<AccountId>,
    moment: Option<ReadOnlyDate>,
    stream: Vec<ExampleEvent>,
    thing: Option<ExampleThing>,
    handed: Vec<ExampleEvent>,
    refusal: Option<ExampleError>,
}

impl Things {
    /// The account the scenario named.
    ///
    /// # Panics
    ///
    /// Where no account has been named.
    fn who(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    /// The moment the scenario named.
    ///
    /// # Panics
    ///
    /// Where no moment has been named.
    fn when(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    /// The example thing the scenario opened or rebuilt.
    ///
    /// # Panics
    ///
    /// Where the scenario has opened or rebuilt no example thing.
    fn thing(&self) -> &ExampleThing {
        self.thing.as_ref().expect("there is no example thing")
    }

    /// The example thing the scenario opened or rebuilt, to do something to.
    ///
    /// # Panics
    ///
    /// Where the scenario has opened or rebuilt no example thing.
    fn thing_mut(&mut self) -> &mut ExampleThing {
        self.thing.as_mut().expect("there is no example thing")
    }

    /// What the example thing recorded at `position`, counting from nothing.
    ///
    /// # Panics
    ///
    /// Where the scenario has opened or rebuilt no example thing, or it recorded nothing at
    /// `position`.
    fn recorded_at(&self, position: usize) -> &ExampleEvent {
        self.thing()
            .recorded()
            .get(position)
            .unwrap_or_else(|| panic!("it recorded nothing at {}", position + 1))
    }

    /// Who a stream's events say caused them, which the scenarios of rebuilding do not look at.
    ///
    /// # Panics
    ///
    /// Where the domain no longer reads the id written here as an account's.
    fn kept_by() -> AccountId {
        AccountId::from_str("account/123e4567-e89b-42d3-a456-426614174000").expect("an account")
    }

    /// The moment a stream's events say they happened at, which the scenarios of rebuilding do not
    /// look at.
    ///
    /// # Panics
    ///
    /// Where the domain no longer holds the start of 1970 as a moment.
    fn kept_at() -> ReadOnlyDate {
        ReadOnlyDate::from_millis(0).expect("a moment")
    }
}

// Who is doing things to the thing, and when ----------------------------

/// Names the account that does things to the example thing.
///
/// # Panics
///
/// Where `written` is not an account's id.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the account {string}")]
fn the_account(world: &mut Things, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

/// Names the moment things are done to the example thing.
///
/// # Panics
///
/// Where `count` is further from the start of 1970 than a moment can be.
#[given(expr = "the moment {int} milliseconds after the start of 1970")]
fn the_moment(world: &mut Things, count: i64) {
    world.moment = Some(ReadOnlyDate::from_millis(count).expect("a moment"));
}

// The stream a thing is rebuilt from ------------------------------------

#[given(expr = "a stream where the example thing was opened as {string}")]
fn a_stream_where_the_example_thing_was_opened_as(world: &mut Things, name: String) {
    world.stream.push(ExampleEvent::Opened {
        name,
        by: Things::kept_by(),
        at: Things::kept_at(),
    });
}

#[given(expr = "the example thing was then renamed {string}")]
fn the_example_thing_was_then_renamed(world: &mut Things, name: String) {
    world.stream.push(ExampleEvent::Renamed {
        name,
        by: Things::kept_by(),
        at: Things::kept_at(),
    });
}

// What is done to it ----------------------------------------------------

/// Opens a new example thing called `name`. A thing opened without an id being named is given one
/// of its own, as whatever makes a thing would give it.
///
/// # Panics
///
/// Where no account or no moment has been named, or `name` is nothing, as `open` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a new example thing is opened as {string}")]
fn a_new_example_thing_is_opened_as(world: &mut Things, name: String) {
    world.thing = Some(open(Id::mint(), &name, world.who(), world.when()));
}

/// Opens a new example thing called `name`, known by `id`.
///
/// # Panics
///
/// Where `id` is not an id of a thing, or no account or no moment has been named, or `name` is
/// nothing, as `open` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a new example thing is opened as {string} with the id {string}")]
fn a_new_example_thing_is_opened_as_with_the_id(world: &mut Things, name: String, id: String) {
    let id = Id::from_str(&id).expect("an id of a thing");
    world.thing = Some(open(id, &name, world.who(), world.when()));
}

fn rebuild(world: &mut Things, id: Id<Example>) {
    match ExampleThing::rebuilt_from(id, ExampleState::default(), &world.stream) {
        Ok(thing) => world.thing = Some(thing),
        Err(refusal) => world.refusal = Some(refusal),
    }
}

#[given("the example thing is rebuilt from the stream")]
#[when("the example thing is rebuilt from the stream")]
fn the_example_thing_is_rebuilt_from_the_stream(world: &mut Things) {
    rebuild(world, Id::mint());
}

/// Rebuilds the example thing known by `id` from the stream.
///
/// # Panics
///
/// Where `id` is not an id of a thing.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the example thing is rebuilt from the stream {string}")]
fn the_example_thing_is_rebuilt_from_the_stream_named(world: &mut Things, id: String) {
    rebuild(world, Id::from_str(&id).expect("an id of a thing"));
}

/// Renames the example thing to `name`.
///
/// # Panics
///
/// Where no account or no moment has been named, or the scenario has opened or rebuilt no example
/// thing, or `name` is nothing, as `rename` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it is renamed {string}")]
#[when(expr = "it is renamed {string}")]
fn it_is_renamed(world: &mut Things, name: String) {
    let (by, at) = (world.who(), world.when());
    rename(world.thing_mut(), &name, by, at);
}

/// Hands over what the example thing recorded.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing.
#[given("what it recorded is handed over")]
#[when("what it recorded is handed over")]
fn what_it_recorded_is_handed_over(world: &mut Things) {
    world.handed = world.thing_mut().hand_over();
}

// What came of it -------------------------------------------------------

/// Checks the id the example thing is known by.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it is not known by `id`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is known by {string}")]
fn it_is_known_by(world: &mut Things, id: String) {
    assert_eq!(world.thing().id().value(), id);
}

/// Checks what the example thing is called.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it is not called `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is called {string}")]
fn it_is_called(world: &mut Things, name: String) {
    assert_eq!(world.thing().state().name, name);
}

/// Checks the version the example thing expects its stream to be at.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it expects another version than
/// `version`.
#[then(expr = "it expects its stream to be at version {int}")]
fn it_expects_its_stream_to_be_at_version(world: &mut Things, version: u64) {
    assert_eq!(world.thing().expected_version(), version);
}

/// Checks that the example thing has recorded nothing.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it has recorded something.
#[then("it has recorded nothing")]
fn it_has_recorded_nothing(world: &mut Things) {
    assert!(
        world.thing().recorded().is_empty(),
        "{:?}",
        world.thing().recorded()
    );
}

/// Checks how many events the example thing has recorded.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it has recorded other than
/// `count` events.
#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Things, count: usize) {
    assert_eq!(world.thing().recorded().len(), count);
}

/// Checks that the first thing the example thing recorded is its opening as `name`.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it recorded nothing, or the first
/// thing it recorded is not an opening, or not as `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first thing it recorded is its opening as {string}")]
fn the_first_thing_it_recorded_is_its_opening_as(world: &mut Things, name: String) {
    match world.recorded_at(0) {
        ExampleEvent::Opened { name: opened, .. } => assert_eq!(opened, &name),
        other @ ExampleEvent::Renamed { .. } => panic!("it recorded {other:?}"),
    }
}

/// The name `event` renames the example thing to, where it is a renaming. Shared by the checks of
/// what was recorded and of what was handed over, which say differently where it is not one.
fn renamed_to(event: &ExampleEvent) -> Option<&str> {
    match event {
        ExampleEvent::Renamed { name, .. } => Some(name),
        ExampleEvent::Opened { .. } => None,
    }
}

/// Checks that what the example thing recorded at `position` is its renaming to `name`.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it recorded nothing at
/// `position`, or what it recorded there is not a renaming, or not to `name`.
fn is_renaming_to(world: &Things, position: usize, name: &str) {
    let recorded = world.recorded_at(position);
    let renamed = renamed_to(recorded).unwrap_or_else(|| panic!("it recorded {recorded:?}"));
    assert_eq!(renamed, name);
}

/// Checks that what was handed over at `position` is the example thing's renaming to `name`.
///
/// # Panics
///
/// Where nothing was handed over at `position`, or what was is not a renaming, or not to `name`.
fn handed_is_renaming_to(world: &Things, position: usize, name: &str) {
    let handed = world.handed.get(position);
    let renamed = handed
        .and_then(renamed_to)
        .unwrap_or_else(|| panic!("it handed over {handed:?}"));
    assert_eq!(renamed, name);
}

/// Checks that the first thing handed over is the example thing's renaming to `name`.
///
/// # Panics
///
/// As `handed_is_renaming_to` does: where nothing was handed over, or the first thing is not a
/// renaming to `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first thing handed over is its renaming to {string}")]
fn the_first_thing_handed_over_is_its_renaming_to(world: &mut Things, name: String) {
    handed_is_renaming_to(world, 0, &name);
}

/// Checks that the second thing handed over is the example thing's renaming to `name`.
///
/// # Panics
///
/// As `handed_is_renaming_to` does: where fewer than two things were handed over, or the second is
/// not a renaming to `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second thing handed over is its renaming to {string}")]
fn the_second_thing_handed_over_is_its_renaming_to(world: &mut Things, name: String) {
    handed_is_renaming_to(world, 1, &name);
}

/// Checks that the two things handed over were all that was.
///
/// # Panics
///
/// Where other than two things were handed over.
#[then("nothing else is handed over")]
fn nothing_else_is_handed_over(world: &mut Things) {
    assert_eq!(world.handed.len(), 2, "{:?}", world.handed);
}

/// Checks that the first thing the example thing recorded is its renaming to `name`.
///
/// # Panics
///
/// As `is_renaming_to` does: where the scenario has opened or rebuilt no example thing, or it
/// recorded nothing, or the first thing it recorded is not a renaming to `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first thing it recorded is its renaming to {string}")]
fn the_first_thing_it_recorded_is_its_renaming_to(world: &mut Things, name: String) {
    is_renaming_to(world, 0, &name);
}

/// Checks that the second thing the example thing recorded is its renaming to `name`.
///
/// # Panics
///
/// As `is_renaming_to` does: where the scenario has opened or rebuilt no example thing, or it
/// recorded fewer than two things, or the second is not a renaming to `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second thing it recorded is its renaming to {string}")]
fn the_second_thing_it_recorded_is_its_renaming_to(world: &mut Things, name: String) {
    is_renaming_to(world, 1, &name);
}

/// Checks that everything the example thing recorded was caused by `account`.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it recorded nothing, or something
/// it recorded was caused by another account.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Things, account: String) {
    let recorded = world.thing().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.stamp().0.value(), account);
    }
}

/// Checks that everything the example thing recorded happened at `moment`.
///
/// # Panics
///
/// Where the scenario has opened or rebuilt no example thing, or it recorded nothing, or something
/// it recorded happened at another moment.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "what it recorded happened at {string}")]
fn what_it_recorded_happened_at(world: &mut Things, moment: String) {
    let recorded = world.thing().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.stamp().1.to_iso_string(), moment);
    }
}

/// Checks that rebuilding the example thing was refused, and for breaking which rule.
///
/// # Panics
///
/// Where it was not refused, or it was refused for breaking another rule than `code`, or an example
/// thing was made all the same.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Things, code: String) {
    let refusal = world.refusal.expect("it was not refused");
    assert_eq!(refusal.code(), code);
    assert!(world.thing.is_none(), "half of a thing was made");
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Things::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/aggregate_root.feature"
    )));
}
