//! The steps of `competition.steps.rs` about a player in a competition made on their own, as the
//! player's feature has them, outside any competition: making them, changing them, comparing two,
//! and finding the order after a list of them.

use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForward;
use croquetscores_domain::tournaments::competition::{CompetitionPlayer, CompetitionPlayerId};
use croquetscores_domain::tournaments::orders::order_after;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use super::{Competitions, count_named, counts_of};

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the tournament player "([^"]*)"$"#)]
fn the_standalone_tournament_player(world: &mut Competitions, written: String) {
    world.tournament_player_now = Some(world.name_tournament_player(&written));
}

#[given("a player in a competition")]
fn a_player_in_a_competition(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
}

#[given("a player in a competition who has withdrawn")]
fn a_player_in_a_competition_who_has_withdrawn(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000).withdraw());
}

/// Makes a player in a competition on their own, carrying forward `number` in the count named
/// `count`.
///
/// # Panics
///
/// Where `number` is not a whole number from 0 up, which a carry forward refuses.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r"^a player in a competition who carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"
)]
fn a_player_in_a_competition_who_carries_forward(
    world: &mut Competitions,
    count: String,
    number: f64,
) {
    let carry_forward = CarryForward::new(counts_of(&count, number)).expect("a carry forward");
    world.player = Some(
        standalone_player(TournamentPlayerId::mint(), 10_000)
            .with_carry_forward(carry_forward)
            .expect("a player not withdrawn"),
    );
}

#[given("a player in a competition who has games")]
fn a_player_in_a_competition_who_has_games(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
    world.player_has_games = true;
}

#[given("a player in a competition who has no games")]
fn a_player_in_a_competition_who_has_no_games(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
    world.player_has_games = false;
}

#[given("the player has no games")]
fn the_player_has_no_games(world: &mut Competitions) {
    world.player_has_games = false;
}

/// Makes a player in a competition on their own, at the order `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r"^a player in a competition with the order (\d+)$")]
fn a_player_in_a_competition_with_the_order(world: &mut Competitions, order: i64) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), order));
}

/// Makes another player in the competition, with the first player's id, at the order `order`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or where `order` is less than 1, or more
/// than a player's order can hold exactly.
#[given(regex = r"^another player in the competition with the same id and the order (\d+)$")]
fn another_player_with_the_same_id(world: &mut Competitions, order: i64) {
    let id = world
        .player
        .as_ref()
        .expect("a player in the competition")
        .id()
        .clone();
    world.other_player = Some(
        CompetitionPlayer::new(id, TournamentPlayerId::mint(), as_requested(order))
            .expect("an order"),
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^a player in a competition for the tournament player "([^"]*)"$"#)]
fn a_player_in_a_competition_for_the_tournament_player(world: &mut Competitions, name: String) {
    let tournament_player = world.name_tournament_player(&name);
    world.player = Some(standalone_player(tournament_player, 10_000));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^another player in the competition for the tournament player "([^"]*)"$"#)]
fn another_player_in_the_competition_for_the_tournament_player(
    world: &mut Competitions,
    name: String,
) {
    let tournament_player = world.name_tournament_player(&name);
    world.other_player = Some(standalone_player(tournament_player, 10_000));
}

/// Has the players of a competition be a single player at the order `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r"^a competition with a player in the order (\d+)$")]
fn a_competition_with_a_player_in_the_order(world: &mut Competitions, order: i64) {
    world.players = vec![standalone_player(TournamentPlayerId::mint(), order)];
}

/// Adds a player at the order `order` to the players of a competition.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r"^a player in the order (\d+)$")]
fn a_player_in_the_order(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order));
}

/// Adds a player who has withdrawn, at the order `order`, to the players of a competition.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly, as
/// `standalone_player` says.
#[given(regex = r"^a player in the order (\d+) who has withdrawn$")]
fn a_player_in_the_order_who_has_withdrawn(world: &mut Competitions, order: i64) {
    world
        .players
        .push(standalone_player(TournamentPlayerId::mint(), order).withdraw());
}

