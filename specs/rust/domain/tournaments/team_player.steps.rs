//! The steps of `team_player.feature`, carried out against
//! `rust/crates/domain/src/tournaments/team_player.rs`. Not a harness of cargo's: cucumber reads
//! the feature and calls these, and there are no tests besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::team_player::{
    TeamPlayer, TeamPlayerDetails, TeamPlayerError, TeamPlayerId,
};
use cucumber::{World, given, then, when};

#[path = "../support/unescape.rs"]
mod unescape;
use unescape::unescape;

const A_NAME: &str = "Sam Someone";
const AN_ORDER: f64 = 10_000.0;

/// The team player made or what it was refused for, the player before a change and the other
/// compared with, and what the scenario says of the next player and of what the tournament knows.
#[derive(Debug, Default, World)]
struct Players {
    player: Option<TeamPlayer>,
    before: Option<TeamPlayer>,
    other: Option<TeamPlayer>,
    same: Option<bool>,
    /// What the scenario says of what the tournament knows of the player.
    has_games: bool,
    // What the scenario says the next player is to be, where it says so one thing at a time.
    to_be_named: Option<String>,
    to_have_the_world_ranking_name: Option<String>,
    to_be_in_the_order: Option<f64>,
    refusal: Option<TeamPlayerError>,
}

fn make(
    name: &str,
    order: f64,
    world_ranking_name: Option<&str>,
) -> Result<TeamPlayer, TeamPlayerError> {
    TeamPlayer::new(
        TeamPlayerId::mint(),
        &TeamPlayerDetails {
            name,
            world_ranking_name,
        },
        Slug::from_str("a-player").expect("a slug"),
        order,
    )
}

impl Players {
    /// The team player the scenario made.
    ///
    /// # Panics
    ///
    /// Where no team player has been made.
    fn player(&self) -> &TeamPlayer {
        self.player
            .as_ref()
            .unwrap_or_else(|| panic!("no team player was made: {:?}", self.refusal))
    }

    fn try_to_make(&mut self, made: Result<TeamPlayer, TeamPlayerError>) {
        match made {
            Ok(player) => self.player = Some(player),
            Err(refusal) => self.refusal = Some(refusal),
        }
    }

    // Changing a player may be refused, and the scenario says whether it expects that, so a
    // refusal is kept rather than raised.
    /// Changes the team player with `changing`, keeping them as they were before it.
    ///
    /// # Panics
    ///
    /// Where no team player has been made.
    fn try_to_change(
        &mut self,
        changing: impl FnOnce(&TeamPlayer) -> Result<TeamPlayer, TeamPlayerError>,
    ) {
        let player = self.player().clone();
        let changed = changing(&player);
        self.before = Some(player);
        self.try_to_make(changed);
    }

    fn details_changed<'a>(
        player: &'a TeamPlayer,
        name: Option<&'a str>,
        world_ranking_name: Option<&'a str>,
    ) -> TeamPlayerDetails<'a> {
        TeamPlayerDetails {
            name: name.unwrap_or_else(|| player.name().as_str()),
            world_ranking_name: world_ranking_name
                .or_else(|| player.world_ranking_name().map(|name| name.as_str())),
        }
    }
}

/// Makes a team player named `name`.
///
/// # Panics
///
/// Where the team player is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says.
#[given(expr = "a team player named {string}")]
fn a_team_player_named(world: &mut Players, name: String) {
    world.player = Some(make(&unescape(&name), AN_ORDER, None).expect("a team player"));
}

/// Makes a team player named `name` in the order `order`.
///
/// # Panics
///
/// Where the team player is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says.
#[given(expr = "a team player named {string} in the order {int}")]
fn a_team_player_named_in_the_order(world: &mut Players, name: String, order: f64) {
    world.player = Some(make(&unescape(&name), order, None).expect("a team player"));
}

/// Makes a team player named `name` with the world ranking name `ranking`.
///
/// # Panics
///
/// Where the team player is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says.
#[given(expr = "a team player named {string} with the world ranking name {string}")]
fn a_team_player_named_with_the_world_ranking_name(
    world: &mut Players,
    name: String,
    ranking: String,
) {
    world.player = Some(make(&unescape(&name), AN_ORDER, Some(&ranking)).expect("a team player"));
}

/// Makes a team player named `name` and archives them.
///
/// # Panics
///
/// Where the team player is refused, or archiving them is, or what the feature wrote for the name
/// has a backslash in it that a scenario cannot write, as `unescape` says.
#[given(expr = "a team player named {string} who is archived")]
fn a_team_player_named_who_is_archived(world: &mut Players, name: String) {
    let player = make(&unescape(&name), AN_ORDER, None).expect("a team player");
    world.player = Some(player.archive(false).expect("an archived player"));
}

