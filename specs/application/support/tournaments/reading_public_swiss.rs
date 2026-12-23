//! The steps of reading a Swiss's page, over the world of the application's features about accounts
//! and tournaments: askings sent through the mediator the application's tournaments are stood up
//! in, by the tournament's address and the Swiss's slug, with nobody signed in, and what they
//! answered, each player named by what the tournament calls them and each game and result by its
//! place in the list. What every page says of its tournament is in `reading_tournament_pages.rs`.
//! Included by the steps of reading a tournament's Swiss.
use croquetscores_application::operations::tournaments::public_pages::public_player_of_tournament::GameResult;
use croquetscores_application::operations::tournaments::public_pages::public_swiss_of_tournament::{
    GameOfSwiss, PlayerOfSwiss, PublicSwissOfTournament, ResultOfSwiss, SwissToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the Swiss at `slug` of the tournament at `address`, keeping what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_swiss(&mut self, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicSwissOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The Swiss's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a Swiss's.
    fn swiss_page(&self) -> &SwissToRead {
        self.page_answered_as::<SwissToRead>()
    }

    /// The player of the Swiss answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` is answered, or no Swiss's page was answered.
    fn player_of_the_swiss(&self, name: &str) -> &PlayerOfSwiss {
        self.swiss_page()
            .players
            .iter()
            .find(|player| player.player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    /// The result at the place `ordinal` of the player of the Swiss called `name`.
    ///
    /// # Panics
    ///
    /// Where `name` has no result answered at the place `ordinal`, `ordinal` is no place from first
    /// to fifth, no player called `name` is answered, or no Swiss's page was answered.
    fn result_of_the_swiss(&self, ordinal: &str, name: &str) -> &ResultOfSwiss {
        self.player_of_the_swiss(name)
            .results
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("{name} has no {ordinal} result."))
    }

    /// The game of the Swiss answered at the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where no game is answered at the place `ordinal`, `ordinal` is no place from first to fifth,
    /// or no Swiss's page was answered.
    fn game_of_the_swiss(&self, ordinal: &str) -> &GameOfSwiss {
        self.swiss_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the Swiss at `slug` of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the Swiss {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_swiss(&address, &slug).await;
}

// The Swiss ---------------------------------------------------------------------------------------

/// Checks what the Swiss answered is called.
///
/// # Panics
///
/// Where it is called another name, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the Swiss answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.swiss_page().swiss.name, name);
}

/// Checks the Swiss answered has a maximum of `hoops`.
///
/// # Panics
///
/// Where it has another maximum, or none, or no Swiss's page was answered.
#[then(expr = "the Swiss answered has a maximum of {int} hoops")]
fn maximum_of(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.swiss_page().swiss.maximum_hoops, Some(hoops));
}

/// Checks the Swiss answered has no maximum number of hoops.
///
/// # Panics
///
/// Where it has one, or no Swiss's page was answered.
#[then(expr = "the Swiss answered has no maximum number of hoops")]
fn no_maximum(world: &mut Accounts) {
    assert_eq!(world.swiss_page().swiss.maximum_hoops, None);
}

/// Checks the usual maximum number of hoops the Swiss is answered with.
///
/// # Panics
///
/// Where it is answered with another, or no Swiss's page was answered.
#[then(expr = "the Swiss answered has the usual of {int} hoops")]
fn usual(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.swiss_page().usual_maximum_hoops, hoops);
}

/// Checks the Swiss answered is played as Advantage.
///
/// # Panics
///
/// Where it is not, or no Swiss's page was answered.
#[then(expr = "the Swiss answered is played as Advantage")]
fn advantage(world: &mut Accounts) {
    assert!(world.swiss_page().swiss.advantage);
}

/// Checks the Swiss answered is not played as Advantage.
///
/// # Panics
///
/// Where it is, or no Swiss's page was answered.
#[then(expr = "the Swiss answered is not played as Advantage")]
fn not_advantage(world: &mut Accounts) {
    assert!(!world.swiss_page().swiss.advantage);
}

// Its players, in its order -----------------------------------------------------------------------

/// Checks the player of the Swiss answered at the place `ordinal`.
///
/// # Panics
///
/// Where another player is answered there, or none; `ordinal` is no place from first to fifth; or
/// no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the Swiss answered is {string}")]
fn player_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world
            .swiss_page()
            .players
            .get(place(&ordinal))
            .map(|player| player.player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks where the player of the Swiss `name` is answered as found.
///
/// # Panics
///
/// Where they are found at another address, no player called `name` is answered, or no Swiss's page
/// was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered as found at {string}")]
fn found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_of_the_swiss(&name).player.address, address);
}

/// Checks the player of the Swiss `name` is answered as withdrawn.
///
/// # Panics
///
/// Where they are not, no player called `name` is answered, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered as withdrawn")]
fn withdrawn(world: &mut Accounts, name: String) {
    assert!(world.player_of_the_swiss(&name).withdrawn);
}

/// Checks the player of the Swiss `name` is not answered as withdrawn.
///
/// # Panics
///
/// Where they are, no player called `name` is answered, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is not answered as withdrawn")]
fn not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.player_of_the_swiss(&name).withdrawn);
}

// Their totals ------------------------------------------------------------------------------------

/// Checks how many games the player of the Swiss `name` is answered as having played.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no Swiss's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered with {int} game(s) played")]
fn games_played(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).games_played, count);
}

/// Checks how many games the player of the Swiss `name` is answered as having won.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no Swiss's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered with {int} game(s) won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).games_won, count);
}

