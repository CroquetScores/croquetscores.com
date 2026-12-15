//! The steps of `tournament_player.feature`, carried out against
//! `src/crates/domain/src/tournaments/tournament_player.rs`. Not a harness of cargo's: cucumber
//! reads the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayer, TournamentPlayerDetails, TournamentPlayerError, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::world_ranking_name::WorldRankingName;
use cucumber::{World, given, then, when};

#[path = "../support/made_or_refused.rs"]
mod made_or_refused;
#[path = "../support/unescape.rs"]
mod unescape;
use made_or_refused::{Called, MadeOrRefused};
use unescape::unescape;

const A_NAME: &str = "Sam Someone";
const AN_ORDER: f64 = 10_000.0;

/// The player made, as they were before a change, and what was refused, the other compared with,
/// and what the scenario says of the next player and of what the tournament knows.
#[derive(Debug, Default, World)]
struct Players {
    player: MadeOrRefused<TournamentPlayer, TournamentPlayerError>,
    other: Option<TournamentPlayer>,
    same: Option<bool>,
    /// Whether the tournament says the player has games.
    has_games: bool,
    // What the scenario says the next player is to be, where it says so one thing at a time.
    to_be: Said,
    to_be_in_the_order: Option<f64>,
}

impl Called for TournamentPlayer {
    const CALLED: &'static str = "player";
}

/// What a player is made of, where the scenario says something of it.
#[derive(Debug, Default)]
struct Said {
    name: Option<String>,
    representing: Option<String>,
    handicap: Option<String>,
    flag: Option<String>,
    world_ranking_name: Option<String>,
}

impl Said {
    fn details(&self) -> TournamentPlayerDetails<'_> {
        TournamentPlayerDetails {
            name: self.name.as_deref().unwrap_or(A_NAME),
            representing: self.representing.as_deref(),
            handicap: self.handicap.as_deref(),
            flag: self.flag.as_deref(),
            world_ranking_name: self.world_ranking_name.as_deref(),
            world_ranking_player_id: None,
        }
    }
}

/// Makes a player with the id `id` of what the scenario said, in the order `order`.
///
/// # Panics
///
/// Where the domain panics on making the player, which `TournamentPlayer::new` says never happens
/// in practice.
fn make(
    id: TournamentPlayerId,
    said: &Said,
    order: f64,
) -> Result<TournamentPlayer, TournamentPlayerError> {
    TournamentPlayer::new(
        id,
        &said.details(),
        Slug::from_str("a-player").expect("a slug"),
        order,
    )
}

/// What a player is made of where the scenario names them `name` and says nothing more.
///
/// # Panics
///
/// Where `name` has a backslash in it that a scenario cannot write, as `unescape` says.
fn named(name: &str) -> Said {
    Said {
        name: Some(unescape(name)),
        ..Said::default()
    }
}

/// What the player is, said again with what the scenario changes.
fn said_of(player: &TournamentPlayer) -> Said {
    Said {
        name: Some(player.name().to_string()),
        representing: player.representing().map(str::to_owned),
        handicap: player.handicap().map(str::to_owned),
        flag: player.flag().map(|flag| flag.name().to_owned()),
        world_ranking_name: player.world_ranking_name().map(ToString::to_string),
    }
}

/// Makes a player named `name`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string}")]
fn a_player_named(world: &mut Players, name: String) {
    world
        .player
        .keep(make(TournamentPlayerId::mint(), &named(&name), AN_ORDER).expect("a player"));
}

/// Makes a player named `name` in the order `order`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} in the order {int}")]
fn a_player_named_in_the_order(world: &mut Players, name: String, order: i32) {
    let player = make(TournamentPlayerId::mint(), &named(&name), f64::from(order));
    world.player.keep(player.expect("a player"));
}

/// Makes a player named `name` with the world ranking name `ranking`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} with the world ranking name {string}")]
fn a_player_named_with_the_world_ranking_name(world: &mut Players, name: String, ranking: String) {
    let said = Said {
        world_ranking_name: Some(ranking),
        ..named(&name)
    };
    world
        .player
        .keep(make(TournamentPlayerId::mint(), &said, AN_ORDER).expect("a player"));
}

