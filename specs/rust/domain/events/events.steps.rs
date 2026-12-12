//! The steps of `events.feature`, carried out against `rust/crates/domain/src/events.rs`. Not a
//! harness of cargo's: cucumber reads the feature and calls these, and there are no tests besides
//! (`AI.md` section 1).
#![warn(clippy::pedantic)]
use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

use croquetscores_domain::events::{Event, Kind, ReadError};
use cucumber::{World, given, then, when};
use serde_json::{Map, Value, json};

/// Where the examples are, a file to each kind, named for it. They are made up, and say what an
/// event of the kind looks like with every field it can have.
const EXAMPLES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../specs/rust/domain/events/examples"
);

/// The names the scenario looked up, the events it kept, read and wrote, and the examples it
/// listed.
#[derive(Debug, Default, World)]
struct Events {
    name: Option<String>,
    looked_up: Option<Result<Kind, ReadError>>,
    counted: Option<usize>,
    /// Every kind with what was found when its own name was looked up, so that a kind the lookup
    /// does not know, or finds as another, is named.
    each_looked_up: Vec<(Kind, Result<Kind, ReadError>)>,
    // An event as it was kept, under its name, what was made of it, and what
    // was written from that.
    kept: Option<(String, Value)>,
    read: Option<Result<Event, ReadError>>,
    /// The keys the event said that its kind has no field for, where it was read in the way that
    /// says them.
    unknown_keys: Option<Vec<String>>,
    written: Option<(String, Value)>,
    /// The names of the files in the examples folder, without `.json`.
    examples: Option<Vec<String>>,
}

impl Events {
    /// The kind found when the name was looked up.
    ///
    /// # Panics
    ///
    /// Where no name was looked up, or it was refused.
    fn found(&self) -> Kind {
        match self.looked_up.as_ref().expect("no name was looked up") {
            Ok(kind) => *kind,
            Err(refusal) => panic!("the name was refused with {}", refusal.code()),
        }
    }
}

#[given(expr = "the name {string}")]
fn the_name(world: &mut Events, name: String) {
    world.name = Some(name);
}

/// Looks up the kind kept under the name given.
///
/// # Panics
///
/// Where no name was given.
#[when("the name is looked up")]
fn the_name_is_looked_up(world: &mut Events) {
    let name = world.name.as_deref().expect("no name was given");
    world.looked_up = Some(Kind::from_str(name));
}

#[when("the kinds known are counted")]
fn the_kinds_known_are_counted(world: &mut Events) {
    world.counted = Some(Kind::ALL.len());
}

#[when("each kind is looked up by the name it is kept under")]
fn each_kind_is_looked_up(world: &mut Events) {
    world.each_looked_up = Kind::ALL
        .iter()
        .map(|kind| (*kind, Kind::from_str(kind.name())))
        .collect();
}

/// Counts the different names the kinds are kept under: as names and not as kinds, so that two
/// kinds kept under one name are seen as fewer, which counting the list of kinds cannot show.
#[when("the names of the kinds are counted")]
fn the_names_of_the_kinds_are_counted(world: &mut Events) {
    let names: HashSet<&str> = Kind::ALL.iter().map(|kind| kind.name()).collect();
    world.counted = Some(names.len());
}

/// Checks the name the kind found is kept under.
///
/// # Panics
///
/// Where no name was looked up, or it was refused, or the kind found is not kept under `name`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the kind found is kept under {string}")]
fn the_kind_found_is_kept_under(world: &mut Events, name: String) {
    assert_eq!(world.found().name(), name);
}

/// Checks how many were counted. One step for both ways of saying it: what was counted differs,
/// and the scenario says which, in the step that counted.
///
/// # Panics
///
/// Where nothing was counted, or the count is not `count`.
#[then(regex = r"^there are (\d+) (?:of them|different names)$")]
fn there_are(world: &mut Events, count: usize) {
    assert_eq!(world.counted.expect("nothing was counted"), count);
}

