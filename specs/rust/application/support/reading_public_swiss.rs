// The steps of reading a Swiss's page, over the world of the application's features about accounts
// and tournaments: askings sent through the mediator the application's tournaments are stood up in,
// by the tournament's address and the Swiss's slug, with nobody signed in, and what they answered,
// each player named by what the tournament calls them and each game and result by its place in
// the list. What every page says of its tournament is in reading_tournament_pages.rs. Included by
// the steps of reading a tournament's Swiss.
use croquetscores_application::operations::tournaments::public_player_of_tournament::GameResult;
use croquetscores_application::operations::tournaments::public_swiss_of_tournament::{
    GameOfSwiss, PlayerOfSwiss, PublicSwissOfTournament, ResultOfSwiss, SwissToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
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

    fn swiss_page(&self) -> &SwissToRead {
        self.page_answered_as::<SwissToRead>()
    }

    fn player_of_the_swiss(&self, name: &str) -> &PlayerOfSwiss {
        self.swiss_page()
            .players
            .iter()
            .find(|player| player.player.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    fn result_of_the_swiss(&self, ordinal: &str, name: &str) -> &ResultOfSwiss {
        self.player_of_the_swiss(name)
            .results
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("{name} has no {ordinal} result."))
    }

    fn game_of_the_swiss(&self, ordinal: &str) -> &GameOfSwiss {
        self.swiss_page()
            .games
            .get(place(ordinal))
            .unwrap_or_else(|| panic!("No {ordinal} game is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the Swiss {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_swiss(&address, &slug).await;
}

// The Swiss ---------------------------------------------------------------------------------------

#[then(expr = "the Swiss answered is called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.swiss_page().swiss.name, name);
}

#[then(expr = "the Swiss answered has a maximum of {int} hoops")]
fn maximum_of(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.swiss_page().swiss.maximum_hoops, Some(hoops));
}

#[then(expr = "the Swiss answered has no maximum number of hoops")]
fn no_maximum(world: &mut Accounts) {
    assert_eq!(world.swiss_page().swiss.maximum_hoops, None);
}

#[then(expr = "the Swiss answered has the usual of {int} hoops")]
fn usual(world: &mut Accounts, hoops: u32) {
    assert_eq!(world.swiss_page().usual_maximum_hoops, hoops);
}

#[then(expr = "the Swiss answered is played as Advantage")]
fn advantage(world: &mut Accounts) {
    assert!(world.swiss_page().swiss.advantage);
}

#[then(expr = "the Swiss answered is not played as Advantage")]
fn not_advantage(world: &mut Accounts) {
    assert!(!world.swiss_page().swiss.advantage);
}

// Its players, in its order -----------------------------------------------------------------------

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

#[then(expr = "the player of the Swiss {string} is answered as found at {string}")]
fn found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_of_the_swiss(&name).player.address, address);
}

#[then(expr = "the player of the Swiss {string} is answered as withdrawn")]
fn withdrawn(world: &mut Accounts, name: String) {
    assert!(world.player_of_the_swiss(&name).withdrawn);
}

#[then(expr = "the player of the Swiss {string} is not answered as withdrawn")]
fn not_withdrawn(world: &mut Accounts, name: String) {
    assert!(!world.player_of_the_swiss(&name).withdrawn);
}

// Their totals ------------------------------------------------------------------------------------

#[then(expr = "the player of the Swiss {string} is answered with {int} game(s) played")]
fn games_played(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).games_played, count);
}

#[then(expr = "the player of the Swiss {string} is answered with {int} game(s) won")]
fn games_won(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).games_won, count);
}

#[then(expr = "the player of the Swiss {string} is answered with net hoops of {int}")]
fn net_hoops(world: &mut Accounts, name: String, count: i64) {
    assert_eq!(world.player_of_the_swiss(&name).net_hoops, count);
}

// Their results -----------------------------------------------------------------------------------

#[then(expr = "the player of the Swiss {string} is answered with {int} result(s)")]
fn so_many_results(world: &mut Accounts, name: String, count: usize) {
    assert_eq!(world.player_of_the_swiss(&name).results.len(), count);
}

#[then(expr = "the {word} result of the player of the Swiss {string} was against {string}")]
fn against(world: &mut Accounts, ordinal: String, name: String, opponent: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).opponent_name,
        opponent
    );
}

#[then(
    expr = "the {word} result of the player of the Swiss {string} was against a player found at {string}"
)]
fn against_found_at(world: &mut Accounts, ordinal: String, name: String, address: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).opponent_address,
        address
    );
}

#[then(expr = "the {word} result of the player of the Swiss {string} was won")]
fn result_won(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Won
    );
}

#[then(expr = "the {word} result of the player of the Swiss {string} was lost")]
fn result_lost(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Lost
    );
}

#[then(expr = "the {word} result of the player of the Swiss {string} was drawn")]
fn result_drawn(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(
        world.result_of_the_swiss(&ordinal, &name).outcome,
        GameResult::Drawn
    );
}

#[then(expr = "the {word} result of the player of the Swiss {string} had a margin of {int}")]
fn margin(world: &mut Accounts, ordinal: String, name: String, by: i64) {
    assert_eq!(world.result_of_the_swiss(&ordinal, &name).margin, by);
}

#[then(expr = "the {word} result of the player of the Swiss {string} was peeled {string}")]
fn peeled(world: &mut Accounts, ordinal: String, name: String, peeling: String) {
    assert_eq!(world.result_of_the_swiss(&ordinal, &name).peeling, peeling);
}

#[then(expr = "the {word} result of the player of the Swiss {string} was withdrawn")]
fn result_withdrawn(world: &mut Accounts, ordinal: String, name: String) {
    assert!(world.result_of_the_swiss(&ordinal, &name).withdrawn);
}

#[then(expr = "the {word} result of the player of the Swiss {string} was not withdrawn")]
fn result_not_withdrawn(world: &mut Accounts, ordinal: String, name: String) {
    assert!(!world.result_of_the_swiss(&ordinal, &name).withdrawn);
}

// Ranked ------------------------------------------------------------------------------------------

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

#[then(expr = "the {word} game of the Swiss answered was won by {string}")]
fn won_by(world: &mut Accounts, ordinal: String, name: String) {
    assert_eq!(world.game_of_the_swiss(&ordinal).winner.name, name);
}

#[then(expr = "the {word} game of the Swiss answered was withdrawn")]
fn game_withdrawn(world: &mut Accounts, ordinal: String) {
    assert!(world.game_of_the_swiss(&ordinal).withdrawn);
}

#[then(expr = "the {word} game of the Swiss answered was added at {string}")]
fn added_at(world: &mut Accounts, ordinal: String, at: String) {
    assert_eq!(world.game_of_the_swiss(&ordinal).added_at, moment(&at));
}