/// Makes a player named `name` representing `representing`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} representing {string}")]
fn a_player_named_representing(world: &mut Players, name: String, representing: String) {
    let said = Said {
        representing: Some(representing),
        ..named(&name)
    };
    world
        .player
        .keep(make(TournamentPlayerId::mint(), &said, AN_ORDER).expect("a player"));
}

/// Makes a player named `name` with the handicap `handicap`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} with the handicap {string}")]
fn a_player_named_with_the_handicap(world: &mut Players, name: String, handicap: String) {
    let said = Said {
        handicap: Some(handicap),
        ..named(&name)
    };
    world
        .player
        .keep(make(TournamentPlayerId::mint(), &said, AN_ORDER).expect("a player"));
}

/// Makes a player named `name` flying the flag `flag`.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} flying the flag {string}")]
fn a_player_named_flying_the_flag(world: &mut Players, name: String, flag: String) {
    let said = Said {
        flag: Some(flag),
        ..named(&name)
    };
    world
        .player
        .keep(make(TournamentPlayerId::mint(), &said, AN_ORDER).expect("a player"));
}

/// Makes a player named `name` and archives them.
///
/// # Panics
///
/// Where the player is refused, or archiving them is, or what the feature wrote for the name has a
/// backslash in it that a scenario cannot write, as `unescape` says, or the domain panics on making
/// the player, which `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player named {string} who is archived")]
fn a_player_named_who_is_archived(world: &mut Players, name: String) {
    let player = make(TournamentPlayerId::mint(), &named(&name), AN_ORDER).expect("a player");
    world
        .player
        .keep(player.archive(false).expect("an archived player"));
}

#[given("the tournament says the player has games")]
fn the_tournament_says_the_player_has_games(world: &mut Players) {
    world.has_games = true;
}

#[given("the tournament says the player has no games")]
fn the_tournament_says_the_player_has_no_games(world: &mut Players) {
    world.has_games = false;
}

/// Makes another player with the first's id, named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the first player has not been made, or this one is refused, or what the feature wrote for
/// the name has a backslash in it that a scenario cannot write, as `unescape` says, or the domain
/// panics on making the player, which `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another player with the same id named {string}")]
fn another_player_with_the_same_id(world: &mut Players, name: String) {
    let id = world.player.made().id().clone();
    world.other = Some(make(id, &named(&name), AN_ORDER).expect("a player"));
}

/// Makes another player named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the player is refused, or what the feature wrote for the name has a backslash in it that a
/// scenario cannot write, as `unescape` says, or the domain panics on making the player, which
/// `make` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another player named {string}")]
fn another_player_named(world: &mut Players, name: String) {
    world.other =
        Some(make(TournamentPlayerId::mint(), &named(&name), AN_ORDER).expect("a player"));
}

/// Says the next player is to be named `name`.
///
/// # Panics
///
/// Where what the feature wrote for the name has a backslash in it that a scenario cannot write, as
/// `unescape` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player is to be named {string}")]
fn the_player_is_to_be_named(world: &mut Players, name: String) {
    world.to_be.name = Some(unescape(&name));
}

#[given(expr = "the player is to have the handicap {string}")]
fn the_player_is_to_have_the_handicap(world: &mut Players, handicap: String) {
    world.to_be.handicap = Some(handicap);
}

#[given(expr = "the player is to fly the flag {string}")]
fn the_player_is_to_fly_the_flag(world: &mut Players, flag: String) {
    world.to_be.flag = Some(flag);
}

#[given(expr = "the player is to have the world ranking name {string}")]
fn the_player_is_to_have_the_world_ranking_name(world: &mut Players, ranking: String) {
    world.to_be.world_ranking_name = Some(ranking);
}

#[given(expr = "the player is to be in the order {float}")]
fn the_player_is_to_be_in_the_order(world: &mut Players, order: f64) {
    world.to_be_in_the_order = Some(order);
}

