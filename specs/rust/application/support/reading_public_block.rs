// The steps of reading a block's page, over the world of the application's features about accounts
// and tournaments: askings sent through the mediator the application's tournaments are stood up in,
// by the tournament's address and the block's slug, with nobody signed in, and what they answered,
// each player named by what the tournament calls them and each game by its place in the list. What
// every page says of its tournament is in reading_tournament_pages.rs. Included by the steps of
// reading a tournament's block.
use croquetscores_application::operations::tournaments::placings_of_block::TellsApartBy;
use croquetscores_application::operations::tournaments::public_block_of_tournament::{
    BlockToRead, GameOfBlock, PlayerOfBlock, PublicBlockOfTournament,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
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

    fn block_page(&self) -> &BlockToRead {
        self.page_answered_as::<BlockToRead>()
    }

    fn player_of_the_block(&self, name: &str) -> &PlayerOfBlock {
        self.block_page()
            .players
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    // What the block's games and its ranking name a player by, as the player answered.
    fn named_in_the_block(&self, id: &str) -> &str {
        self.block_page()
            .players
            .iter()
            .find(|player| player.id == id)
            .map_or("nobody answered", |player| player.name.as_str())
    }

    fn game_of_the_block(&self, ordinal: &str) -> &GameOfBlock {
        self.block_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the block {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_block(&address, &slug).await;
}

// The block ---------------------------------------------------------------------------------------

#[then(expr = "the block answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.block_page().block.name, name);
}

#[then(expr = "the block answered is the best of {int}")]
fn best_of(world: &mut Accounts, games: u32) {
    assert_eq!(world.block_page().block.best_of, games);
}

#[then(expr = "the block answered is played in {int} round(s)")]
fn played_in(world: &mut Accounts, rounds: u32) {
    assert_eq!(world.block_page().block.rounds, rounds);
}

#[then(expr = "the block answered has a maximum of {int} hoops")]
fn maximum_of(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.block_page().block.maximum_hoops, Some(hoops));
}

#[then(expr = "the block answered has no maximum number of hoops")]
fn no_maximum(world: &mut Accounts) {
    assert_eq!(world.block_page().block.maximum_hoops, None);
}

#[then(expr = "the block answered is played as Advantage")]
fn advantage(world: &mut Accounts) {
    assert!(world.block_page().block.advantage);
}

#[then(expr = "the block answered is not played as Advantage")]
fn not_advantage(world: &mut Accounts) {
    assert!(!world.block_page().block.advantage);
}

#[then(expr = "the block is answered with the tie break {string}")]
fn tie_break(world: &mut Accounts, code: String) {
    assert_eq!(world.block_page().block.tie_break, code);
}

#[then(expr = "the block is answered with players level on matches won")]
fn level(world: &mut Accounts) {
    assert!(world.block_page().block.level_on_matches_won);
}

#[then(expr = "the block is answered with no players level on matches won")]
fn none_level(world: &mut Accounts) {
    assert!(!world.block_page().block.level_on_matches_won);
}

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

#[then(expr = "{int} players of the block are answered")]
fn so_many_players(world: &mut Accounts, count: usize) {
    assert_eq!(world.block_page().players.len(), count);
}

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

#[then(expr = "the player of the block {string} is answered as withdrawn")]
fn withdrawn(world: &mut Accounts, name: String) {
    assert!(world.player_of_the_block(&name).withdrawn);
}

#[then(expr = "the player of the block {string} is not answered as withdrawn")]
fn not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.player_of_the_block(&name).withdrawn);
}

#[then(expr = "the player of the block {string} is answered as found at {string}")]
fn found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_of_the_block(&name).address, address);
}

// Their totals ------------------------------------------------------------------------------------

#[then(expr = "the player of the block {string} is answered with {int} match(es) won")]
fn matches_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).matches_won, count);
}

#[then(expr = "the player of the block {string} is answered with {int} match(es) lost")]
fn matches_lost(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).matches_lost, count);
}

#[then(expr = "the player of the block {string} is answered with {int} game(s) won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).games_won, count);
}

#[then(expr = "the player of the block {string} is answered with net games of {int}")]
fn net_games(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).net_games, count);
}

#[then(expr = "the player of the block {string} is answered with net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_block(&name).net_hoops, count);
}

// Ranked and placed -------------------------------------------------------------------------------

#[then(expr = "the {word} player of the block ranked is {string}")]
fn ranked(world: &mut Accounts, ordinal: String, name: String) {
    let id = world
        .block_page()
        .ranked
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} player is ranked."));
    assert_eq!(world.named_in_the_block(id), name);
}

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

#[then(expr = "the player of the block {string} is answered with no place")]
fn no_place(world: &mut Accounts, name: String) {
    assert_eq!(world.player_of_the_block(&name).placing, None);
}

// Its games ---------------------------------------------------------------------------------------

#[then(expr = "{int} games of the block are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.block_page().games.len(), count);
}

#[then(expr = "the {word} game of the block answered was won by {string}")]
fn won_by(world: &mut Accounts, ordinal: String, name: String) {
    let winner = world.game_of_the_block(&ordinal).winner.clone();
    assert_eq!(world.named_in_the_block(&winner), name);
}

#[then(expr = "the {word} game of the block answered was lost by {string}")]
fn lost_by(world: &mut Accounts, ordinal: String, name: String) {
    let loser = world.game_of_the_block(&ordinal).loser.clone();
    assert_eq!(world.named_in_the_block(&loser), name);
}

#[then(expr = "the {word} game of the block answered has the winner's score {string}")]
fn winners_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_of_the_block(&ordinal).winner_score, score);
}

#[then(expr = "the {word} game of the block answered has the loser's score {string}")]
fn losers_score(world: &mut Accounts, ordinal: String, score: String) {
    assert_eq!(world.game_of_the_block(&ordinal).loser_score, score);
}

#[then(expr = "the {word} game of the block answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_of_the_block(&ordinal).added_at, moment(&at));
}

#[then(expr = "the {word} game of the block answered was drawn")]
fn drawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_block(&ordinal).drawn);
}

#[then(expr = "the {word} game of the block answered was withdrawn")]
fn game_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_block(&ordinal).withdrawn);
}

#[then(expr = "the {word} game of the block answered was not withdrawn")]
fn game_not_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(!world.game_of_the_block(&ordinal).withdrawn);
}
