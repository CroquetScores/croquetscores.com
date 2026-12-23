//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: what is
//! read back.

use std::collections::HashMap;

use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use cucumber::{given, then, when};

use crate::held_tournaments::{HeldTournaments, quoted};

use super::THE_TEST;

/// Reads back the games, players and byes of `competition` of `tournament` the read model keeps.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the scenario's database
/// cannot be made or reached, or reading the games fails.
#[when(regex = r#"^the (?:games|players|byes) of "([^"]*)" of "([^"]*)" are read back$"#)]
pub(super) async fn read_back(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    world.games_read_back(&competition, &tournament).await;
}

/// Reads back the games of the test of `tournament` the read model keeps.
///
/// # Panics
///
/// Where no test was made in `tournament`, or the scenario's database cannot be made or reached, or
/// reading the games fails.
#[when(expr = "the games of the test of {string} are read back")]
async fn test_read_back(world: &mut HeldTournaments, tournament: String) {
    world.games_read_back(THE_TEST, &tournament).await;
}

/// As the read models answer where the tournament's has not been made again: the games, and nobody
/// they name.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the scenario's database
/// cannot be made or reached, or reading the games fails.
#[when(expr = "the games of {string} of {string} are read back without who played them")]
async fn read_back_without_who(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    world.games_read_back(&competition, &tournament).await;
    world.games.who = Some(HashMap::new());
}

/// Every event of the competition's own stream, from its first, as rebuilding would give them.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or it has no events; or
/// where they cannot be projected, as `HeldTournaments::project` says.
#[when(expr = "the events of the competition {string} of {string} are projected again")]
pub(super) async fn projected_again(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    let id = world.the_competition_id(&competition, &tournament);
    let (stream, events) = world
        .games
        .streams
        .iter()
        .find(|(each, _)| each == id.value())
        .cloned()
        .expect("The competition has no events.");
    world.project(stream, 1, events).await;
}

/// Checks the games kept are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other games are kept, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the games kept are (.+)$")]
fn the_games_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .games
        .iter()
        .map(|each| world.label_of(&each.id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks no games are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or a game is kept.
#[then(expr = "no games are kept")]
fn no_games_are_kept(world: &mut HeldTournaments) {
    assert_eq!(world.kept().games, Vec::new());
}

/// Checks the game known as `label` is kept as won by `player`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as won
/// by somebody else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as won by {string}")]
fn kept_as_won_by(world: &mut HeldTournaments, label: String, player: String) {
    assert_eq!(world.name_of(&world.game_kept(&label).winner), player);
}

/// Checks the game known as `label` is kept as lost by `player`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as lost
/// by somebody else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as lost by {string}")]
fn kept_as_lost_by(world: &mut HeldTournaments, label: String, player: String) {
    assert_eq!(world.name_of(&world.game_kept(&label).loser), player);
}

/// Checks the game known as `label` is kept with the scores `winner` and `loser`.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept with
/// other scores.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept with the scores {string} and {string}")]
fn kept_with_the_scores(world: &mut HeldTournaments, label: String, winner: String, loser: String) {
    let game = world.game_kept(&label);
    assert_eq!(
        (game.winner_score.as_str(), game.loser_score.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

/// Checks the game known as `label` is kept as drawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as drawn")]
fn kept_as_drawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).drawn);
}

/// Checks the game known as `label` is kept as not drawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not drawn")]
fn kept_as_not_drawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).drawn);
}

/// Checks the game known as `label` is kept as archived.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as archived")]
fn kept_as_archived(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).archived);
}

/// Checks the game known as `label` is kept as not archived.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not archived")]
fn kept_as_not_archived(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).archived);
}

/// Checks the game known as `label` is kept as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as not
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as withdrawn")]
fn kept_as_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_kept(&label).withdrawn);
}

/// Checks the game known as `label` is kept as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or no game known as `label` is kept, or it is kept as
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is kept as not withdrawn")]
fn kept_as_not_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_kept(&label).withdrawn);
}

/// Checks telling the games read back is refused, for naming a player the competition lacks.
///
/// # Panics
///
/// Where nothing has been read back yet, or the games were told, or telling them was refused for
/// something else.
#[then(expr = "telling them is refused")]
fn telling_is_refused(world: &mut HeldTournaments) {
    let refused = world.told().expect_err("They were told.");
    assert!(refused.contains("names a player it lacks"), "{refused}");
}

/// Checks the game known as `label` is told as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, the games cannot be told, or the game known as `label` is
/// not told, or is told as not withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is told as withdrawn")]
fn told_as_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(world.game_told(&label).withdrawn);
}

/// Checks the game known as `label` is told as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, the games cannot be told, or the game known as `label` is
/// not told, or is told as withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the game {string} is told as not withdrawn")]
fn told_as_not_withdrawn(world: &mut HeldTournaments, label: String) {
    assert!(!world.game_told(&label).withdrawn);
}