/// Makes another team player with the first's id, named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the first team player has not been made, or this one is refused, or what the feature wrote
/// for the name has a backslash in it that a scenario cannot write, as `unescape` says.
#[given(expr = "another team player with the same id named {string}")]
fn another_team_player_with_the_same_id(world: &mut Players, name: String) {
    let id = world.player().id().clone();
    let other = TeamPlayer::new(
        id,
        &TeamPlayerDetails {
            name: &unescape(&name),
            world_ranking_name: None,
        },
        Slug::from_str("a-player").expect("a slug"),
        AN_ORDER,
    )
    .expect("a team player");
    world.other = Some(other);
}

/// Makes another team player named `name`, to be compared with the first.
///
/// # Panics
///
/// Where the team player is refused, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says.
#[given(expr = "another team player named {string}")]
fn another_team_player_named(world: &mut Players, name: String) {
    world.other = Some(make(&unescape(&name), AN_ORDER, None).expect("a team player"));
}

#[given("the tournament says the team player has no games")]
fn the_tournament_says_the_team_player_has_no_games(world: &mut Players) {
    world.has_games = false;
}

#[given("the tournament says the team player has games")]
fn the_tournament_says_the_team_player_has_games(world: &mut Players) {
    world.has_games = true;
}

/// Says the next team player is to be named `name`.
///
/// # Panics
///
/// Where what the feature wrote for the name has a backslash in it that a scenario cannot write, as
/// `unescape` says.
#[given(expr = "the team player is to be named {string}")]
fn the_team_player_is_to_be_named(world: &mut Players, name: String) {
    world.to_be_named = Some(unescape(&name));
}

#[given(expr = "the team player is to have the world ranking name {string}")]
fn the_team_player_is_to_have_the_world_ranking_name(world: &mut Players, ranking: String) {
    world.to_have_the_world_ranking_name = Some(ranking);
}

#[given(expr = "the team player is to have a world ranking name of {int} characters")]
fn the_team_player_is_to_have_a_world_ranking_name_of_characters(
    world: &mut Players,
    length: usize,
) {
    world.to_have_the_world_ranking_name = Some("a".repeat(length));
}

#[given(expr = "the team player is to be in the order {float}")]
fn the_team_player_is_to_be_in_the_order(world: &mut Players, order: f64) {
    world.to_be_in_the_order = Some(order);
}

#[when("the team player is made")]
fn the_team_player_is_made(world: &mut Players) {
    let made = make(
        world.to_be_named.as_deref().unwrap_or(A_NAME),
        world.to_be_in_the_order.unwrap_or(AN_ORDER),
        world.to_have_the_world_ranking_name.as_deref(),
    );
    world.try_to_make(made);
}

/// Makes a team player named `name`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where what the feature wrote for the name has a backslash in it that a scenario cannot write, as
/// `unescape` says.
#[when(expr = "a team player named {string} is made")]
fn a_team_player_named_is_made(world: &mut Players, name: String) {
    let made = make(&unescape(&name), AN_ORDER, None);
    world.try_to_make(made);
}

#[when(expr = "a team player with the world ranking name {string} is made")]
fn a_team_player_with_the_world_ranking_name_is_made(world: &mut Players, ranking: String) {
    let made = make(A_NAME, AN_ORDER, Some(&ranking));
    world.try_to_make(made);
}

#[when(expr = "a team player with a world ranking name of {int} characters is made")]
fn a_team_player_with_a_world_ranking_name_of_characters_is_made(
    world: &mut Players,
    length: usize,
) {
    let made = make(A_NAME, AN_ORDER, Some(&"a".repeat(length)));
    world.try_to_make(made);
}

#[when(expr = "a team player in the order {float} is made")]
fn a_team_player_in_the_order_is_made(world: &mut Players, order: f64) {
    let made = make(A_NAME, order, None);
    world.try_to_make(made);
}

/// Gives the team player the order `order`, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no team player has been made.
#[when(expr = "the team player is given the order {int}")]
fn the_team_player_is_given_the_order(world: &mut Players, order: f64) {
    world.try_to_change(|player| player.with_order(order));
}

/// Updates the team player to be called `name`, keeping what it was refused for where it is
/// refused.
///
/// # Panics
///
/// Where no team player has been made, or what the feature wrote for the name has a backslash in it
/// that a scenario cannot write, as `unescape` says.
#[when(expr = "the team player is updated to be called {string}")]
fn the_team_player_is_updated_to_be_called(world: &mut Players, name: String) {
    let name = unescape(&name);
    world.try_to_change(|player| {
        player.update(&Players::details_changed(player, Some(&name), None))
    });
}

/// Updates the team player to have the world ranking name `ranking`, keeping what it was refused
/// for where it is refused.
///
/// # Panics
///
/// Where no team player has been made.
#[when(expr = "the team player is updated to have the world ranking name {string}")]
fn the_team_player_is_updated_to_have_the_world_ranking_name(world: &mut Players, ranking: String) {
    world.try_to_change(|player| {
        player.update(&Players::details_changed(player, None, Some(&ranking)))
    });
}

