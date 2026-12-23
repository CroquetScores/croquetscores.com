//! The steps of reading a block's page, over the world of the application's features about accounts
//! and tournaments: askings sent through the mediator the application's tournaments are stood up
//! in, by the tournament's address and the block's slug, with nobody signed in, and what they
//! answered, each player named by what the tournament calls them and each game by its place in the
//! list. What every page says of its tournament is in `reading_tournament_pages.rs`. Included by
//! the steps of reading a tournament's block.
use croquetscores_application::operations::tournaments::its_competitions::placings_of_block::TellsApartBy;
use croquetscores_application::operations::tournaments::public_pages::public_block_of_tournament::{
    BlockToRead, GameOfBlock, PlayerOfBlock, PublicBlockOfTournament,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the block at `slug` of the tournament at `address`, keeping what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_block(&mut self, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicBlockOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The block's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a block's.
    fn block_page(&self) -> &BlockToRead {
        self.page_answered_as::<BlockToRead>()
    }

    /// The player of the block answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` is answered, or no block's page was answered.
    fn player_of_the_block(&self, name: &str) -> &PlayerOfBlock {
        self.block_page()
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    /// What the block's games and its ranking name a player by, as the player answered.
    ///
    /// # Panics
    ///
    /// Where no block's page was answered.
    fn named_in_the_block(&self, id: &str) -> &str {
        self.block_page()
            .players
            .iter()
            .find(|player| player.id == id)
            .map_or("nobody answered", |player| player.name.as_str())
    }

    /// The game of the block answered at the place `ordinal`.
    ///
    /// # Panics
    ///
    /// Where no game is answered there, `ordinal` is no place from first to fifth, or no block's
    /// page was answered.
    fn game_of_the_block(&self, ordinal: &str) -> &GameOfBlock {
        self.block_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the block at `slug` of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the block {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_block(&address, &slug).await;
}

// The block ---------------------------------------------------------------------------------------

/// Checks what the block answered is called.
///
/// # Panics
///
/// Where it is called another name, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the block answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.block_page().block.name, name);
}

/// Checks how many games the block answered is the best of.
///
/// # Panics
///
/// Where it is the best of another number, or no block's page was answered.
#[then(expr = "the block answered is the best of {int}")]
fn best_of(world: &mut Accounts, games: u32) {
    assert_eq!(world.block_page().block.best_of, games);
}

/// Checks how many rounds the block answered is played in.
///
/// # Panics
///
/// Where it is played in another number, or no block's page was answered.
#[then(expr = "the block answered is played in {int} round(s)")]
fn played_in(world: &mut Accounts, rounds: u32) {
    assert_eq!(world.block_page().block.rounds, rounds);
}

/// Checks the block answered has a maximum of `hoops`.
///
/// # Panics
///
/// Where it has another maximum, or none, or no block's page was answered.
#[then(expr = "the block answered has a maximum of {int} hoops")]
fn maximum_of(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.block_page().block.maximum_hoops, Some(hoops));
}

/// Checks the block answered has no maximum number of hoops.
///
/// # Panics
///
/// Where it has one, or no block's page was answered.
#[then(expr = "the block answered has no maximum number of hoops")]
fn no_maximum(world: &mut Accounts) {
    assert_eq!(world.block_page().block.maximum_hoops, None);
}

/// Checks the block answered is played as Advantage.
///
/// # Panics
///
/// Where it is not, or no block's page was answered.
#[then(expr = "the block answered is played as Advantage")]
fn advantage(world: &mut Accounts) {
    assert!(world.block_page().block.advantage);
}

/// Checks the block answered is not played as Advantage.
///
/// # Panics
///
/// Where it is, or no block's page was answered.
#[then(expr = "the block answered is not played as Advantage")]
fn not_advantage(world: &mut Accounts) {
    assert!(!world.block_page().block.advantage);
}

/// Checks the tie break the block is answered with.
///
/// # Panics
///
/// Where it is answered with another, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the block is answered with the tie break {string}")]
fn tie_break(world: &mut Accounts, code: String) {
    assert_eq!(world.block_page().block.tie_break, code);
}

/// Checks the block is answered with players level on matches won.
///
/// # Panics
///
/// Where it is not, or no block's page was answered.
#[then(expr = "the block is answered with players level on matches won")]
fn level(world: &mut Accounts) {
    assert!(world.block_page().block.level_on_matches_won);
}

/// Checks the block is answered with no players level on matches won.
///
/// # Panics
///
/// Where it is answered with some, or no block's page was answered.
#[then(expr = "the block is answered with no players level on matches won")]
fn none_level(world: &mut Accounts) {
    assert!(!world.block_page().block.level_on_matches_won);
}

/// Checks what tells the block's players apart at the place `ordinal`.
///
/// # Panics
///
/// Where another thing is answered there, or nothing; `what` is not net games, net hoops or who
/// beat who; `ordinal` is no place from first to fifth; or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} thing that tells the block's players apart is answered as {string}")]
fn tells_apart_by(world: &mut Accounts, ordinal: String, what: String) {
    let by = match what.as_str() {
        "net games" => TellsApartBy::NetGames,
        "net hoops" => TellsApartBy::NetHoops,
        "who beat who" => TellsApartBy::WhoBeatWho,
        other => panic!("{other} tells nobody apart."),
    };
    assert_eq!(
        world.block_page().block.tells_apart_by.get(place(&ordinal)),
        Some(&by)
    );
}

// Its players, in its order -----------------------------------------------------------------------

/// Checks how many players of the block are answered.
///
/// # Panics
///
/// Where another number are, or no block's page was answered.
#[then(expr = "{int} players of the block are answered")]
fn so_many_players(world: &mut Accounts, count: usize) {
    assert_eq!(world.block_page().players.len(), count);
}

/// Checks the player of the block answered at the place `ordinal`.
///
/// # Panics
///
/// Where another player is answered there, or none; `ordinal` is no place from first to fifth; or
/// no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the block answered is {string}")]
fn player_in_place(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world
            .block_page()
            .players
            .get(place(&ordinal))
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks the player of the block `name` is answered as withdrawn.
///
/// # Panics
///
/// Where they are not, no player called `name` is answered, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered as withdrawn")]
fn withdrawn(world: &mut Accounts, name: String) {
    assert!(world.player_of_the_block(&name).withdrawn);
}

/// Checks the player of the block `name` is not answered as withdrawn.
///
/// # Panics
///
/// Where they are, no player called `name` is answered, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is not answered as withdrawn")]
fn not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.player_of_the_block(&name).withdrawn);
}

/// Checks where the player of the block `name` is answered as found.
///
/// # Panics
///
/// Where they are answered as found at another address, no player called `name` is answered, or no
/// block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered as found at {string}")]
fn found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_of_the_block(&name).address, address);
}