/// Checks the net hoops the player of the Swiss `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no Swiss's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered with net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).net_hoops, count);
}

// Their results -----------------------------------------------------------------------------------

/// Checks how many results the player of the Swiss `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no Swiss's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the Swiss {string} is answered with {int} result(s)")]
fn so_many_results(world: &mut Accounts, name: String, count: usize) {
    assert_eq!(world.player_of_the_swiss(&name).results.len(), count);
}

/// Checks who the result at the place `ordinal` of the player of the Swiss `name` was against.
///
/// # Panics
///
/// Where it was against another player; or where `name` has no result answered at the place
/// `ordinal`, `ordinal` is no place from first to fifth, no player called `name` is answered, or no
/// Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was against {string}")]
fn against(world: &mut Accounts, ordinal: String, name: String, opponent: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).opponent_name,
        opponent
    );
}

/// Checks where the opponent in the result at the place `ordinal` of the player of the Swiss `name`
/// is found.
///
/// # Panics
///
/// Where they are found at another address; or where `name` has no result answered at the place
/// `ordinal`, `ordinal` is no place from first to fifth, no player called `name` is answered, or no
/// Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the {word} result of the player of the Swiss {string} was against a player found at {string}"
)]
fn against_found_at(world: &mut Accounts, ordinal: String, name: String, address: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).opponent_address,
        address
    );
}

/// Checks the result at the place `ordinal` of the player of the Swiss `name` was won.
///
/// # Panics
///
/// Where it was lost or drawn; or where `name` has no result answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, no player called `name` is answered, or no Swiss's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was won")]
fn result_won(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Won
    );
}

/// Checks the result at the place `ordinal` of the player of the Swiss `name` was lost.
///
/// # Panics
///
/// Where it was won or drawn; or where `name` has no result answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, no player called `name` is answered, or no Swiss's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was lost")]
fn result_lost(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Lost
    );
}

/// Checks the result at the place `ordinal` of the player of the Swiss `name` was drawn.
///
/// # Panics
///
/// Where it was won or lost; or where `name` has no result answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, no player called `name` is answered, or no Swiss's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was drawn")]
fn result_drawn(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Drawn
    );
}

/// Checks the margin of the result at the place `ordinal` of the player of the Swiss `name`.
///
/// # Panics
///
/// Where it had another margin; or where `name` has no result answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, no player called `name` is answered, or no Swiss's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} had a margin of {int}")]
fn margin(world: &mut Accounts, ordinal: String, name: String, by: i64) {
    assert_eq!(world.result_of_the_swiss(&ordinal, &name).margin, by);
}

/// Checks the peeling of the result at the place `ordinal` of the player of the Swiss `name`.
///
/// # Panics
///
/// Where it was peeled otherwise; or where `name` has no result answered at the place `ordinal`,
/// `ordinal` is no place from first to fifth, no player called `name` is answered, or no Swiss's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was peeled {string}")]
fn peeled(world: &mut Accounts, ordinal: String, name: String, peeling: String) {
    assert_eq!(world.result_of_the_swiss(&ordinal, &name).peeling, peeling);
}

/// Checks the result at the place `ordinal` of the player of the Swiss `name` was withdrawn.
///
/// # Panics
///
/// Where it was not; or where `name` has no result answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, no player called `name` is answered, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was withdrawn")]
fn result_withdrawn(world: &mut Accounts, ordinal: String, name: String) {
    assert!(world.result_of_the_swiss(&ordinal, &name).withdrawn);
}

/// Checks the result at the place `ordinal` of the player of the Swiss `name` was not withdrawn.
///
/// # Panics
///
/// Where it was; or where `name` has no result answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, no player called `name` is answered, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result of the player of the Swiss {string} was not withdrawn")]
fn result_not_withdrawn(world: &mut Accounts, ordinal: String, name: String) {
    assert!(!world.result_of_the_swiss(&ordinal, &name).withdrawn);
}

// Ranked ------------------------------------------------------------------------------------------

/// Checks the player of the Swiss ranked at the place `ordinal`.
///
/// # Panics
///
/// Where another player is ranked there, or none; `ordinal` is no place from first to fifth; or no
/// Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the Swiss ranked is {string}")]
fn ranked(world: &mut Accounts, ordinal: String, name: String) {
    let page = world.swiss_page();
    let id = page
        .ranked
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} player is ranked."));
    assert_eq!(
        page.players
            .iter()
            .find(|player| player.id == *id)
            .map(|player| player.player.name.as_str()),
        Some(name.as_str())
    );
}

// Its games ---------------------------------------------------------------------------------------

/// Checks who won the game of the Swiss answered at the place `ordinal`.
///
/// # Panics
///
/// Where another player won it, no game is answered at the place `ordinal`, `ordinal` is no place
/// from first to fifth, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the Swiss answered was won by {string}")]
fn won_by(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(world.game_of_the_swiss(&ordinal).winner.name, name);
}

/// Checks the game of the Swiss answered at the place `ordinal` was withdrawn.
///
/// # Panics
///
/// Where it was not, no game is answered at the place `ordinal`, `ordinal` is no place from first
/// to fifth, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the Swiss answered was withdrawn")]
fn game_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_swiss(&ordinal).withdrawn);
}

/// Checks when the game of the Swiss answered at the place `ordinal` was added.
///
/// # Panics
///
/// Where it was added at another moment, `at` cannot be read as a moment, no game is answered at
/// the place `ordinal`, `ordinal` is no place from first to fifth, or no Swiss's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the Swiss answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_of_the_swiss(&ordinal).added_at, moment(&at));
}
