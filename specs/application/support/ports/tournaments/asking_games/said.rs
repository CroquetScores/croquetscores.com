//! The steps of asking the application's games, in `support/ports/tournaments/asking_games.rs`:
//! what they said.

use crate::accounts::{Accounts, GamesSaid};
use crate::adding_competitions::round_index;
use croquetscores_domain::tournaments::tournament::Tournament;
use cucumber::then;

use super::team_player_called;

/// Checks the games said yes.
///
/// # Panics
///
/// Where they said no or something else, or the games have not been asked.
#[then(expr = "they say yes")]
fn yes(world: &mut Accounts) {
    assert_eq!(world.tournaments.games_said, Some(GamesSaid::YesOrNo(true)));
}

/// Checks the games said no.
///
/// # Panics
///
/// Where they said yes or something else, or the games have not been asked.
#[then(expr = "they say no")]
pub(super) fn no(world: &mut Accounts) {
    assert_eq!(
        world.tournaments.games_said,
        Some(GamesSaid::YesOrNo(false))
    );
}

/// Checks the games said `count`.
///
/// # Panics
///
/// Where they said another number or something else, or the games have not been asked.
#[then(expr = "they say {int}")]
fn so_many(world: &mut Accounts, count: u64) {
    assert_eq!(world.tournaments.games_said, Some(GamesSaid::Count(count)));
}

impl Accounts {
    /// The players the games named, where they named players, each as their id is written.
    ///
    /// # Panics
    ///
    /// Where the games named no players, or the games have not been asked.
    fn players_named(&self) -> &std::collections::HashSet<String> {
        match &self.tournaments.games_said {
            Some(GamesSaid::Players(named)) => named,
            said => panic!("The games named no players: they said {said:?}."),
        }
    }
}

impl Accounts {
    /// The rounds of a knockout the games named, where they named rounds.
    ///
    /// # Panics
    ///
    /// Where the games named no rounds, or the games have not been asked.
    fn rounds_named(&self) -> &[u64] {
        match &self.tournaments.games_said {
            Some(GamesSaid::Rounds(named)) => named,
            said => panic!("The games named no rounds: they said {said:?}."),
        }
    }
}

/// Checks the games named no round.
///
/// # Panics
///
/// Where they named one or named no rounds at all, or the games have not been asked.
#[then(expr = "they name no round")]
fn name_no_round(world: &mut Accounts) {
    assert_eq!(world.rounds_named(), &[] as &[u64]);
}

/// Checks the games named the `ordinal` round.
///
/// # Panics
///
/// Where they did not, `ordinal` is not a round a scenario says, they named no rounds at all, or
/// the games have not been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "they name the {word} round")]
fn name_the_round(world: &mut Accounts, ordinal: String) {
    let round = round_index(&ordinal) as u64;
    assert!(
        world.rounds_named().contains(&round),
        "The {ordinal} round is not named."
    );
}

/// Checks the games named the `ordinal` round and no other.
///
/// # Panics
///
/// Where they named others or not it, `ordinal` is not a round a scenario says, they named no
/// rounds at all, or the games have not been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "they name the {word} round alone")]
fn name_the_round_alone(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.rounds_named(), &[round_index(&ordinal) as u64]);
}

/// Checks the games named nobody.
///
/// # Panics
///
/// Where they named somebody or named no players at all, or the games have not been asked.
#[then(expr = "they name nobody")]
fn name_nobody(world: &mut Accounts) {
    assert!(world.players_named().is_empty());
}

/// The id of the player called `name`, as it is written: one of the tournament's own players, or
/// where it has none called that, a player of one of its teams.
///
/// # Panics
///
/// Where neither the tournament nor any of its teams has a player called `name`.
fn player_named(tournament: &Tournament, name: &str) -> String {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map_or_else(
            || team_player_called(tournament, name).to_string(),
            |player| player.id().to_string(),
        )
}

/// Checks the games named `name`.
///
/// # Panics
///
/// Where they did not, neither the tournament looked at nor its teams have a player called `name`,
/// they named no players at all, the games have not been asked, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "they name {string}")]
async fn names(world: &mut Accounts, name: String) {
    let player = player_named(&world.the_tournament().await, &name);
    assert!(
        world.players_named().contains(&player),
        "{name} is not named."
    );
}

/// Checks the games did not name `name`.
///
/// # Panics
///
/// Where they did, neither the tournament looked at nor its teams have a player called `name`, they
/// named no players at all, the games have not been asked, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "they do not name {string}")]
async fn do_not_name(world: &mut Accounts, name: String) {
    let player = player_named(&world.the_tournament().await, &name);
    assert!(!world.players_named().contains(&player), "{name} is named.");
}
