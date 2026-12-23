//! The steps of the tournament's features about its teams, in `support/teams.rs`: what the
//! tournament recorded, and what the teams are as it kept them.

use croquetscores_domain::events::{Event, Number};
use croquetscores_domain::tournaments::team::TeamId;
use cucumber::{given, then};

use super::{Tournaments, first_recorded_is};

/// Checks that the first thing the tournament recorded is a player in a team being updated, in the
/// kind of update that can say no account caused it, and that it says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[then("the first thing it recorded is a player in a team being updated, caused by no account")]
fn the_first_thing_it_recorded_is_a_team_player_updated_by_nobody(world: &mut Tournaments) {
    first_recorded_is(
        world,
        |event| matches!(event, Event::TeamPlayerUpdatedV2(updated) if updated.created_by.is_none()),
    );
}

/// Checks that the first thing the tournament recorded is a player in a team being updated, and
/// that it says the account `account` caused it.
///
/// # Panics
///
/// Where the scenario has no tournament, or it recorded nothing, or something else first.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the first thing it recorded is a player in a team being updated, caused by the account {string}"
)]
fn the_first_thing_it_recorded_is_a_team_player_updated_by(
    world: &mut Tournaments,
    account: String,
) {
    first_recorded_is(world, |event| {
        matches!(event, Event::TeamPlayerUpdatedV2(updated)
            if updated.created_by.as_deref() == Some(account.as_str()))
    });
}

/// Checks that the second thing the tournament recorded is a team being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a team being moved.
#[then("the second thing it recorded is a team being moved")]
fn the_second_thing_it_recorded_is_a_team_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamMoved(_))),
        "{recorded:?}"
    );
}

/// Checks that the second thing the tournament recorded is a player in a team being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a player in a team
/// being moved.
#[then("the second thing it recorded is a player in a team being moved")]
fn the_second_thing_it_recorded_is_a_team_player_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::TeamPlayerMoved(_))),
        "{recorded:?}"
    );
}

/// A number as it is written in what is kept: a whole one as a whole number, and any other as it
/// is.
///
/// # Panics
///
/// Where `written` is not a number, or is not a finite one.
fn kept_number(written: &str) -> Number {
    let value: f64 = written
        .parse()
        .unwrap_or_else(|_| panic!("{written} is no number"));
    if value.fract() == 0.0 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a kept order or number is a small whole number here, which an i64 holds exactly"
        )]
        Number::from(value as i64)
    } else {
        Number::from_f64(value).expect("a number")
    }
}

/// What was kept of a team, written over after the fact.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or its last event has no `thing` of a team to write over; or
/// where an order is not a number, as `kept_number` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the last thing kept has the team (short name|name|id|flag|slug|order|moment) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamAdded(event), "id") => event.team_id = kept,
        (Event::TeamAdded(event), "name") => event.name = kept,
        (Event::TeamAdded(event), "short name") => event.short_name = kept,
        (Event::TeamAdded(event), "flag") => event.flag = Some(kept),
        (Event::TeamAdded(event), "slug") => event.slug = kept,
        (Event::TeamAdded(event), "order") => event.order = number(),
        (Event::TeamAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamUpdated(event), "id") => event.team_id = kept,
        (Event::TeamUpdated(event), "name") => event.name = kept,
        (Event::TeamUpdated(event), "short name") => event.short_name = kept,
        (Event::TeamUpdated(event), "flag") => event.flag = Some(kept),
        (Event::TeamUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamArchived(event), "order") => event.order = number(),
        (Event::TeamArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamRestored(event), "moment") => event.occurred_at = kept,
        (Event::TeamMoved(event), "order") => event.order = number(),
        (Event::TeamMoved(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// What was kept of a team player, written over after the fact.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or its last event has no `thing` of a team player to write over;
/// or where an order is not a number, as `kept_number` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the last thing kept has the team player (id|name|slug|order|moment|world ranking name) "([^"]*)"$"#
)]
fn the_last_thing_kept_has_the_team_player(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || kept_number(&kept);
    match (last, thing.as_str()) {
        (Event::TeamPlayerAdded(event), "id") => event.player_id = kept,
        (Event::TeamPlayerAdded(event), "name") => event.name = kept,
        (Event::TeamPlayerAdded(event), "slug") => event.slug = kept,
        (Event::TeamPlayerAdded(event), "order") => event.order = number(),
        (Event::TeamPlayerAdded(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerAdded(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerUpdated(event), "name") => event.name = kept,
        (Event::TeamPlayerUpdatedV2(event), "name") => event.name = kept,
        (Event::TeamPlayerUpdated(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerUpdatedV2(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerUpdated(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerUpdatedV2(event), "world ranking name") => {
            event.world_ranking_name = Some(kept);
        }
        (Event::TeamPlayerArchived(event), "order") => event.order = number(),
        (Event::TeamPlayerArchived(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerMoved(event), "order") => event.order = number(),
        (Event::TeamPlayerMoved(event), "moment") => event.occurred_at = kept,
        (Event::TeamPlayerRestored(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} of a team player to say of {other:?}"),
    }
    world.kept = Some(stream);
}

// What was kept of a team the tournament does not have, or of a player whose team it does not
// have, as nothing asked would have kept it.
/// Writes the last thing kept over to be of a team the tournament does not have.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// where the stream holds nothing, or the last thing kept is not of a team; or where it is the
/// teams being spaced out and names no team.
#[given("the last thing kept is of a team the tournament does not have")]
fn the_last_thing_kept_is_of_a_team_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamUpdated(event) => event.team_id = nobody,
        Event::TeamArchived(event) => event.team_id = nobody,
        Event::TeamRestored(event) => event.team_id = nobody,
        Event::TeamMoved(event) => event.team_id = nobody,
        Event::TeamsSpacedOut(event) => event.team_ids[0] = nobody,
        other => panic!("not what is kept of a team: {other:?}"),
    }
    world.kept = Some(stream);
}

/// Writes the last thing kept over to be of a player whose team the tournament does not have.
///
/// # Panics
///
/// Where the scenario began no stream or its stream cannot be made, as `Tournaments::stream` says;
/// or where the stream holds nothing, or the last thing kept is not of a team player.
#[given("the last thing kept is of a team player the team does not have")]
fn the_last_thing_kept_is_of_a_team_player_the_team_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = TeamId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::TeamPlayerUpdated(event) => event.team_id = nobody,
        Event::TeamPlayerUpdatedV2(event) => event.team_id = nobody,
        Event::TeamPlayerArchived(event) => event.team_id = nobody,
        Event::TeamPlayerRestored(event) => event.team_id = nobody,
        Event::TeamPlayerMoved(event) => event.team_id = nobody,
        Event::TeamPlayersSpacedOut(event) => event.team_id = nobody,
        Event::TeamPlayerAdded(event) => event.team_id = nobody,
        other => panic!("not what is kept of a team player: {other:?}"),
    }
    world.kept = Some(stream);
}