// A player's order is handed to them as a request carries it, a float.
/// The order `order`, as a request carries it.
#[expect(
    clippy::cast_precision_loss,
    reason = "an order a scenario gives is far below 2^53, which a float holds exactly"
)]
fn as_requested(order: i64) -> f64 {
    order as f64
}

/// A player made on its own, of the tournament player `tournament_player`, at `order`.
///
/// # Panics
///
/// Where `order` is less than 1, or more than a player's order can hold exactly.
fn standalone_player(tournament_player: TournamentPlayerId, order: i64) -> CompetitionPlayer {
    CompetitionPlayer::new(
        CompetitionPlayerId::mint(),
        tournament_player,
        as_requested(order),
    )
    .expect("an order that is whole and from 1 up")
}

#[when("a player in a competition is made")]
fn a_player_in_a_competition_is_made(world: &mut Competitions) {
    world.player = Some(standalone_player(TournamentPlayerId::mint(), 10_000));
}

/// Makes a player in a competition on their own, for the tournament player the scenario named.
///
/// # Panics
///
/// Where the scenario has named no tournament player on their own.
#[when("a player in a competition is made for them")]
fn a_player_in_a_competition_is_made_for_them(world: &mut Competitions) {
    let tournament_player = world
        .tournament_player_now
        .clone()
        .expect("no tournament player is named");
    world.player = Some(standalone_player(tournament_player, 10_000));
}

// What refused an earlier attempt is forgotten when this one succeeds, so that a step that asks
// whether the last attempt was refused is not answered by one before it.
#[when(regex = r"^a player in a competition with the order (-?\d+(?:\.\d+)?) is made$")]
fn a_player_in_a_competition_with_the_order_is_made(world: &mut Competitions, order: f64) {
    match CompetitionPlayer::new(
        CompetitionPlayerId::mint(),
        TournamentPlayerId::mint(),
        order,
    ) {
        Ok(player) => {
            world.player = Some(player);
            world.refusal = None;
        }
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

/// Finds the order after every player.
///
/// # Panics
///
/// Never in practice: only where `order_after` does, and it says why it does not.
#[when("the order after every player is found")]
fn the_order_after_every_player_is_found(world: &mut Competitions) {
    world.order_found = Some(order_after(
        world.players.iter().map(CompetitionPlayer::order),
    ));
}

/// Withdraws the player made on their own, keeping them as they were before.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the player withdraws")]
fn the_standalone_player_withdraws(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player_before = Some(player.clone());
    world.player = Some(player.withdraw());
}

/// Gives the player made on their own the carry forward the scenario gave, keeping them as they
/// were before and what it was refused.
///
/// What refused an earlier attempt is forgotten when this one succeeds, so that a step that asks
/// whether the last attempt was refused is not answered by one before it.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the carry forward it gave has a count
/// that is not a whole number from 0 up, which a carry forward refuses.
#[when("the player is given the carry forward")]
fn the_standalone_player_is_given_the_carry_forward(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player_before = Some(player.clone());
    let carry_forward = CarryForward::new(world.counts).expect("a carry forward");
    match player.with_carry_forward(carry_forward) {
        Ok(changed) => {
            world.player = Some(changed);
            world.refusal = None;
        }
        Err(refusal) => world.refusal = Some(refusal.code().to_owned()),
    }
}

/// Reverses the withdrawal of the player made on their own.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the player's withdrawal is reversed")]
fn the_standalone_players_withdrawal_is_reversed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.player = Some(player.reverse_withdrawal());
}

/// Asks whether the player made on their own can be removed, keeping what it was refused.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the competition asks whether the player can be removed")]
fn the_competition_asks_whether_the_player_can_be_removed(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

/// Asks whether the player made on their own can be removed as archived, keeping what it was
/// refused.
///
/// # Panics
///
/// Where the scenario has made no player in a competition.
#[when("the competition asks whether the player can be removed as archived")]
fn the_competition_asks_whether_the_player_can_be_removed_as_archived(world: &mut Competitions) {
    let player = world.player.clone().expect("a player in a competition");
    world.refusal = player
        .ensure_removable_as_archived(world.player_has_games)
        .err()
        .map(|refusal| refusal.code().to_owned());
}

/// Compares the player made on their own with the other player made, by their ids.
///
/// # Panics
///
/// Where the scenario has not made both players.
#[when("the players in the competition are compared")]
fn the_players_in_the_competition_are_compared(world: &mut Competitions) {
    let player = world.player.as_ref().expect("a player in a competition");
    let other = world
        .other_player
        .as_ref()
        .expect("another player in the competition");
    world.same_player = Some(player.id() == other.id());
}

/// Checks that the order found is `order`.
///
/// # Panics
///
/// Where no order was found, or another one was.
#[then(regex = r"^the order found is (\d+)$")]
fn the_order_found_is(world: &mut Competitions, order: i64) {
    assert_eq!(world.order_found, Some(order));
}

/// Checks that the player made on their own is of the tournament player called `name`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or `name` is neither an id nor a
/// tournament player the scenario has named, or the player is of another tournament player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player in the competition is the tournament player "([^"]*)"$"#)]
fn the_player_in_the_competition_is_the_tournament_player(world: &mut Competitions, name: String) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(
        player.tournament_player(),
        &world.tournament_player_called(&name)
    );
}

/// Checks that the player made on their own has the order `order`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has another order.
#[then(regex = r"^the player's order in the competition is (\d+)$")]
fn the_players_order_in_the_competition_is(world: &mut Competitions, order: i64) {
    let player = world.player.as_ref().expect("a player in a competition");
    assert_eq!(player.order(), order);
}

/// Checks that the player made on their own has withdrawn.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has not withdrawn.
#[then("the player has withdrawn")]
fn the_player_has_withdrawn(world: &mut Competitions) {
    assert!(world.player.as_ref().expect("a player").withdrawn());
}

/// Checks that the player made on their own has not withdrawn.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player has withdrawn.
#[then("the player has not withdrawn")]
fn the_player_has_not_withdrawn(world: &mut Competitions) {
    assert!(!world.player.as_ref().expect("a player").withdrawn());
}

/// Checks that the player made on their own carries nothing forward.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries something forward.
#[then("the player carries nothing forward")]
fn the_player_carries_nothing_forward(world: &mut Competitions) {
    assert!(
        !world
            .player
            .as_ref()
            .expect("a player")
            .carry_forward()
            .carries_anything()
    );
}

/// Checks that the player made on their own carries forward `number` in the count named `count`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries forward another
/// number in that count, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the player carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+)$"
)]
fn the_player_carries_forward(world: &mut Competitions, count: String, number: i64) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), Some(number));
}

