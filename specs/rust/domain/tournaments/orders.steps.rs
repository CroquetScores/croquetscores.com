// The steps of orders.feature, carried out against rust/crates/domain/src/tournaments/orders.rs.
// Not a harness of cargo's: cucumber reads the feature and calls these, and
// there are no tests besides (AI.md section 1).
use croquetscores_domain::tournaments::orders::{
    Direction, ORDER_STEP, OrderError, check_order, order_after, order_past,
};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Orderings {
    listed: Vec<i64>,
    given: Option<i64>,
    asked: bool,
    checked: Option<Result<i64, OrderError>>,
}

#[when(expr = "the order {string} is checked")]
fn the_order_is_checked(world: &mut Orderings, text: String) {
    let order: f64 = text
        .parse()
        .unwrap_or_else(|failure| panic!("{text} is not a number: {failure}"));
    world.checked = Some(check_order(order));
}

#[then(expr = "the order is refused for breaking {string}")]
fn the_order_is_refused_for_breaking(world: &mut Orderings, code: String) {
    match world.checked.as_ref().expect("no order was checked") {
        Ok(order) => panic!("the order was kept, as {order}"),
        Err(refusal) => assert_eq!(refusal.code(), code),
    }
}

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

#[when("something is put last")]
fn something_is_put_last(world: &mut Orderings) {
    world.asked = true;
    world.given = Some(order_after(world.listed.iter().copied()));
}

#[when(expr = "the one at place {int} is moved {word}")]
fn the_one_at_place_is_moved(world: &mut Orderings, place: usize, direction: String) {
    let direction = match direction.as_str() {
        "up" => Direction::Up,
        "down" => Direction::Down,
        other => panic!("{other} is not a direction"),
    };
    world.asked = true;
    world.given = order_past(&world.listed, place, direction);
}

#[then(expr = "it is given {int}")]
fn it_is_given(world: &mut Orderings, order: i64) {
    assert_eq!(world.given, Some(order));
}

#[then("what it is given is not an order")]
fn what_it_is_given_is_not_an_order(world: &mut Orderings) {
    let given = world.given.expect("nothing was given");
    // Said as a number that may not be whole, as it is checked when it arrives.
    #[allow(clippy::cast_precision_loss)] // as it is on the old site: a rounded float
    let checked = check_order(given as f64);
    assert_eq!(checked, Err(OrderError::NotWhole), "{given} is an order");
}

#[then("there is no room for it")]
fn there_is_no_room_for_it(world: &mut Orderings) {
    assert!(world.asked, "nothing has been asked for");
    assert_eq!(world.given, None);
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
