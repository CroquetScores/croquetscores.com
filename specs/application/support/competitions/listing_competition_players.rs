//! The steps of listing a competition's players, over the world of the application's features about
//! accounts and tournaments: listings sent through the mediator the application's tournaments are
//! stood up in, of the competition the scenario names, in the tournament it asks about, and what
//! they answered, each player named by what the tournament calls them. The competition a request
//! asks about is found as correcting one finds it, in
//! `support/competitions/updating_competitions.rs`; who the competition has is read back as
//! entering a player reads it, in `support/competitions/entering_players.rs`; the player as the
//! competition keeps them, as every request about a competition's player finds them, in
//! `support/competitions/competition_requests.rs`; and a count is named as changing a carry forward
//! names it, in `support/competitions/changing_carry_forwards.rs`. Included by the steps of listing
//! a competition's players.
use croquetscores_application::operations::competitions::players_of_competition::{
    ListedCompetitionPlayer, PlayersOfCompetition,
};
use croquetscores_domain::tournaments::competition::CompetitionPlayerId;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::round_index;
use crate::changing_carry_forwards::count_called;

impl Accounts {
    /// Lists the players of the competition `competition` as `account`, and keeps what was
    /// answered.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the tournament looked at is kept but has no
    /// competition called `competition`, no part of the application has been stood up, or the
    /// mediator panics on the listing.
    async fn list_the_competition_players(&mut self, account: &str, competition: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(competition).await;
        let outcome = self
            .mediator()
            .query(PlayersOfCompetition {
                account: account.to_owned(),
                tournament,
                competition,
            })
            .await;
        self.tournaments.competition_players_listed = self.answered_or_refused(outcome);
    }

    /// The players answered, once listing was not refused: a step reading them from a refused
    /// listing would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn competition_players_answered(&self) -> &[ListedCompetitionPlayer] {
        self.tournaments
            .competition_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the players was refused: {:?}", self.failure))
    }

    /// The player called `name` among those answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no player called `name` was
    /// answered.
    fn competition_player_answered(&self, name: &str) -> &ListedCompetitionPlayer {
        self.competition_players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    /// The player answered in the place `ordinal` says.
    ///
    /// # Panics
    ///
    /// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
    /// refused, or no player was answered in that place.
    fn competition_player_answered_in_place(&self, ordinal: &str) -> &ListedCompetitionPlayer {
        self.competition_players_answered()
            .get(round_index(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} player was answered."))
    }
}

// Listing ----------------------------------------------------------------------------------------

/// Lists the players of `competition` as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, the scenario looks at no tournament, the
/// tournament looked at is kept but has no competition called `competition`, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to the account for {string} lists the players of {string}")]
async fn lists(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .list_the_competition_players(account.value(), &competition)
        .await;
}

/// Lists the players of `competition` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, the scenario looks at no tournament, the tournament
/// looked at is kept but has no competition called `competition`, no part of the application has
/// been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the players of {string}")]
async fn that_account_lists(world: &mut Accounts, competition: String) {
    let account = world.account_held();
    world
        .list_the_competition_players(&account, &competition)
        .await;
}

/// Lists the players of `competition` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, the tournament looked at is kept but has no
/// competition called `competition`, no part of the application has been stood up, or the mediator
/// panics on the listing.
#[when(
    expr = "the reader signed in to the account written as {string} lists the players of {string}"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String, competition: String) {
    world
        .list_the_competition_players(&written, &competition)
        .await;
}

// What was answered ------------------------------------------------------------------------------

/// Checks no players of the competition are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any player is answered.
#[then(expr = "no players of the competition are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.competition_players_answered(), &[]);
}

/// Checks how many players of the competition are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number are answered.
#[then(expr = "{int} player(s) of the competition is/are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.competition_players_answered().len(), count);
}