// Their totals ------------------------------------------------------------------------------------

/// Checks the matches won the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no block's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with {int} match(es) won")]
fn matches_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).matches_won, count);
}

/// Checks the matches lost the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no block's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with {int} match(es) lost")]
fn matches_lost(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).matches_lost, count);
}

/// Checks the games won the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no block's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with {int} game(s) won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).games_won, count);
}

/// Checks the net games the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no block's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with net games of {int}")]
fn net_games(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).net_games, count);
}

/// Checks the net hoops the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another number is answered, no player called `name` is answered, or no block's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).net_hoops, count);
}

// What is carried forward -------------------------------------------------------------------------

/// Checks what the player of the block `name` is answered as carrying forward in the count called
/// `count`: the number `carried`, or nothing where it is "no".
///
/// # Panics
///
/// Where another number is answered, or a number where nothing is wanted or nothing where one is;
/// no player called `name` is answered; or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player of the block "([^"]*)" is answered as carrying forward (-?\d+|no) (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
fn carrying_forward(world: &mut Accounts, name: String, carried: String, count: String) {
    let given = world.player_of_the_block(&name).carried;
    let answered = match count.as_str() {
        "match wins" => given.match_wins,
        "match losses" => given.match_losses,
        "game wins" => given.game_wins,
        "game losses" => given.game_losses,
        "hoops for" => given.hoops_for,
        "hoops against" => given.hoops_against,
        "net SF%" => given.net_sf,
        other => panic!("{other} is not a count a carry forward has"),
    };
    let wanted = (carried != "no").then(|| carried.parse::<i64>().expect("a whole number"));
    assert_eq!(answered, wanted);
}

// Ranked and placed -------------------------------------------------------------------------------

