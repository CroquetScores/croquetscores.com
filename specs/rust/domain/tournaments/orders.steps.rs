//! The steps of `orders.feature`, carried out against
//! `rust/crates/domain/src/tournaments/orders.rs`. Not a harness of cargo's: cucumber reads the
//! feature and calls these, and there are no tests besides (`AI.md` section 1).
use croquetscores_domain::tournaments::orders::{
    Direction, ORDER_STEP, OrderError, check_order, order_after, order_past,
};
use cucumber::{World, given, then, when};

#[path = "../support/lookup.rs"]
#[allow(
    dead_code,
    reason = "each world that includes it uses only some of its methods"
)]
mod lookup;
use lookup::Lookup;

/// The orders of what is listed, and the order checked or given.
#[derive(Debug, Default, World)]
struct Orderings {
    listed: Vec<i64>,
    /// The order given where one was asked for, or that there was no room for one.
    given: Lookup<i64>,
    checked: Option<Result<i64, OrderError>>,
}

/// Checks the order `text`.
///
/// # Panics
///
/// Where `text` cannot be read as a number.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the order {string} is checked")]
fn the_order_is_checked(world: &mut Orderings, text: String) {
    let order: f64 = text
        .parse()
        .unwrap_or_else(|failure| panic!("{text} is not a number: {failure}"));
    world.checked = Some(check_order(order));
}

/// Checks the order was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was kept, or was refused for breaking another rule, or no order has been checked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the order is refused for breaking {string}")]
fn the_order_is_refused_for_breaking(world: &mut Orderings, code: String) {
    match world.checked.as_ref().expect("no order was checked") {
        Ok(order) => panic!("the order was kept, as {order}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

/// Checks the order was kept.
///
/// # Panics
///
/// Where it was refused, or no order has been checked.
#[then("the order is kept")]
fn the_order_is_kept(world: &mut Orderings) {
    match world.checked.as_ref().expect("no order was checked") {
        Ok(_) => {}
        Err(refusal) => panic!("the order was refused for breaking {}", refusal.code()),
    }
}

#[given("nothing is listed")]
fn nothing_is_listed(world: &mut Orderings) {
    world.listed.clear();
}

#[given(expr = "something listed at {int}")]
fn something_listed_at(world: &mut Orderings, order: i64) {
    world.listed.push(order);
}

#[given(expr = "{int} things listed")]
fn things_listed(world: &mut Orderings, count: i64) {
    world.listed = (1..=count).map(|index| index * ORDER_STEP).collect();
}

#[given(expr = "things listed at {int}, {int} and {int}")]
fn things_listed_at(world: &mut Orderings, first: i64, second: i64, third: i64) {
    world.listed = vec![first, second, third];
}

/// Puts something last among the things listed.
///
/// # Panics
///
/// Where an order the scenario listed is within `ORDER_STEP` of `i64::MAX`, as `order_after` says,
/// since the steps list orders as written and not through `check_order`.
#[when("something is put last")]
fn something_is_put_last(world: &mut Orderings) {
    world.given = Lookup::Found(order_after(world.listed.iter().copied()));
}

/// Moves the one at `place` up or down.
///
/// # Panics
///
/// Where `direction` is neither up nor down, or where the orders the scenario listed either side of
/// the place add up to more than `i64::MAX`, as `order_past` says, since the steps list orders as
/// written and not through `check_order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the one at place {int} is moved {word}")]
fn the_one_at_place_is_moved(world: &mut Orderings, place: usize, direction: String) {
    let direction = direction
        .parse::<Direction>()
        .unwrap_or_else(|_| panic!("{direction} is not a direction"));
    world.given = order_past(&world.listed, place, direction).into();
}

/// Checks the order given is `order`.
///
/// # Panics
///
/// Where some other order was given, or none was.
#[then(expr = "it is given {int}")]
fn it_is_given(world: &mut Orderings, order: i64) {
    assert_eq!(world.given.as_found(), Some(&order));
}

/// Checks what was given is refused as an order for not being whole.
///
/// # Panics
///
/// Where it is kept as an order, or refused for another reason, or nothing has been given.
#[then("what it is given is not an order")]
fn what_it_is_given_is_not_an_order(world: &mut Orderings) {
    let given = *world.given.as_found().expect("nothing was given");
    // Said as a number that may not be whole, as it is checked when it arrives.
    #[expect(
        clippy::cast_precision_loss,
        reason = "as on the old site, an order a float cannot hold is rounded, and that is checked"
    )]
    let checked = check_order(given as f64);
    assert_eq!(checked, Err(OrderError::NotWhole), "{given} is an order");
}

/// Checks nothing was given, there being no room.
///
/// # Panics
///
/// Where an order was given, or nothing has been asked for.
#[then("there is no room for it")]
fn there_is_no_room_for_it(world: &mut Orderings) {
    assert_eq!(
        world.given.expect_looked_for("nothing has been asked for"),
        None
    );
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(
        Orderings::cucumber()
            .fail_on_skipped()
            .run_and_exit(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../specs/rust/domain/tournaments/orders.feature"
            )),
    );
}