/// Archives the team player, keeping what it was refused for where it is refused.
///
/// # Panics
///
/// Where no team player has been made.
#[when("the tournament archives the team player")]
fn the_tournament_archives_the_team_player(world: &mut Players) {
    let has_games = world.has_games;
    world.try_to_change(|player| player.archive(has_games));
}

/// Restores the team player.
///
/// # Panics
///
/// Where no team player has been made.
#[when("the tournament restores the team player")]
fn the_tournament_restores_the_team_player(world: &mut Players) {
    world.try_to_change(|player| Ok(player.restore()));
}

/// Asks whether the team player can be moved, keeping what it was refused for where it cannot.
///
/// # Panics
///
/// Where no team player has been made.
#[when("the tournament asks whether the team player can be moved")]
fn the_tournament_asks_whether_the_team_player_can_be_moved(world: &mut Players) {
    world.try_to_change(|player| player.ensure_in_use().map(|()| player.clone()));
}

/// Compares the two team players.
///
/// # Panics
///
/// Where either team player has not been made.
#[when("the team players are compared")]
fn the_team_players_are_compared(world: &mut Players) {
    let other = world.other.as_ref().expect("no other team player was made");
    world.same = Some(world.player() == other);
}

/// Checks the team player's slug is `slug`.
///
/// # Panics
///
/// Where it is some other slug, or no team player has been made.
#[then(expr = "the team player's slug is {string}")]
fn the_team_players_slug_is(world: &mut Players, slug: String) {
    assert_eq!(world.player().slug().as_str(), slug);
}

/// Checks the team player's name is `name`.
///
/// # Panics
///
/// Where it is some other name, or no team player has been made, or what the feature wrote for the
/// name has a backslash in it that a scenario cannot write, as `unescape` says.
#[then(expr = "the team player's name is {string}")]
fn the_team_players_name_is(world: &mut Players, name: String) {
    assert_eq!(world.player().name().as_str(), unescape(&name));
}

/// Checks the team player's world ranking name is `ranking`.
///
/// # Panics
///
/// Where it is some other name, or they have none, or no team player has been made.
#[then(expr = "the team player's world ranking name is {string}")]
fn the_team_players_world_ranking_name_is(world: &mut Players, ranking: String) {
    let found = world
        .player()
        .world_ranking_name()
        .map(|name| name.as_str());
    assert_eq!(found, Some(ranking.as_str()));
}

/// Checks the team player has no world ranking name.
///
/// # Panics
///
/// Where they have one, or no team player has been made.
#[then("the team player has no world ranking name")]
fn the_team_player_has_no_world_ranking_name(world: &mut Players) {
    assert!(world.player().world_ranking_name().is_none());
}

// A player in a team has no flag and represents nothing of their own, so there is nothing to ask
// either of: neither is among what a player is.
/// Checks there is no flag among what the team player is.
///
/// # Panics
///
/// Where there is, or no team player has been made.
#[then("the team player flies no flag")]
fn the_team_player_flies_no_flag(world: &mut Players) {
    assert!(!format!("{:?}", world.player()).contains("flag"));
}

/// Checks there is nothing they represent among what the team player is.
///
/// # Panics
///
/// Where there is, or no team player has been made.
#[then("the team player represents nothing of their own")]
fn the_team_player_represents_nothing_of_their_own(world: &mut Players) {
    assert!(!format!("{:?}", world.player()).contains("representing"));
}

/// Checks the team player is archived.
///
/// # Panics
///
/// Where they are not, or no team player has been made.
#[then("the team player is archived")]
fn the_team_player_is_archived(world: &mut Players) {
    assert!(world.player().archived());
}

/// Checks the team player is not archived.
///
/// # Panics
///
/// Where they are, or no team player has been made.
#[then("the team player is not archived")]
fn the_team_player_is_not_archived(world: &mut Players) {
    assert!(!world.player().archived());
}

/// Checks the team player's order is `order`.
///
/// # Panics
///
/// Where it is some other order, or no team player has been made.
#[then(expr = "the team player's order is {int}")]
fn the_team_players_order_is(world: &mut Players, order: i64) {
    assert_eq!(world.player().order(), order);
}

/// Checks the team player is as they were before they were changed.
///
/// # Panics
///
/// Where they are not, or they have not been changed, or no team player has been made.
#[then("the team player is the same player they were")]
fn the_team_player_is_the_same_player_they_were(world: &mut Players) {
    let before = world
        .before
        .as_ref()
        .expect("the team player was not changed");
    assert_eq!(world.player(), before);
}

/// Checks the two team players compared are the same player.
///
/// # Panics
///
/// Where they are different, or they have not been compared.
#[then("they are the same player")]
fn they_are_the_same_player(world: &mut Players) {
    assert_eq!(world.same, Some(true));
}

/// Checks the two team players compared are different players.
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
    assert_eq!(world.refusal, None);
}

/// Checks what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where it was not refused, or was refused for breaking another rule.
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Players, code: String) {
    let refusal = world.refusal.as_ref().expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Players::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/rust/domain/tournaments/team_player.feature"
    )));
}