/// Checks the player of the block ranked at the place `ordinal`.
///
/// # Panics
///
/// Where another player is ranked there, or none; `ordinal` is no place from first to fifth; or no
/// block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} player of the block ranked is {string}")]
fn ranked(world: &mut Accounts, ordinal: String, name: String) {
    let id = world
        .block_page()
        .ranked
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} player is ranked."));
    assert_eq!(world.named_in_the_block(id), name);
}

/// Checks the place the player of the block `name` is answered with.
///
/// # Panics
///
/// Where another place is answered, or none; no player called `name` is answered; or no block's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with the place {int}")]
fn placed(world: &mut Accounts, name: String, at: usize) {
    assert_eq!(
        world
            .player_of_the_block(&name)
            .placing
            .map(|placing| placing.place),
        Some(at)
    );
}

/// Checks the place of the player of the block `name` is answered as shared.
///
/// # Panics
///
/// Where it is not shared, or they have no place; no player called `name` is answered; or no
/// block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with a place that is shared")]
fn shared(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .player_of_the_block(&name)
            .placing
            .map(|placing| placing.shared),
        Some(true)
    );
}

/// Checks the place of the player of the block `name` is answered as not shared.
///
/// # Panics
///
/// Where it is shared, or they have no place; no player called `name` is answered; or no block's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with a place that is not shared")]
fn not_shared(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .player_of_the_block(&name)
            .placing
            .map(|placing| placing.shared),
        Some(false)
    );
}

/// Checks the player of the block `name` is answered with no place.
///
/// # Panics
///
/// Where they have one, no player called `name` is answered, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player of the block {string} is answered with no place")]
fn no_place(world: &mut Accounts, name: String) {
    assert_eq!(world.player_of_the_block(&name).placing, None);
}

// Its games ---------------------------------------------------------------------------------------

/// Checks how many games of the block are answered.
///
/// # Panics
///
/// Where another number are, or no block's page was answered.
#[then(expr = "{int} games of the block are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.block_page().games.len(), count);
}

/// Checks who the game of the block at the place `ordinal` was won by.
///
/// # Panics
///
/// Where it was won by another player, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was won by {string}")]
fn won_by(world: &mut Accounts, ordinal: String, name: String) {
    let winner = world.game_of_the_block(&ordinal).winner.clone();
    assert_eq!(world.named_in_the_block(&winner), name);
}

/// Checks who the game of the block at the place `ordinal` was lost by.
///
/// # Panics
///
/// Where it was lost by another player, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was lost by {string}")]
fn lost_by(world: &mut Accounts, ordinal: String, name: String) {
    let loser = world.game_of_the_block(&ordinal).loser.clone();
    assert_eq!(world.named_in_the_block(&loser), name);
}

/// Checks the winner's score of the game of the block at the place `ordinal`.
///
/// # Panics
///
/// Where another score is answered, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered has the winner's score {string}")]
fn winners_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_of_the_block(&ordinal).winner_score, score);
}

/// Checks the loser's score of the game of the block at the place `ordinal`.
///
/// # Panics
///
/// Where another score is answered, no game is answered at the place `ordinal`, `ordinal` is no
/// place from first to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered has the loser's score {string}")]
fn losers_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_of_the_block(&ordinal).loser_score, score);
}

/// Checks when the game of the block at the place `ordinal` was added.
///
/// # Panics
///
/// Where it was added at another moment, `at` cannot be read as a moment, no game is answered at
/// the place `ordinal`, `ordinal` is no place from first to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_of_the_block(&ordinal).added_at, moment(&at));
}

/// Checks the game of the block at the place `ordinal` was drawn.
///
/// # Panics
///
/// Where it was not, no game is answered at the place `ordinal`, `ordinal` is no place from first
/// to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_block(&ordinal).drawn);
}

/// Checks the game of the block at the place `ordinal` was withdrawn.
///
/// # Panics
///
/// Where it was not, no game is answered at the place `ordinal`, `ordinal` is no place from first
/// to fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was withdrawn")]
fn game_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_block(&ordinal).withdrawn);
}

/// Checks the game of the block at the place `ordinal` was not withdrawn.
///
/// # Panics
///
/// Where it was, no game is answered at the place `ordinal`, `ordinal` is no place from first to
/// fifth, or no block's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the block answered was not withdrawn")]
fn game_not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_of_the_block(&ordinal).withdrawn);
}