/// Makes the player the scenario has said the next player is to be, keeping what it was refused for
/// where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when("the player is made")]
fn the_player_is_made(world: &mut Players) {
    let order = world.to_be_in_the_order.unwrap_or(AN_ORDER);
    let made = make(TournamentPlayerId::mint(), &world.to_be, order);
    world.player.try_to_make(made);
}

/// Makes a player named `name`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where what the feature wrote for the name has a backslash in it that a scenario cannot write, as
/// `unescape` says, or the domain panics on making the player, which `make` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a player named {string} is made")]
fn a_player_named_is_made(world: &mut Players, name: String) {
    let made = make(TournamentPlayerId::mint(), &named(&name), AN_ORDER);
    world.player.try_to_make(made);
}

/// Makes a player of `said` in the order `order`, keeping what it was refused for where it is
/// refused.
///
/// # Panics
///
/// Where the domain panics on making the player, as `make` says, which never happens in practice.
fn made_with(world: &mut Players, said: &Said, order: f64) {
    let made = make(TournamentPlayerId::mint(), said, order);
    world.player.try_to_make(made);
}

/// Makes a player representing `representing`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player representing {string} is made")]
fn a_player_representing_is_made(world: &mut Players, representing: String) {
    let said = Said {
        representing: Some(representing),
        ..Said::default()
    };
    made_with(world, &said, AN_ORDER);
}

/// Makes a player representing nothing, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when("a player representing nothing is made")]
fn a_player_representing_nothing_is_made(world: &mut Players) {
    made_with(world, &Said::default(), AN_ORDER);
}

/// Makes a player with the handicap `handicap`, keeping what it was refused for where it is
/// refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player with the handicap {string} is made")]
fn a_player_with_the_handicap_is_made(world: &mut Players, handicap: String) {
    let said = Said {
        handicap: Some(handicap),
        ..Said::default()
    };
    made_with(world, &said, AN_ORDER);
}

/// Makes a player with the world ranking name `ranking`, keeping what it was refused for where it
/// is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player with the world ranking name {string} is made")]
fn a_player_with_the_world_ranking_name_is_made(world: &mut Players, ranking: String) {
    let said = Said {
        world_ranking_name: Some(ranking),
        ..Said::default()
    };
    made_with(world, &said, AN_ORDER);
}

/// Makes a player with a world ranking name `length` characters long, keeping what it was refused
/// for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player with a world ranking name of {int} characters is made")]
fn a_player_with_a_world_ranking_name_of_characters_is_made(world: &mut Players, length: usize) {
    let said = Said {
        world_ranking_name: Some("a".repeat(length)),
        ..Said::default()
    };
    made_with(world, &said, AN_ORDER);
}

/// Makes a player flying the flag `flag`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player flying the flag {string} is made")]
fn a_player_flying_the_flag_is_made(world: &mut Players, flag: String) {
    let said = Said {
        flag: Some(flag),
        ..Said::default()
    };
    made_with(world, &said, AN_ORDER);
}

/// Makes a player flying no flag, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when("a player flying no flag is made")]
fn a_player_flying_no_flag_is_made(world: &mut Players) {
    made_with(world, &Said::default(), AN_ORDER);
}

/// Makes a player in the order `order`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where the domain panics on making the player, which `make` says never happens in practice.
#[when(expr = "a player in the order {float} is made")]
fn a_player_in_the_order_is_made(world: &mut Players, order: f64) {
    made_with(world, &Said::default(), order);
}

/// Updates the player with what `change` makes of what they are, keeping what it was refused for
/// where it is refused.
///
/// # Panics
///
/// Where no player has been made, or the domain panics on updating them, which
/// `TournamentPlayer::update` says never happens in practice.
fn update(world: &mut Players, change: impl FnOnce(&mut Said)) {
    world.player.try_to_change(|player| {
        let mut said = said_of(player);
        change(&mut said);
        player.update(&said.details())
    });
}

/// Updates the player to be called `name`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no player has been made, or what the feature wrote for the name has a backslash in it that
/// a scenario cannot write, as `unescape` says, or the domain panics on updating them, which
/// `update` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the player is updated to be called {string}")]
fn the_player_is_updated_to_be_called(world: &mut Players, name: String) {
    update(world, |said| said.name = Some(unescape(&name)));
}

