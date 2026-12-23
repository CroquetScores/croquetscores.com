//! The steps of listing a tournament's players, over the world of the application's features about
//! accounts and tournaments: listings sent through the mediator the application's tournaments are
//! stood up in, of the tournament the scenario asks about, and what they answered, each player
//! named by what they are called. Included by the steps of listing a tournament's players.
use croquetscores_application::operations::tournaments::its_players::players_of_tournament::{
    ListedPlayer, PlayersOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Lists the players of the tournament asked about as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where the scenario asks about no tournament, no part of the application has been stood up,
    /// or the mediator panics on the listing.
    async fn list_the_players(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let outcome = self
            .mediator()
            .query(PlayersOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.players_listed = self.answered_or_refused(outcome);
    }

    /// The players answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn players_answered(&self) -> &[ListedPlayer] {
        self.tournaments
            .players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the players was refused: {:?}", self.failure))
    }

    /// The player called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no player called `name` was
    /// answered.
    fn player_answered(&self, name: &str) -> &ListedPlayer {
        self.players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    /// The name of the player answered in `place`, counted from 1 as a reader counts them.
    ///
    /// # Panics
    ///
    /// Where `place` is 0, nothing has been listed yet, listing was refused, or no player was
    /// answered in that place.
    fn player_answered_in_place(&self, place: usize) -> &str {
        self.players_answered().get(place - 1).map_or_else(
            || panic!("No player was answered in place {place}."),
            |player| player.name.as_str(),
        )
    }
}

// Listing ---------------------------------------------------------------------------------------

/// Lists the tournament's players as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario asks about no tournament, no part of
/// the application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to the account for {string} lists the tournament's players")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_players(account.value()).await;
}

/// Lists the tournament's players as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario asks about no tournament, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the tournament's players")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_players(&account).await;
}

/// Lists the tournament's players as the account written as `written`.
///
/// # Panics
///
/// Where the scenario asks about no tournament, no part of the application has been stood up, or
/// the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account written as {string} lists the tournament's players"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_players(&written).await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks no players are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any player is answered.
#[then(expr = "no players are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.players_answered(), &[]);
}

/// Checks how many players are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} players are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_answered().len(), count);
}

/// Checks the player `name` is answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.player_answered(&name);
}

/// Checks the first player answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, no player was answered, or the first is
/// another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered_in_place(1), name);
}

/// Checks the second player answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, fewer than two players were answered, or
/// the second is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second player answered is {string}")]
fn second_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered_in_place(2), name);
}

/// Checks the last player answered is `name`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another player, or none, is answered
/// last.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the last player answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .players_answered()
            .last()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks `name` is answered with their id in the tournament looked at.
///
/// # Panics
///
/// Where the tournament looked at has no player called `name`, nothing has been listed yet, listing
/// was refused, `name` is not answered, or they are answered with another id.
#[then(expr = "the player {string} is answered with their id")]
async fn answered_with_their_id(world: &mut Accounts, name: String) {
    let id = world.tournament_player_called(&name).await.to_string();
    assert_eq!(world.player_answered(&name).id, id);
}

/// Checks `name` is answered representing `representing`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered representing something else, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.player_answered(&name).representing,
        Some(representing)
    );
}

/// Checks `name` is answered representing nothing.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered representing something.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered representing nothing")]
fn answered_representing_nothing(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).representing, None);
}

/// Checks `name` is answered with the handicap `handicap`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered with another handicap, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered with the handicap {string}")]
fn answered_with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(world.player_answered(&name).handicap, Some(handicap));
}

/// Checks `name` is answered with no handicap.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered with a handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered with no handicap")]
fn answered_with_no_handicap(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).handicap, None);
}

/// Checks `name` is answered flying the flag `flag`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered flying another flag, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.player_answered(&name).flag, Some(flag));
}

/// Checks `name` is answered flying no flag.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered flying a flag.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered flying no flag")]
fn answered_flying_no_flag(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).flag, None);
}

/// Checks `name` is answered with the world ranking name `ranked_as`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered with another world ranking name, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered with the world ranking name {string}")]
fn answered_with_the_world_ranking_name(world: &mut Accounts, name: String, ranked_as: String) {
    assert_eq!(
        world.player_answered(&name).world_ranking_name,
        Some(ranked_as)
    );
}

/// Checks `name` is answered as archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as not archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.player_answered(&name).archived);
}

/// Checks `name` is answered as not archived.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as archived.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.player_answered(&name).archived);
}

/// Checks `name` is answered as having played.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as not having played.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered as having played")]
fn answered_having_played(world: &mut Accounts, name: String) {
    assert!(world.player_answered(&name).has_played);
}

/// Checks `name` is answered as not having played.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered as having played.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered as not having played")]
fn answered_not_having_played(world: &mut Accounts, name: String) {
    assert!(!world.player_answered(&name).has_played);
}

/// Checks `name` is answered in no competitions.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered in any.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered in no competitions")]
fn answered_in_no_competitions(world: &mut Accounts, name: String) {
    assert_eq!(
        world.player_answered(&name).competitions,
        Vec::<String>::new()
    );
}

/// Checks `name` is answered in the competition `competition`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered not in `competition`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is answered in the competition {string}")]
fn answered_in_the_competition(world: &mut Accounts, name: String, competition: String) {
    assert!(
        world
            .player_answered(&name)
            .competitions
            .contains(&competition),
        "{name} was not answered in {competition}."
    );
}

/// Checks `name` is not answered in the competition `competition`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered in `competition`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is not answered in the competition {string}")]
fn not_answered_in_the_competition(world: &mut Accounts, name: String, competition: String) {
    assert!(
        !world
            .player_answered(&name)
            .competitions
            .contains(&competition),
        "{name} was answered in {competition}."
    );
}

/// Checks the first competition `name` is answered in is `competition`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered in another first, or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first competition the player {string} is answered in is {string}")]
fn first_competition_answered_in(world: &mut Accounts, name: String, competition: String) {
    assert_eq!(
        world.player_answered(&name).competitions.first(),
        Some(&competition)
    );
}

/// Checks the second competition `name` is answered in is `competition`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or they are
/// answered in another second, or in fewer than two.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second competition the player {string} is answered in is {string}")]
fn second_competition_answered_in(world: &mut Accounts, name: String, competition: String) {
    assert_eq!(
        world.player_answered(&name).competitions.get(1),
        Some(&competition)
    );
}