/// Checks how many byes of the competition are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or another number of byes are answered.
#[then(expr = "{int} bye(s) of the competition is/are answered")]
fn so_many_byes_answered(world: &mut Accounts, count: usize) {
    let byes = world
        .competition_players_answered()
        .iter()
        .filter(|player| player.bye)
        .count();
    assert_eq!(byes, count);
}

/// Checks the competition's player `name` is answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.competition_player_answered(&name);
}

/// Checks the player answered in the place `ordinal` says is `name`.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, or another player, or none, is answered in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the competition answered is {string}")]
fn answered_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).name,
        name
    );
}

/// Checks `name` is answered with the id they have in `competition`.
///
/// # Panics
///
/// Where `name` is not a player of the competition `competition` of the tournament looked at,
/// nothing has been listed yet, listing was refused, `name` is not answered, or is answered with
/// another id.
#[then(expr = "the competition's player {string} is answered with their id in {string}")]
async fn answered_with_their_id(world: &mut Accounts, name: String, competition: String) {
    let id = world
        .competition_player_called(&competition, &name)
        .await
        .to_string();
    assert_eq!(world.competition_player_answered(&name).id, id);
}

/// Checks `name` is answered as the tournament's player `person`.
///
/// # Panics
///
/// Where the tournament looked at has no player called `person`, nothing has been listed yet,
/// listing was refused, `name` is not answered, or is answered as another tournament player.
#[then(expr = "the competition's player {string} is answered as the tournament's player {string}")]
async fn answered_as_the_tournaments_player(world: &mut Accounts, name: String, person: String) {
    let id = world.tournament_player_called(&person).await.to_string();
    assert_eq!(
        world.competition_player_answered(&name).tournament_player,
        id
    );
}

/// Checks `name` is answered with the order they have in `competition`.
///
/// # Panics
///
/// Where `name` is not a player of the competition `competition` of the tournament looked at,
/// nothing has been listed yet, listing was refused, `name` is not answered, or is answered with
/// another order.
#[then(expr = "the competition's player {string} is answered with the order they have in {string}")]
async fn answered_with_their_order(world: &mut Accounts, name: String, competition: String) {
    let order = world.competitor_as_kept(&competition, &name).await.order();
    assert_eq!(world.competition_player_answered(&name).order, order);
}

/// Checks `name` is answered as withdrawn.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as not withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as withdrawn")]
fn answered_withdrawn(world: &mut Accounts, name: String) {
    assert!(world.competition_player_answered(&name).withdrawn);
}

/// Checks `name` is answered as not withdrawn.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as withdrawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as not withdrawn")]
fn answered_not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).withdrawn);
}

/// Checks `name` is answered as having a game in use.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as having none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as having a game in use")]
fn answered_with_a_game_in_use(world: &mut Accounts, name: String) {
    assert!(world.competition_player_answered(&name).has_games_in_use);
}

/// Checks `name` is answered as having no game in use.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as having one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as having no game in use")]
fn answered_with_no_game_in_use(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).has_games_in_use);
}

// What they carry forward --------------------------------------------------------------------------

/// Checks `name` is answered carrying forward `value` in the count `count` names.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// carrying forward something else in that count.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's player "([^"]*)" is answered carrying forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of ([0-9]+)$"#
)]
fn answered_carrying_forward(world: &mut Accounts, name: String, count: String, value: i64) {
    assert_eq!(
        world
            .competition_player_answered(&name)
            .carry_forward
            .of(count_called(&count)),
        Some(value)
    );
}

/// Checks `name` is answered carrying forward nothing in the count `count` names.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// carrying something forward in that count.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the competition's player "([^"]*)" is answered carrying forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
)]
fn answered_carrying_nothing_in(world: &mut Accounts, name: String, count: String) {
    assert_eq!(
        world
            .competition_player_answered(&name)
            .carry_forward
            .of(count_called(&count)),
        None
    );
}