/// Updates the player to have the world ranking name `ranking`, keeping what it was refused for
/// where it is refused.
///
/// # Panics
///
/// Where no player has been made, or the domain panics on updating them, which `update` says never
/// happens in practice.
#[when(expr = "the player is updated to have the world ranking name {string}")]
fn the_player_is_updated_to_have_the_world_ranking_name(world: &mut Players, ranking: String) {
    update(world, |said| said.world_ranking_name = Some(ranking));
}

/// Updates the player to represent `representing`, keeping what it was refused for where it is
/// refused.
///
/// # Panics
///
/// Where no player has been made, or the domain panics on updating them, which `update` says never
/// happens in practice.
#[when(expr = "the player is updated to represent {string}")]
fn the_player_is_updated_to_represent(world: &mut Players, representing: String) {
    update(world, |said| said.representing = Some(representing));
}

/// Updates the player to have the handicap `handicap`, keeping what it was refused for where it is
/// refused.
///
/// # Panics
///
/// Where no player has been made, or the domain panics on updating them, which `update` says never
/// happens in practice.
#[when(expr = "the player is updated to have the handicap {string}")]
fn the_player_is_updated_to_have_the_handicap(world: &mut Players, handicap: String) {
    update(world, |said| said.handicap = Some(handicap));
}

/// Updates the player to fly the flag `flag`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no player has been made, or the domain panics on updating them, which `update` says never
/// happens in practice.
#[when(expr = "the player is updated to fly the flag {string}")]
fn the_player_is_updated_to_fly_the_flag(world: &mut Players, flag: String) {
    update(world, |said| said.flag = Some(flag));
}

/// Archives the player, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no player has been made.
#[when("the tournament archives the player")]
fn the_tournament_archives_the_player(world: &mut Players) {
    let has_games = world.has_games;
    world
        .player
        .try_to_change(|player| player.archive(has_games));
}

/// Restores the player.
///
/// # Panics
///
/// Where no player has been made.
#[when("the tournament restores the player")]
fn the_tournament_restores_the_player(world: &mut Players) {
    world.player.try_to_change(|player| Ok(player.restore()));
}

/// Gives the player the order `order`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no player has been made.
#[when(expr = "the player is given the order {int}")]
fn the_player_is_given_the_order(world: &mut Players, order: i32) {
    world
        .player
        .try_to_change(|player| player.with_order(f64::from(order)));
}

/// Asks whether the player can be moved, keeping what it was refused for where they cannot.
///
/// # Panics
///
/// Where no player has been made.
#[when("the tournament asks whether the player can be moved")]
fn the_tournament_asks_whether_the_player_can_be_moved(world: &mut Players) {
    world
        .player
        .try_to_change(|player| player.ensure_movable().map(|()| player.clone()));
}

/// Compares the two players.
///
/// # Panics
///
/// Where either player has not been made.
#[when("the players are compared")]
fn the_players_are_compared(world: &mut Players) {
    let other = world.other.as_ref().expect("no other player was made");
    world.same = Some(world.player.made() == other);
}

/// Checks the player's slug is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or no player has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player's slug is {string}")]
fn the_players_slug_is(world: &mut Players, slug: String) {
    assert_eq!(world.player.made().slug().as_str(), slug);
}

/// Checks the player's name is `name`.
///
/// # Panics
///
/// Where it is some other name, or no player has been made, or what the feature wrote for the name
/// has a backslash in it that a scenario cannot write, as `unescape` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player's name is {string}")]
fn the_players_name_is(world: &mut Players, name: String) {
    assert_eq!(world.player.made().name().as_str(), unescape(&name));
}

/// Checks the player represents `representing`.
///
/// # Panics
///
/// Where they represent something else, or nothing, or no player has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player represents {string}")]
fn the_player_represents(world: &mut Players, representing: String) {
    assert_eq!(
        world.player.made().representing(),
        Some(representing.as_str())
    );
}

