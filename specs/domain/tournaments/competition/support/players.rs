//! The steps of `competition.steps.rs` about a competition's players: entering, withdrawing,
//! moving and removing them and giving them a carry forward, and what the competition holds of
//! them after.

use std::str::FromStr;

use croquetscores_domain::events::{CompetitionPlayerMoved, Event, Number};
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use croquetscores_domain::tournaments::competition::{Competition, CompetitionPlayerId};
use cucumber::{given, then, when};
use serde_json::json;

use super::{
    Competitions, count_named, counts_of, direction_named, place_named, player_named, player_of,
};

/// The competition player's id written `written`, as a step that names a player by their id gives
/// it.
///
/// # Panics
///
/// Where `written` is not a competition player's id.
fn written_player_id(written: &str) -> CompetitionPlayerId {
    CompetitionPlayerId::from_str(written).expect("a competition player id")
}

#[given(regex = r#"^the tournament player "([^"]*)" has the order (\d+)$"#)]
fn the_tournament_player_has_the_order(world: &mut Competitions, name: String, order: i64) {
    world.name_tournament_player(&name);
    world.tournament_orders.insert(name, order);
}

/// Enters the tournament player called `name` in the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to enter them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the tournament player "([^"]*)" was entered in it$"#)]
fn the_tournament_player_was_entered_in_it(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let order = world.tournament_order_of(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.happened(|competition, by, at| {
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Asks the competition to enter the tournament player called `name`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the tournament player "([^"]*)" is entered$"#)]
fn the_tournament_player_is_entered(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let order = world.tournament_order_of(&name);
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.ask(|competition, by, at| {
        competition.enter_player(&competition_player, &id, order, &told, by, at)
    });
}

/// Asks the competition to enter the tournament player called `name` in the place named `place`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the tournament player "([^"]*)" is entered in the (first|second|third|fourth|fifth) place$"#
)]
fn the_tournament_player_is_entered_in_the_place(
    world: &mut Competitions,
    name: String,
    place: String,
) {
    let id = world.name_tournament_player(&name);
    let place = i64::from(place_named(&place)) + 1;
    let competition_player = CompetitionPlayerId::mint();
    let told = world.told();
    world.ask(|competition, by, at| {
        competition.enter_player_in_place(&competition_player, &id, place, &told, by, at)
    });
}

/// Withdraws the player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to withdraw them or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the player "([^"]*)" withdrew from it$"#)]
#[given(regex = r#"^the drawn player "([^"]*)" has withdrawn$"#)]
fn the_player_withdrew_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Asks the competition to withdraw the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" (?:is withdrawn|withdraws)$"#)]
fn the_player_is_withdrawn(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Asks the competition to withdraw the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is withdrawn by their id$"#)]
fn the_player_is_withdrawn_by_their_id(world: &mut Competitions, written: String) {
    let id = written_player_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.withdraw_player(&id, &told, by, at));
}

/// Reverses the withdrawal of the player called `name`, as the competition's history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to reverse their withdrawal or cannot be rebuilt, as `Competitions::happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the withdrawal of the player "([^"]*)" was reversed$"#)]
fn the_withdrawal_was_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed$"#)]
fn the_withdrawal_is_reversed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Asks the competition to reverse the withdrawal of the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the withdrawal of the player "([^"]*)" is reversed by their id$"#)]
fn the_withdrawal_is_reversed_by_their_id(world: &mut Competitions, written: String) {
    let id = written_player_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.reverse_withdrawal(&id, &told, by, at));
}

/// Records the player called `name` as moved to the order `order`, as the competition's history,
/// whether or not the competition would move them there.
///
/// # Panics
///
/// Where the competition is not a test and either cannot be rebuilt, as `Competitions::rebuilt`
/// says, or has no player of the tournament player called `name`; or where the scenario's moment
/// cannot be a date, as `Competitions::at` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the player "([^"]*)" was moved to the order (\d+)$"#)]
fn the_player_was_moved_to_the_order(world: &mut Competitions, name: String, order: i64) {
    let id = world.competition_player_id(&name);
    world
        .stream
        .push(Event::CompetitionPlayerMoved(CompetitionPlayerMoved {
            created_by: world.by().to_string(),
            occurred_at: world.at().to_iso_string(),
            player_id: id.to_string(),
            order: Number::from(order),
        }));
}

/// Asks the competition to move the player called `name` up or down.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is moved (up|down)$"#)]
fn the_player_is_moved(world: &mut Competitions, name: String, direction: String) {
    let id = world.competition_player_id(&name);
    let direction = direction_named(&direction);
    let told = world.told();
    world.ask(|competition, by, at| competition.move_player(&id, direction, &told, by, at));
}