/// Checks `name` is answered carrying nothing forward.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// carrying something forward.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered carrying nothing forward")]
fn answered_carrying_nothing(world: &mut Accounts, name: String) {
    assert!(
        !world
            .competition_player_answered(&name)
            .carry_forward
            .carries_anything(),
        "{name} was answered carrying something forward."
    );
}

// Who they are drawn against ---------------------------------------------------------------------

/// Checks `name` is answered as drawn against `other`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` or `other` is not answered, or
/// `name` is answered as drawn against somebody else, or nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as drawn against {string}")]
fn answered_drawn_against(world: &mut Accounts, name: String, other: String) {
    let other = world.competition_player_answered(&other).id.clone();
    assert_eq!(
        world.competition_player_answered(&name).drawn_against,
        Some(other)
    );
}

/// Checks `name` is answered as drawn against nobody.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as drawn against somebody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as drawn against nobody")]
fn answered_drawn_against_nobody(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).drawn_against, None);
}

// Byes -------------------------------------------------------------------------------------------

/// Checks the player answered in the place `ordinal` says is a bye.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, no player was answered in that place, or the one answered there is not a bye.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the competition answered is a bye")]
fn answered_a_bye_in_place(world: &mut Accounts, ordinal: String) {
    assert!(world.competition_player_answered_in_place(&ordinal).bye);
}

/// Checks the player answered in the place `ordinal` says has the id of a bye.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, no player was answered in that place, or the one answered there has another id.
/// Otherwise never in practice: only where `CompetitionPlayerId::bye` does, and it says why it does
/// not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the competition answered has the id of a bye")]
fn answered_in_place_with_the_id_of_a_bye(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).id,
        CompetitionPlayerId::bye().to_string()
    );
}

/// Checks the player answered in the place `ordinal` says is the tournament player a bye is.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, no player was answered in that place, or the one answered there is another tournament
/// player. Otherwise never in practice: only where `TournamentPlayerId::bye` does, and it says why
/// it does not.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the competition answered is the tournament player a bye is")]
fn answered_in_place_as_the_tournament_player_a_bye_is(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world
            .competition_player_answered_in_place(&ordinal)
            .tournament_player,
        TournamentPlayerId::bye().to_string()
    );
}

/// Checks the player answered in the place `ordinal` says has no name.
///
/// # Panics
///
/// Where `ordinal` is not a place a scenario says, nothing has been listed yet, listing was
/// refused, no player was answered in that place, or the one answered there has a name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the competition answered has no name")]
fn answered_in_place_with_no_name(world: &mut Accounts, ordinal: String) {
    assert_eq!(
        world.competition_player_answered_in_place(&ordinal).name,
        ""
    );
}

/// Checks `name` is answered as not a bye.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// as a bye.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered as not a bye")]
fn answered_not_a_bye(world: &mut Accounts, name: String) {
    assert!(!world.competition_player_answered(&name).bye);
}

// What the tournament says of them ---------------------------------------------------------------

/// Checks `name` is answered representing `representing`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// representing something else, or nothing.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.competition_player_answered(&name).representing,
        Some(representing)
    );
}

/// Checks `name` is answered representing nothing.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// representing something.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered representing nothing")]
fn answered_representing_nothing(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).representing, None);
}

/// Checks `name` is answered with the handicap `handicap`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// with another handicap, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered with the handicap {string}")]
fn answered_with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(
        world.competition_player_answered(&name).handicap,
        Some(handicap)
    );
}

/// Checks `name` is answered with no handicap.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// with a handicap.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered with no handicap")]
fn answered_with_no_handicap(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).handicap, None);
}

/// Checks `name` is answered flying the flag `flag`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// flying another flag, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.competition_player_answered(&name).flag, Some(flag));
}

/// Checks `name` is answered flying no flag.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, `name` is not answered, or is answered
/// flying a flag.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition's player {string} is answered flying no flag")]
fn answered_flying_none(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_player_answered(&name).flag, None);
}