/// Checks the players kept are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other players are kept, or in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players kept are (.+)$")]
fn the_players_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .entries
        .iter()
        .map(|each| world.name_of(&each.id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks the player `player` is kept as withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or the entry of `player` is not kept, or is kept as not
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is kept as withdrawn")]
fn player_kept_as_withdrawn(world: &mut HeldTournaments, player: String) {
    assert!(world.entry_kept(&player).withdrawn);
}

/// Checks the player `player` is kept as not withdrawn.
///
/// # Panics
///
/// Where nothing has been read back yet, or the entry of `player` is not kept, or is kept as
/// withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is kept as not withdrawn")]
fn player_kept_as_not_withdrawn(world: &mut HeldTournaments, player: String) {
    assert!(!world.entry_kept(&player).withdrawn);
}

/// Has the player `player` in `competition` of `tournament` carry forward `wins` match wins.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`, either cannot be read from what
/// it recorded, the competition refuses the change, or the read models do not take what it records.
/// Otherwise never in practice: only where `Competition::change_carry_forward` does, and it says
/// why it does not.
#[given(expr = "the player {string} in {string} of {string} carries forward {int} match wins")]
async fn carries_forward(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    wins: u32,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let counts = CarryForwardCounts {
                match_wins: Some(f64::from(wins)),
                ..CarryForwardCounts::default()
            };
            each.change_carry_forward(&id, counts, with.told, with.by, with.at)
        })
        .await;
}

/// Has the player `player` in `competition` of `tournament` carry forward `net_sf` net SF%.
///
/// # Panics
///
/// As the step that carries forward match wins does.
#[given(expr = "the player {string} in {string} of {string} carries forward {int} net SF%")]
async fn carries_forward_net_sf(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    net_sf: i32,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let counts = CarryForwardCounts {
                net_sf: Some(f64::from(net_sf)),
                ..CarryForwardCounts::default()
            };
            each.change_carry_forward(&id, counts, with.told, with.by, with.at)
        })
        .await;
}

/// Checks what the player `player` is kept as carrying forward in the count called `count`: the
/// number `carried`, or nothing where it is "no".
///
/// # Panics
///
/// Where nothing has been read back yet, the entry of `player` is not kept, or another number is
/// kept, or a number where nothing is wanted or nothing where one is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" is kept carrying forward (-?\d+|no) (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
fn kept_carrying_forward(
    world: &mut HeldTournaments,
    player: String,
    carried: String,
    count: String,
) {
    let kept = world.entry_kept(&player).carried;
    let held = match count.as_str() {
        "match wins" => kept.match_wins,
        "match losses" => kept.match_losses,
        "game wins" => kept.game_wins,
        "game losses" => kept.game_losses,
        "hoops for" => kept.hoops_for,
        "hoops against" => kept.hoops_against,
        "net SF%" => kept.net_sf,
        other => panic!("{other} is not a count a carry forward has"),
    };
    let wanted = (carried != "no").then(|| carried.parse::<i64>().expect("a whole number"));
    assert_eq!(held, wanted);
}

/// Checks the players kept as withdrawn are those `said` names, in that order.
///
/// # Panics
///
/// Where nothing has been read back yet, or other players are kept as withdrawn, or in another
/// order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the players withdrawn kept are (.+)$")]
fn the_players_withdrawn_kept_are(world: &mut HeldTournaments, said: String) {
    let kept: Vec<String> = world
        .kept()
        .withdrawals
        .iter()
        .map(|id| world.name_of(id))
        .collect();
    assert_eq!(kept, quoted(&said));
}

/// Checks how many byes are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or some other number than `count` are kept.
#[then(regex = r"^(\d+) byes? (?:is|are) kept$")]
fn so_many_byes_kept(world: &mut HeldTournaments, count: usize) {
    assert_eq!(world.kept().byes.len(), count);
}

/// Checks no byes are kept.
///
/// # Panics
///
/// Where nothing has been read back yet, or a bye is kept.
#[then(expr = "no byes are kept")]
fn no_byes_are_kept(world: &mut HeldTournaments) {
    assert_eq!(world.kept().byes, Vec::<i64>::new());
}

/// Checks one bye is kept, before the player `player` of `competition` of `tournament`.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`; where nothing has been read
/// back yet, or their entry is not kept; or where some other number of byes than one is kept, or
/// the bye is kept after them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "1 bye is kept before the player {string} of {string} of {string}")]
fn bye_kept_before(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    let kept = world.kept();
    let entry = kept
        .entries
        .iter()
        .find(|each| each.id == id.value())
        .unwrap_or_else(|| panic!("{player} is not kept."));
    assert_eq!(kept.byes.len(), 1);
    assert!(kept.byes[0] < entry.order);
}