/// Checks that each kind is found as itself when its own name is looked up.
///
/// # Panics
///
/// Where no kind was looked up, or a kind's name was refused, or a kind was found as another.
#[then("each is found as itself")]
fn each_is_found_as_itself(world: &mut Events) {
    assert!(!world.each_looked_up.is_empty(), "no kind was looked up");
    for (kind, found) in &world.each_looked_up {
        match found {
            Ok(found) => assert_eq!(found, kind, "{kind:?} was found as {found:?}"),
            Err(refusal) => panic!("{kind:?} was refused with {}", refusal.code()),
        }
    }
}

/// Checks that the name looked up or the event read was refused, and with which code.
///
/// # Panics
///
/// Where neither a name was looked up nor an event read, or both were, or what was asked for was
/// not refused, or it was refused with another code than `code`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused with {string}")]
fn it_is_refused_with(world: &mut Events, code: String) {
    let refusal = match (world.looked_up.as_ref(), world.read.as_ref()) {
        (Some(Err(refusal)), None) | (None, Some(Err(refusal))) => refusal,
        (Some(Ok(kind)), None) => panic!("the name was known, as {kind:?}"),
        (None, Some(Ok(event))) => panic!("the event was read, as {:?}", event.kind()),
        (None, None) => panic!("no name was looked up and no event was read"),
        (Some(_), Some(_)) => panic!("both a name and an event were asked for"),
    };
    assert_eq!(refusal.code(), code);
}

/// The example of the kind kept under `name`, as it is written in its file.
///
/// # Panics
///
/// Where there is no example for `name`, or it cannot be read, or it is not JSON.
fn example(name: &str) -> Value {
    let path = format!("{EXAMPLES}/{name}.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|failure| panic!("there is no example at {path}: {failure}"));
    serde_json::from_str(&text).unwrap_or_else(|failure| panic!("{path} is not JSON: {failure}"))
}

/// What a scenario says a value is, in the words it says it in, and the value that is. The wire
/// form of each is here and not in the feature.
///
/// # Panics
///
/// Where `what` is not a kind of value a scenario can give.
fn given_as(what: &str) -> Value {
    match what {
        "nothing" => Value::Null,
        "a number" => Value::from(7),
        "a text" => Value::from("x"),
        "a yes or no" => Value::Bool(true),
        "a list of texts" => json!(["a"]),
        "a list of numbers" => json!([1]),
        "an empty list" => json!([]),
        other => panic!("{other} is not a kind of value a scenario can give"),
    }
}

/// The keys of the event kept, to change.
///
/// # Panics
///
/// Where no event was kept, or it is not an object.
fn kept_object(world: &mut Events) -> &mut Map<String, Value> {
    let (_, data) = world.kept.as_mut().expect("no event was kept");
    let Value::Object(keys) = data else {
        panic!("the example is not an object");
    };
    keys
}

/// The value of `key` in the event kept, to change; `to` says what the step was to do with it,
/// where there is no `key`.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, as `kept_object` says, or it has no `key`.
fn kept_value<'a>(world: &'a mut Events, key: &str, to: &str) -> &'a mut Value {
    kept_object(world)
        .get_mut(key)
        .unwrap_or_else(|| panic!("the example has no {key} to {to}"))
}

/// Keeps the event `name` as its example says it.
///
/// # Panics
///
/// Where there is no example for `name`, or it cannot be read, or it is not JSON, as `example`
/// says.
#[given(expr = "the kept event {string} as in its example")]
fn the_kept_event_as_in_its_example(world: &mut Events, name: String) {
    let data = example(&name);
    world.kept = Some((name, data));
}

/// Keeps the event `name` as a value of the kind `what`, and not as an object.
///
/// # Panics
///
/// Where `what` is not a kind of value a scenario can give, as `given_as` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the kept event {string} is given as {}")]
fn the_kept_event_is_given_as(world: &mut Events, name: String, what: String) {
    world.kept = Some((name, given_as(&what)));
}