/// Checks the player represents nothing.
///
/// # Panics
///
/// Where they represent something, or no player has been made.
#[then("the player represents nothing")]
fn the_player_represents_nothing(world: &mut Players) {
    assert!(world.player.made().representing().is_none());
}

/// Checks the player's handicap is `handicap`.
///
/// # Panics
///
/// Where it is some other handicap, or they have none, or no player has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player's handicap is {string}")]
fn the_players_handicap_is(world: &mut Players, handicap: String) {
    assert_eq!(world.player.made().handicap(), Some(handicap.as_str()));
}

/// Checks the player has no handicap.
///
/// # Panics
///
/// Where they have one, or no player has been made.
#[then("the player has no handicap")]
fn the_player_has_no_handicap(world: &mut Players) {
    assert!(world.player.made().handicap().is_none());
}

/// Checks the player's world ranking name is `ranking`.
///
/// # Panics
///
/// Where it is some other name, or they have none, or no player has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player's world ranking name is {string}")]
fn the_players_world_ranking_name_is(world: &mut Players, ranking: String) {
    let found = world
        .player
        .made()
        .world_ranking_name()
        .map(WorldRankingName::as_str);
    assert_eq!(found, Some(ranking.as_str()));
}

/// Checks the player has no world ranking name.
///
/// # Panics
///
/// Where they have one, or no player has been made.
#[then("the player has no world ranking name")]
fn the_player_has_no_world_ranking_name(world: &mut Players) {
    assert!(world.player.made().world_ranking_name().is_none());
}

/// Checks the player flies the flag `flag`.
///
/// # Panics
///
/// Where they fly some other flag, or none, or no player has been made.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player flies the flag {string}")]
fn the_player_flies_the_flag(world: &mut Players, flag: String) {
    assert_eq!(
        world.player.made().flag().map(Flag::name),
        Some(flag.as_str())
    );
}

/// Checks the player flies no flag.
///
/// # Panics
///
/// Where they fly one, or no player has been made.
#[then("the player flies no flag")]
fn the_player_flies_no_flag(world: &mut Players) {
    assert!(world.player.made().flag().is_none());
}

/// Checks the player's order is `order`.
///
/// # Panics
///
/// Where it is some other order, or no player has been made.
#[then(expr = "the player's order is {int}")]
fn the_players_order_is(world: &mut Players, order: i64) {
    assert_eq!(world.player.made().order(), order);
}

/// Checks the player is archived.
///
/// # Panics
///
/// Where they are not, or no player has been made.
#[then("the tournament player is archived")]
fn the_tournament_player_is_archived(world: &mut Players) {
    assert!(world.player.made().archived());
}

/// Checks the player is not archived.
///
/// # Panics
///
/// Where they are, or no player has been made.
#[then("the tournament player is not archived")]
fn the_tournament_player_is_not_archived(world: &mut Players) {
    assert!(!world.player.made().archived());
}

/// Checks the player is as they were before they were changed.
///
/// # Panics
///
/// Where they are not, or they have not been changed, or no player has been made.
#[then("the player is the same player they were")]
fn the_player_is_the_same_player_they_were(world: &mut Players) {
    let before = world.player.before().expect("the player was not changed");
    assert_eq!(world.player.made(), before);
}

/// Checks the two players compared are the same player.
///
/// # Panics
///
/// Where they are different, or they have not been compared.
#[then("they are the same player")]
fn they_are_the_same_player(world: &mut Players) {
    assert_eq!(world.same, Some(true));
}

/// Checks the two players compared are different players.
///
/// # Panics
///
/// Where they are the same, or they have not been compared.
#[then("they are different players")]
fn they_are_different_players(world: &mut Players) {
    assert_eq!(world.same, Some(false));
}

/// Checks nothing was refused.
///
/// # Panics
///
/// Where something was.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Players) {
    assert_eq!(world.player.refusal(), None);
}

/// Checks what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused for breaking another rule.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Players, code: String) {
    let refusal = world.player.refusal().expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Players::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/tournaments/tournament_player.feature"
    )));
}
