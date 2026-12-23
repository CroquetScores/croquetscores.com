//! The world and steps of the world rankings' players, in
//! `support/world_rankings/world_ranking_players.rs`: two keepings at once.

use cucumber::{given, then, when};
use std::sync::Arc;
use tokio::sync::{Barrier, oneshot};

use super::{Open, Players, keep_within, player, sport_called, with_a_country};

/// Each in a transaction of its own, both underway before either keeps anything, so that they are
/// at once rather than one after the other.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; or where the scenario's database cannot be made or
/// reached.
#[when(
    regex = r#"^the (association croquet|golf croquet) players (\d+) called "([^"]*)" and (\d+) called "([^"]*)" are given at once$"#
)]
async fn given_at_once(
    world: &mut Players,
    sport: String,
    one_number: i32,
    one_name: String,
    other_number: i32,
    other_name: String,
) {
    let sport = sport_called(&sport);
    let at = world.at();
    let standing = world.standing().await;
    let meeting = Arc::new(Barrier::new(2));
    let keeping = |number: i32, name: String| {
        let store = Arc::clone(&standing.store);
        let meeting = Arc::clone(&meeting);
        let unit_of_work = Arc::clone(&standing.unit_of_work);
        async move {
            let players = with_a_country(sport, vec![player(number, &name, None)]);
            unit_of_work
                .in_transaction(|| async move {
                    meeting.wait().await;
                    keep_within(&store, sport, &players, at).await
                })
                .await
        }
    };
    let (one, other) = tokio::join!(
        keeping(one_number, one_name),
        keeping(other_number, other_name)
    );
    world.refusals = [one, other]
        .into_iter()
        .filter_map(Result::err)
        .map(|refused| refused.to_string())
        .collect();
}

/// Checks neither of the keepings made at once was refused.
///
/// # Panics
///
/// Where either was.
#[then(expr = "neither keeping was refused")]
fn neither_was_refused(world: &mut Players) {
    assert_eq!(world.refusals, Vec::<String>::new());
}

/// Kept in a transaction left open until the scenario is over, so that what is read meanwhile is
/// read while it is under way. Let go of before the database is dropped, since the transaction
/// holds a connection of its pool.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where the scenario named no moment and the
/// system's clock cannot be read as one; where the scenario's database cannot be made or reached;
/// or where the keeping is refused, or ends, before it is under way.
#[given(
    regex = r#"^the (association croquet|golf croquet) player (\d+) called "([^"]*)" is being given$"#
)]
async fn is_being_given(world: &mut Players, sport: String, number: i32, name: String) {
    let sport = sport_called(&sport);
    let at = world.at();
    let standing = world.standing().await;
    let (let_go, over) = oneshot::channel::<()>();
    let (underway, keeping) = oneshot::channel::<()>();
    let store = Arc::clone(&standing.store);
    let unit_of_work = Arc::clone(&standing.unit_of_work);
    let players = with_a_country(sport, vec![player(number, &name, None)]);
    let transaction = tokio::spawn(async move {
        unit_of_work
            .in_transaction(|| async move {
                keep_within(&store, sport, &players, at).await?;
                let _ = underway.send(());
                let _ = over.await;
                Ok(())
            })
            .await
    });
    keeping.await.expect("The keeping is under way.");
    world.open.push(Open {
        let_go,
        transaction,
    });
}

/// Reads the names of `sport`'s players on a connection of its own.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; or where the scenario's database cannot be
/// made or reached, or the table cannot be read.
#[when(regex = r"^the (association croquet|golf croquet) players are read on another connection$")]
async fn read_on_another_connection(world: &mut Players, sport: String) {
    let sport = sport_called(&sport);
    let names = world.names_kept(sport).await;
    world.read_elsewhere = Some((sport, names));
}

/// Checks `name` was among `sport`'s players read on another connection.
///
/// # Panics
///
/// Where there is no world ranking list for `sport`; where nothing was read, or what was read was
/// of another sport's players; or where `name` was not among them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^"([^"]*)" is among the (association croquet|golf croquet) players read$"#)]
fn is_among_those_read(world: &mut Players, name: String, sport: String) {
    let (read_of, names) = world.read_elsewhere.as_ref().expect("Nothing was read.");
    assert_eq!(*read_of, sport_called(&sport));
    assert!(names.contains(&name), "Read {names:?}.");
}