/// Keeps the event `name` as a list of what its example says: what an event says, as a list in the
/// order its fields are declared, which is also an event to a derived reader that reads a list
/// field by field. For a kind whose fields are declared in the order their names sort in, which the
/// maps here keep them in: the one this is asked of says who caused it, then when.
///
/// # Panics
///
/// Where there is no example for `name`, or it cannot be read, or it is not JSON, as `example`
/// says, or the example is not an object.
#[given(expr = "the kept event {string} is a list of what its example says")]
fn the_kept_event_is_a_list(world: &mut Events, name: String) {
    let Value::Object(keys) = example(&name) else {
        panic!("the example is not an object");
    };
    world.kept = Some((
        name,
        Value::Array(keys.into_iter().map(|(_, said)| said).collect()),
    ));
}

/// Leaves `key` out of the event kept. A key that is not there to be left out, or changed, would
/// make the scenario say nothing, so it is a mistake in the scenario and is said to be.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, or it has no `key` to leave out.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it has no {string}")]
fn it_has_no(world: &mut Events, key: String) {
    assert!(
        kept_object(world).remove(&key).is_some(),
        "the example has no {key} to leave out"
    );
}

/// Makes `key` of the event kept null.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, or it has no `key` to make null.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its {string} is null")]
fn its_is_null(world: &mut Events, key: String) {
    *kept_value(world, &key, "make null") = Value::Null;
}

/// Makes `key` of the event kept a value of the kind `what`.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, or it has no `key` to change, or `what` is not
/// a kind of value a scenario can give, as `given_as` says.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its {string} is given as {}")]
fn its_is_given_as(world: &mut Events, key: String, what: String) {
    let slot = kept_value(world, &key, "change");
    *slot = given_as(&what);
}

/// Makes `key` of the event kept the text `text`.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, or it has no `key` to change.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its {string} is the text {string}")]
fn its_is_the_text(world: &mut Events, key: String, text: String) {
    *kept_value(world, &key, "change") = Value::from(text);
}

/// Adds `key` to the event kept.
///
/// # Panics
///
/// Where no event was kept, or it is not an object, or it has `key` already.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "it has an extra key {string}")]
fn it_has_an_extra_key(world: &mut Events, key: String) {
    let before = kept_object(world).insert(key.clone(), Value::from(1));
    assert!(before.is_none(), "the example has {key} already");
}

/// Reads the event kept.
///
/// # Panics
///
/// Where no event was kept, or the domain panics on reading it, which `Event::from_stored` says
/// never happens in practice.
#[when("the event is read")]
fn the_event_is_read(world: &mut Events) {
    let (name, data) = world.kept.as_ref().expect("no event was kept");
    world.read = Some(Event::from_stored(name, data));
}

/// Reads the event kept leniently, saying the keys its kind has no field for.
///
/// # Panics
///
/// Where no event was kept, or the domain panics on reading it, which
/// `Event::from_stored_leniently` says never happens in practice.
#[when("the event is read leniently")]
fn the_event_is_read_leniently(world: &mut Events) {
    let (name, data) = world.kept.as_ref().expect("no event was kept");
    match Event::from_stored_leniently(name, data) {
        Ok((event, unknown)) => {
            world.read = Some(Ok(event));
            world.unknown_keys = Some(unknown);
        }
        Err(refusal) => world.read = Some(Err(refusal)),
    }
}

/// Checks that the event read was not refused.
///
/// # Panics
///
/// Where no event was read, or it was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Events) {
    match world.read.as_ref().expect("no event was read") {
        Ok(_) => {}
        Err(refusal) => panic!("the event was refused with {}", refusal.code()),
    }
}

/// Checks the keys the event read had no field for.
///
/// # Panics
///
/// Where the event was not read leniently, or the keys it had no field for are not `keys`.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the keys it had no field for are {string}")]
fn the_keys_it_had_no_field_for_are(world: &mut Events, keys: String) {
    let unknown = world
        .unknown_keys
        .as_ref()
        .expect("the event was not read leniently");
    assert_eq!(unknown.join(", "), keys);
}