/// Asks the competition to put the player called `name` in the place named `place`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#)]
fn the_player_is_put_in_the_place(world: &mut Competitions, name: String, place: String) {
    let id = world.competition_player_id(&name);
    let place = i64::from(place_named(&place)) + 1;
    let told = world.told();
    world.ask(|competition, by, at| competition.place_player(&id, place, &told, by, at));
}

/// Asks the competition to move the player whose id is written `written` up or down.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is moved (up|down) by their id$"#)]
fn the_player_is_moved_by_their_id(world: &mut Competitions, written: String, direction: String) {
    let id = written_player_id(&written);
    let direction = direction_named(&direction);
    let told = world.told();
    world.ask(|competition, by, at| competition.move_player(&id, direction, &told, by, at));
}

/// Spaces out the competition's players, as its history.
///
/// # Panics
///
/// Where the competition refuses to space them out or cannot be rebuilt, as
/// `Competitions::happened` says.
#[given(regex = r"^the players were spaced out$")]
fn the_players_were_spaced_out(world: &mut Competitions) {
    world.happened(Competition::space_out);
}

/// Removes the player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to remove them or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the player "([^"]*)" was removed from it$"#)]
fn the_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Asks the competition to remove the player called `name`.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is removed$"#)]
fn the_player_is_removed(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Asks the competition to remove the player whose id is written `written`.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is removed by their id$"#)]
fn the_player_is_removed_by_their_id(world: &mut Competitions, written: String) {
    let id = written_player_id(&written);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_player(&id, &told, by, at));
}

/// Removes the archived tournament player called `name` from the competition, as its history.
///
/// # Panics
///
/// Where the competition refuses to remove them or cannot be rebuilt, as `Competitions::happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the archived tournament player "([^"]*)" was removed from it$"#)]
fn the_archived_tournament_player_was_removed_from_it(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    world.happened(|competition, by, at| competition.remove_archived_player(&id, &told, by, at));
}

/// Asks the competition to remove the archived tournament player called `name`.
///
/// # Panics
///
/// Where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the archived tournament player "([^"]*)" is removed$"#)]
fn the_archived_tournament_player_is_removed(world: &mut Competitions, name: String) {
    let id = world.name_tournament_player(&name);
    let told = world.told();
    world.ask(|competition, by, at| competition.remove_archived_player(&id, &told, by, at));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^the carry forward is to have (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"
)]
fn the_carry_forward_is_to_have(world: &mut Competitions, name: String, number: f64) {
    world.counts = counts_of(&name, number);
}

#[given("the carry forward is to have no counts")]
fn the_carry_forward_is_to_have_no_counts(world: &mut Competitions) {
    world.counts = CarryForwardCounts::default();
}

/// Gives the player called `name` a carry forward of `number` in the count named `count`, as the
/// competition's history.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where it refuses to give it to them or cannot be rebuilt, as `Competitions::happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the player "([^"]*)" was given a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"#
)]
fn the_player_was_given_a_carry_forward(
    world: &mut Competitions,
    name: String,
    count: String,
    number: f64,
) {
    let id = world.competition_player_id(&name);
    let counts = counts_of(&count, number);
    let told = world.told();
    world.happened(|competition, by, at| {
        competition.change_carry_forward(&id, counts, &told, by, at)
    });
}

/// Gives the player called `name` a carry forward of `number` hoops for, as the competition's
/// history, by an event kept before net SF% was carried forward, which says nothing of it. No
/// request to the competition records one of these, so it is read as it was kept.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the event cannot be read back.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the player "([^"]*)" was given a carry forward of hoops for of (\d+), kept before net SF% was carried forward$"#
)]
fn the_player_was_given_a_carry_forward_kept_before_net_sf(
    world: &mut Competitions,
    name: String,
    number: u64,
) {
    let id = world.competition_player_id(&name);
    let data = json!({
        "createdBy": world.by().to_string(),
        "occurredAt": world.at().to_iso_string(),
        "playerId": id.to_string(),
        "hoopsFor": number,
    });
    let event = Event::from_stored("competition-player-carry-forward-changed", &data)
        .expect("a carry forward as it was kept");
    world.stream.push(event);
}