/// Checks that the player made on their own carries forward nothing in the count named `count`.
///
/// # Panics
///
/// Where the scenario has made no player in a competition, or the player carries something forward
/// in that count.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the player carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"
)]
fn the_player_carries_nothing_in(world: &mut Competitions, count: String) {
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.carry_forward().of(count_named(&count)), None);
}

/// Checks that the player made on their own has the id, tournament player and order they had before
/// they were changed.
///
/// # Panics
///
/// Where the scenario has made no player in a competition or changed none, or the player's id,
/// tournament player or order has changed.
#[then("the player is the same player in the competition they were")]
fn the_player_is_the_same_player_as_before(world: &mut Competitions) {
    let before = world.player_before.as_ref().expect("the player before");
    let player = world.player.as_ref().expect("a player");
    assert_eq!(player.id(), before.id());
    assert_eq!(player.tournament_player(), before.tournament_player());
    assert_eq!(player.order(), before.order());
}

/// Checks that the players compared are the same player.
///
/// # Panics
///
/// Where the players were not compared, or are different players.
#[then("they are the same player in the competition")]
fn they_are_the_same_player(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(true));
}

/// Checks that the players compared are different players.
///
/// # Panics
///
/// Where the players were not compared, or are the same player.
#[then("they are different players in the competition")]
fn they_are_different_players(world: &mut Competitions) {
    assert_eq!(world.same_player, Some(false));
}

/// Checks that the player made on their own has no games.
///
/// # Panics
///
/// Where the scenario said the player has games.
#[then("the player has no games")]
fn the_player_has_no_games_then(world: &mut Competitions) {
    assert!(!world.player_has_games);
}