/// Checks that the event read had a field for every key.
///
/// # Panics
///
/// Where the event was not read leniently, or it had no field for a key.
#[then("it had a field for every key")]
fn it_had_a_field_for_every_key(world: &mut Events) {
    let unknown = world
        .unknown_keys
        .as_ref()
        .expect("the event was not read leniently");
    assert!(unknown.is_empty(), "it had no field for {unknown:?}");
}

/// Checks that `key` is not in what the event was written as.
///
/// # Panics
///
/// Where no event was written, or `key` was written.
#[allow(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is no {string} in what was written")]
fn there_is_no_key_in_what_was_written(world: &mut Events, key: String) {
    let (_, written) = world.written.as_ref().expect("no event was written");
    assert!(written.get(&key).is_none(), "{key} was written");
}

/// Writes the event read.
///
/// # Panics
///
/// Where no event was read, or it was refused, or the domain panics on writing it, which
/// `Event::data` says never happens in practice.
#[when("the event is written")]
fn the_event_is_written(world: &mut Events) {
    match world.read.as_ref().expect("no event was read") {
        Ok(event) => world.written = Some((event.name().to_owned(), event.data())),
        Err(refusal) => panic!("the event was refused with {}", refusal.code()),
    }
}

/// Checks that the event was written as it was kept.
///
/// # Panics
///
/// Where no event was kept or none was written, or it was written under another name, or what was
/// written differs from what was kept.
#[then("what was written is what was kept")]
fn what_was_written_is_what_was_kept(world: &mut Events) {
    let (kept_name, kept) = world.kept.as_ref().expect("no event was kept");
    let (name, written) = world.written.as_ref().expect("no event was written");
    assert_eq!(name, kept_name, "it was written under another name");
    assert_eq!(written, kept);
}

/// Lists the examples, by the names of their files.
///
/// # Panics
///
/// Where there is no folder of examples, or it or a file in it cannot be read.
#[when("the examples are listed")]
fn the_examples_are_listed(world: &mut Events) {
    let mut listed: Vec<String> = fs::read_dir(EXAMPLES)
        .unwrap_or_else(|failure| panic!("there is no folder of examples at {EXAMPLES}: {failure}"))
        .map(|entry| {
            let file = entry.expect("a file in the examples").file_name();
            let file = file.to_string_lossy().into_owned();
            // Anything that is not a .json file keeps its whole name, which is
            // no kind's, so that it is found among what has no business there.
            file.strip_suffix(".json")
                .map(str::to_owned)
                .unwrap_or(file)
        })
        .collect();
    listed.sort();
    world.examples = Some(listed);
}

/// The examples listed.
///
/// # Panics
///
/// Where the examples were not listed.
fn listed(world: &Events) -> &[String] {
    world
        .examples
        .as_deref()
        .expect("the examples were not listed")
}

/// Checks that there are `count` kinds, and an example for each.
///
/// # Panics
///
/// Where there are not `count` kinds, or the examples were not listed, or a kind has no example.
#[then(expr = "there is an example for each of the {int} kinds")]
fn there_is_an_example_for_each_kind(world: &mut Events, count: usize) {
    assert_eq!(Kind::ALL.len(), count, "that is not the number of kinds");
    let without: Vec<&str> = Kind::ALL
        .iter()
        .map(|kind| kind.name())
        .filter(|name| !listed(world).iter().any(|listed| listed == name))
        .collect();
    assert!(without.is_empty(), "there is no example for {without:?}");
}

/// Checks that every example listed is of a kind.
///
/// # Panics
///
/// Where the examples were not listed, or one is of no kind.
#[then("there is no example for any name that is not a kind")]
fn there_is_no_example_for_any_name_that_is_not_a_kind(world: &mut Events) {
    let strays: Vec<&String> = listed(world)
        .iter()
        .filter(|name| Kind::from_str(name).is_err())
        .collect();
    assert!(
        strays.is_empty(),
        "these are the examples of no kind: {strays:?}"
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Events::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/events"
    )));
}
