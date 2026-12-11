// The steps of aggregate_root.feature, carried out against
// rust/crates/domain/src/aggregate_root.rs. Not a harness of cargo's: cucumber reads
// the feature and calls these, and there are no tests besides (AI.md section 1).
use std::str::FromStr;

use croquetscores_domain::accounts::account::AccountId;
use croquetscores_domain::aggregate_root::{AggregateRoot, State};
use croquetscores_domain::id::{Id, IdKind};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{World, given, then, when};

// A thing that exists only to exercise what every thing that lasts shares. It can be
// opened with a name and renamed, and that is all. Its two events are its own: the
// aggregate root is generic over the kind of event, so nothing real is borrowed.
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
        self.name = event.name().to_owned();
        Ok(())
    }
}

type ExampleThing = AggregateRoot<ExampleState>;

fn open(id: Id<Example>, name: &str, by: AccountId, at: ReadOnlyDate) -> ExampleThing {
    let mut thing = ExampleThing::new(id, ExampleState::default());
    thing.record(ExampleEvent::Opened {
        name: name.to_owned(),
        by,
        at,
    });
    thing
}

fn rename(thing: &mut ExampleThing, name: &str, by: AccountId, at: ReadOnlyDate) {
    thing.record(ExampleEvent::Renamed {
        name: name.to_owned(),
        by,
        at,
    });
}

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
    fn who(&self) -> AccountId {
        self.account.clone().expect("no account has been named")
    }

    fn when(&self) -> ReadOnlyDate {
        self.moment.expect("no moment has been named")
    }

    fn thing(&self) -> &ExampleThing {
        self.thing.as_ref().expect("there is no example thing")
    }

    fn thing_mut(&mut self) -> &mut ExampleThing {
        self.thing.as_mut().expect("there is no example thing")
    }

    fn recorded_at(&self, position: usize) -> &ExampleEvent {
        self.thing()
            .recorded()
            .get(position)
            .unwrap_or_else(|| panic!("it recorded nothing at {}", position + 1))
    }

    // What a stream's events say they were caused by and happened at: someone and a
    // moment, which the scenarios of rebuilding do not look at.
    fn kept_by() -> AccountId {
        AccountId::from_str("account/123e4567-e89b-42d3-a456-426614174000").expect("an account")
    }

    fn kept_at() -> ReadOnlyDate {
        ReadOnlyDate::from_millis(0).expect("a moment")
    }
}

// Who is doing things to the thing, and when ----------------------------

#[given(expr = "the account {string}")]
fn the_account(world: &mut Things, written: String) {
    world.account = Some(AccountId::from_str(&written).expect("an account"));
}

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

// A thing opened without an id being named is given one of its own, as whatever makes
// a thing would give it.
#[when(expr = "a new example thing is opened as {string}")]
fn a_new_example_thing_is_opened_as(world: &mut Things, name: String) {
    world.thing = Some(open(Id::mint(), &name, world.who(), world.when()));
}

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

#[when(expr = "the example thing is rebuilt from the stream {string}")]
fn the_example_thing_is_rebuilt_from_the_stream_named(world: &mut Things, id: String) {
    rebuild(world, Id::from_str(&id).expect("an id of a thing"));
}

#[given(expr = "it is renamed {string}")]
#[when(expr = "it is renamed {string}")]
fn it_is_renamed(world: &mut Things, name: String) {
    let (by, at) = (world.who(), world.when());
    rename(world.thing_mut(), &name, by, at);
}

#[given("what it recorded is handed over")]
#[when("what it recorded is handed over")]
fn what_it_recorded_is_handed_over(world: &mut Things) {
    world.handed = world.thing_mut().hand_over();
}

// What came of it -------------------------------------------------------

#[then(expr = "it is known by {string}")]
fn it_is_known_by(world: &mut Things, id: String) {
    assert_eq!(world.thing().id().value(), id);
}

#[then(expr = "it is called {string}")]
fn it_is_called(world: &mut Things, name: String) {
    assert_eq!(world.thing().state().name, name);
}

#[then(expr = "it expects its stream to be at version {int}")]
fn it_expects_its_stream_to_be_at_version(world: &mut Things, version: u64) {
    assert_eq!(world.thing().expected_version(), version);
}

#[then("it has recorded nothing")]
fn it_has_recorded_nothing(world: &mut Things) {
    assert!(
        world.thing().recorded().is_empty(),
        "{:?}",
        world.thing().recorded()
    );
}

#[then(expr = "it has recorded {int} event(s)")]
fn it_has_recorded_events(world: &mut Things, count: usize) {
    assert_eq!(world.thing().recorded().len(), count);
}

#[then(expr = "the first thing it recorded is its opening as {string}")]
fn the_first_thing_it_recorded_is_its_opening_as(world: &mut Things, name: String) {
    match world.recorded_at(0) {
        ExampleEvent::Opened { name: opened, .. } => assert_eq!(opened, &name),
        other => panic!("it recorded {other:?}"),
    }
}

fn is_renaming_to(world: &Things, position: usize, name: &str) {
    match world.recorded_at(position) {
        ExampleEvent::Renamed { name: renamed, .. } => assert_eq!(renamed, name),
        other => panic!("it recorded {other:?}"),
    }
}

fn handed_is_renaming_to(world: &Things, position: usize, name: &str) {
    match world.handed.get(position) {
        Some(ExampleEvent::Renamed { name: renamed, .. }) => assert_eq!(renamed, name),
        other => panic!("it handed over {other:?}"),
    }
}

#[then(expr = "the first thing handed over is its renaming to {string}")]
fn the_first_thing_handed_over_is_its_renaming_to(world: &mut Things, name: String) {
    handed_is_renaming_to(world, 0, &name);
}

#[then(expr = "the second thing handed over is its renaming to {string}")]
fn the_second_thing_handed_over_is_its_renaming_to(world: &mut Things, name: String) {
    handed_is_renaming_to(world, 1, &name);
}

#[then("nothing else is handed over")]
fn nothing_else_is_handed_over(world: &mut Things) {
    assert_eq!(world.handed.len(), 2, "{:?}", world.handed);
}

#[then(expr = "the first thing it recorded is its renaming to {string}")]
fn the_first_thing_it_recorded_is_its_renaming_to(world: &mut Things, name: String) {
    is_renaming_to(world, 0, &name);
}

#[then(expr = "the second thing it recorded is its renaming to {string}")]
fn the_second_thing_it_recorded_is_its_renaming_to(world: &mut Things, name: String) {
    is_renaming_to(world, 1, &name);
}

#[then(expr = "what it recorded was caused by {string}")]
fn what_it_recorded_was_caused_by(world: &mut Things, account: String) {
    let recorded = world.thing().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.stamp().0.value(), account);
    }
}

#[then(expr = "what it recorded happened at {string}")]
fn what_it_recorded_happened_at(world: &mut Things, moment: String) {
    let recorded = world.thing().recorded();
    assert!(!recorded.is_empty(), "it recorded nothing");
    for event in recorded {
        assert_eq!(event.stamp().1.to_iso_string(), moment);
    }
}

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