/// Asks the competition to give the player called `name` the carry forward the scenario gave.
///
/// # Panics
///
/// Where the competition is not a test and has no player of the tournament player called `name`, or
/// where the competition cannot be rebuilt, as `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is given the carry forward$"#)]
fn the_player_is_given_the_carry_forward(world: &mut Competitions, name: String) {
    let id = world.competition_player_id(&name);
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

/// Asks the competition to give the player whose id is written `written` the carry forward the
/// scenario gave.
///
/// # Panics
///
/// Where `written` is not a competition player's id, or the competition cannot be rebuilt, as
/// `Competitions::ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the player "([^"]*)" is given the carry forward by their id$"#)]
fn the_player_is_given_the_carry_forward_by_their_id(world: &mut Competitions, written: String) {
    let id = written_player_id(&written);
    let counts = world.counts;
    let told = world.told();
    world.ask(|competition, by, at| competition.change_carry_forward(&id, counts, &told, by, at));
}

/// Checks that the competition has a player of the tournament player called `name`.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, the scenario has
/// not rebuilt or asked the competition, or the competition has no player of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition has the tournament player "([^"]*)"$"#)]
fn the_competition_has_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_some(),
        "no player {name}"
    );
}

/// Checks that the competition has no player of the tournament player called `name`.
///
/// # Panics
///
/// Where `name` is neither an id nor a tournament player the scenario has named, the scenario has
/// not rebuilt or asked the competition, or the competition has a player of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition does not have the tournament player "([^"]*)"$"#)]
fn the_competition_does_not_have_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.tournament_player_called(&name);
    assert!(
        player_of(world.competition(), &tournament_player).is_none(),
        "a player {name}"
    );
}

/// Checks that the competition's player called `name` has the order `order`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player has another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's player "([^"]*)" has the order (\d+)$"#)]
fn the_competitions_player_has_the_order(world: &mut Competitions, name: String, order: i64) {
    assert_eq!(
        player_named(world.competition(), world, &name).order(),
        order
    );
}

/// The players and byes in the order they are in, a bye being the player who is nobody.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has no player or bye in the
/// place named `place`; or where the one there is not as `what` says, or `what` names neither an id
/// nor a tournament player the scenario has named; or where the domain panics on listing the
/// players and byes, which `Competition::all_players` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's (first|second|third|fourth|fifth) player is (a bye|"[^"]*")$"#
)]
fn the_competitions_player_in_place_is(world: &mut Competitions, place: String, what: String) {
    let all = world.competition().all_players();
    let player = all
        .get(usize::from(place_named(&place)))
        .unwrap_or_else(|| panic!("the competition has no {place} player"));
    if what == "a bye" {
        assert!(player.is_bye(), "the {place} player is not a bye");
    } else {
        assert_eq!(
            player.tournament_player(),
            &world.tournament_player_called(what.trim_matches('"'))
        );
    }
}

/// Checks that the competition has `count` players.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or it has another number of
/// players.
#[then(regex = r"^the competition has (\d+) players?$")]
fn the_competition_has_players(world: &mut Competitions, count: usize) {
    assert_eq!(world.competition().players().len(), count);
}

/// Checks whether the competition's player called `name` has withdrawn, as `state` says.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where whether they have withdrawn is not as `state`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's player "([^"]*)" (has withdrawn|has not withdrawn)$"#)]
fn the_competitions_player_withdrawn(world: &mut Competitions, name: String, state: String) {
    let withdrawn = player_named(world.competition(), world, &name).withdrawn();
    assert_eq!(withdrawn, state == "has withdrawn");
}

/// Checks that the competition's player called `name` carries nothing forward.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries something forward.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the competition's player "([^"]*)" carries nothing forward$"#)]
fn the_competitions_player_carries_nothing_forward(world: &mut Competitions, name: String) {
    let player = player_named(world.competition(), world, &name);
    assert!(!player.carry_forward().carries_anything());
}

/// Checks that the competition's player called `name` carries forward nothing in the count named
/// `count`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries something forward in that
/// count.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's player "([^"]*)" carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
fn the_competitions_player_carries_nothing_in(
    world: &mut Competitions,
    name: String,
    count: String,
) {
    let player = player_named(world.competition(), world, &name);
    assert_eq!(player.carry_forward().of(count_named(&count)), None);
}

/// Checks that the competition's player called `name` carries forward `number` in the count named
/// `count`.
///
/// # Panics
///
/// Where the scenario has not rebuilt or asked the competition, or the competition has no player
/// called `name`, as `player_named` says; or where the player carries forward another number in
/// that count, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's player "([^"]*)" carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+)$"#
)]
fn the_competitions_player_carries_forward(
    world: &mut Competitions,
    name: String,
    count: String,
    number: i64,
) {
    let player = player_named(world.competition(), world, &name);
    assert_eq!(player.carry_forward().of(count_named(&count)), Some(number));
}
