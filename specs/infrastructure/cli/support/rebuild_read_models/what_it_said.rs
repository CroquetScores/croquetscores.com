//! The steps of `rebuild_read_models.feature`, in `cli/rebuild_read_models.steps.rs`: what it said.

use cucumber::then;

use super::{RebuildScript, is_update};

// "database access is off for 20 minutes", "the rebuild took 10.0 minutes", "there are 2,500
// streams in the event store", and the rest are sentences the script says in so many words. Three
// are not: "the minutes are needed" is said as "The minutes are needed: --minutes <minutes>.",
// "how it is used" as the usage line, and "expected return could not be moved" as "The site's
// expected return could not be moved".
/// Checks the script said `words`, or what the step's words stand for.
///
/// # Panics
///
/// Where no line the script said holds the words, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild script says (.+)$")]
pub(super) fn says(world: &mut RebuildScript, words: String) {
    let wanted = match words.as_str() {
        "the minutes are needed" => "minutes are needed",
        "how it is used" => "usage:",
        _ => &words,
    };
    assert!(world.says(wanted), "The script said:\n{}", world.all_said());
}

// "how long it took" is a thing the script says as "took".
/// Checks the script did not say `words`, or what the step's words stand for.
///
/// # Panics
///
/// Where a line the script said holds the words, or where a lock on what is kept has been poisoned
/// by a panic while it was held.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the rebuild script does not say (.+)$")]
fn does_not_say(world: &mut RebuildScript, words: String) {
    let wanted = if words == "how long it took" {
        "took"
    } else {
        &words
    };
    assert!(
        !world.says(wanted),
        "The script said:\n{}",
        world.all_said()
    );
}

/// Checks the script said `count` updates.
///
/// # Panics
///
/// Where it said another number, or where a lock on what is kept has been poisoned by a panic while
/// it was held.
#[then(regex = r"^the rebuild script said (\d+) updates?$")]
fn said_updates(world: &mut RebuildScript, count: usize) {
    assert_eq!(world.updates_at().len(), count, "{}", world.all_said());
}

/// Checks the script said `count` times that the expected return could not be moved.
///
/// # Panics
///
/// Where it said so another number of times, or where a lock on what is kept has been poisoned by a
/// panic while it was held.
#[then(regex = r"^the rebuild script said the expected return could not be moved (\d+) times?$")]
fn could_not_move_said(world: &mut RebuildScript, count: usize) {
    let said = world
        .said()
        .iter()
        .filter(|line| line.contains("could not be moved"))
        .count();
    assert_eq!(said, count, "{}", world.all_said());
}

/// Checks the script said each of the things the step names, in that order.
///
/// # Panics
///
/// Where one of them was not said after the one before it, or where a lock on what is kept has been
/// poisoned by a panic while it was held.
#[then(
    expr = "the rebuild script said, in order, that access was off, how many streams there are, the updates, that the read models were made again, how long it took, and that access was on"
)]
fn said_in_order(world: &mut RebuildScript) {
    let lines = world.said();
    let at = |wanted: &dyn Fn(&str) -> bool, from: usize| {
        lines
            .iter()
            .skip(from)
            .position(|line| wanted(line))
            .map(|place| place + from)
    };
    let mut from = 0;
    let wanted: [&dyn Fn(&str) -> bool; 6] = [
        &|line| line.contains("access is off"),
        &|line| line.contains("in the event store"),
        &|line| is_update(line),
        &|line| line.contains("made again from"),
        &|line| line.contains("took"),
        &|line| line.contains("access is on"),
    ];
    for each in wanted {
        let place = at(each, from);
        assert!(place.is_some(), "Out of order:\n{}", lines.join("\n"));
        from = place.unwrap_or_default();
    }
}
