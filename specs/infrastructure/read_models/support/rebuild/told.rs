//! The steps of `rebuild.feature`, in `rebuild.steps.rs`: what it told of how
//! far it had got.

use cucumber::then;

use super::Rebuild;
use super::made::read;

/// Checks the rebuild was told there are `count` streams.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was told another number,
/// or none.
#[then(expr = "the rebuild was told there are {int} streams")]
fn told_streams(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.counted.map(|total| total.streams), Some(count));
}

/// Checks the rebuild was told there are `count` events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was told another number,
/// or none.
#[then(expr = "the rebuild was told there are {int} events")]
fn told_events(world: &mut Rebuild, count: u64) {
    read(world);
    assert_eq!(world.told.counted.map(|total| total.events), Some(count));
}

/// Checks the tournament no event says there is was still there when the streams were counted.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it was gone by then.
#[then(expr = "that tournament was still in tournaments when the streams were counted")]
fn still_there_when_counted(world: &mut Rebuild) {
    read(world);
    assert_eq!(world.told.stray_still_there, Some(true));
}

/// Checks the rebuild said what was done `count` times.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where it said so another number of
/// times.
#[then(regex = r"^the rebuild was told how far it had got (\d+) times?$")]
fn told_how_far(world: &mut Rebuild, count: usize) {
    read(world);
    assert_eq!(world.told.done.len(), count, "{:?}", world.told.done);
}

/// Checks the first, the second or the last thing the rebuild said was done is `count` streams, or
/// events.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it said nothing was done at that
/// place, or another number; or where the step names something other than streams or events, or
/// another place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild was (first|next|last) told (\d+) (streams|events) were done$")]
fn told_done_at(world: &mut Rebuild, place: String, count: u64, what: String) {
    read(world);
    let done = &world.told.done;
    let told = match place.as_str() {
        "first" => done.first(),
        "next" => done.get(1),
        _ => done.last(),
    }
    .unwrap_or_else(|| panic!("It was told {done:?}."));
    let of = match what.as_str() {
        "streams" => told.streams,
        _ => told.events,
    };
    assert_eq!(of, count, "It was told {done:?}.");
}

/// How many tournaments Postgres had been told of when the rebuild said `done` streams were done.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; or where the rebuild never said that
/// many were done.
fn told_of_at(world: &Rebuild, done: u64) -> f32 {
    read(world);
    let told = &world.told;
    told.done
        .iter()
        .position(|each| each.streams == done)
        .and_then(|place| told.tournaments.get(place).copied())
        .unwrap_or_else(|| panic!("It never said {done} streams were done: {:?}", told.done))
}

/// Checks how many tournaments Postgres had been told of when the rebuild said `done` streams were
/// done.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it never said that many were
/// done; or where Postgres had been told of another number.
#[then(
    regex = r"^Postgres had been told of (\d+) tournaments when (\d+) streams were said to be done$"
)]
fn told_of_when(world: &mut Rebuild, tournaments: f32, done: u64) {
    assert_eq!(told_of_at(world, done), tournaments);
}

/// Checks Postgres had been told of no tournaments when the rebuild said `done` streams were done:
/// either never told of the table since it was emptied, which it says as -1, or told of it while it
/// was empty.
///
/// # Panics
///
/// Where nothing was made again yet, or the rebuild failed; where it never said that many were
/// done; or where Postgres had been told of some tournaments.
#[then(
    regex = r"^Postgres had been told of no tournaments when (\d+) streams were said to be done$"
)]
fn told_of_none_when(world: &mut Rebuild, done: u64) {
    let told = told_of_at(world, done);
    assert!(told <= 0.0, "Postgres had been told of {told} tournaments");
}
