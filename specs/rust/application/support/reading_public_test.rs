// The steps of reading a test's page, over the world of the application's features about accounts
// and tournaments: askings sent through the mediator the application's tournaments are stood up
// in, by the tournament's address and the test's slug, with nobody signed in, and what they
// answered: its teams, its matches, sides and games by their places, and its games by their place
// in the list. What every page says of its tournament is in reading_tournament_pages.rs. Included
// by the steps of reading a tournament's test.
use croquetscores_application::operations::tournaments::public_test_of_tournament::{
    GameOfTest, GameOfTestMatch, MatchOfTest, PublicTestOfTournament, TeamOfTest, TestToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    async fn read_the_test(&mut self, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicTestOfTournament {
                website: "croquetscores.com".to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    fn test_page(&self) -> &TestToRead {
        self.page_answered_as::<TestToRead>()
    }

    fn team_of_the_test(&self, which: &str) -> &TeamOfTest {
        &self.test_page().test.teams[place(which)]
    }

    fn match_of_the_test(&self, which: &str) -> &MatchOfTest {
        self.test_page()
            .matches
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} match of the test is answered."))
    }

    fn game_of_the_match(&self, game: &str, which: &str) -> &GameOfTestMatch {
        self.match_of_the_test(which)
            .games
            .get(place(game))
            .unwrap_or_else(|| panic!("The {which} match has no {game} game answered."))
    }

    fn game_of_the_test(&self, which: &str) -> &GameOfTest {
        self.test_page()
            .games
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} game of the test is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

#[when(expr = "the test {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_test(&address, &slug).await;
}

// The test and its teams --------------------------------------------------------------------------

#[then(expr = "the {word} team of the test answered is {string}")]
fn team_is(world: &mut Accounts, which: String, short_name: String) {
    assert_eq!(world.team_of_the_test(&which).short_name, short_name);
}

#[then(expr = "the {word} team of the test answered is called {string}")]
fn team_called(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.team_of_the_test(&which).name, name);
}

#[then(expr = "the test answered is the best of {int}")]
fn best_of(world: &mut Accounts, games: u32) {
    assert_eq!(world.test_page().test.best_of, games);
}

#[then(expr = "the {word} team of the test is answered with {int} match(es)")]
fn team_matches(world: &mut Accounts, which: String, count: usize) {
    assert_eq!(world.team_of_the_test(&which).matches, count);
}

#[then(expr = "the {word} team of the test is answered with {int} game(s)")]
fn team_games(world: &mut Accounts, which: String, count: usize) {
    assert_eq!(world.team_of_the_test(&which).games, count);
}

#[then(expr = "the {word} team of the test is answered with {int} hoops")]
fn team_hoops(world: &mut Accounts, which: String, count: u64) {
    assert_eq!(world.team_of_the_test(&which).hoops, count);
}

// Its matches -------------------------------------------------------------------------------------

#[then(expr = "{int} match(es) of the test is/are answered")]
fn so_many_matches(world: &mut Accounts, count: usize) {
    assert_eq!(world.test_page().matches.len(), count);
}

#[then(expr = "the {word} side of the {word} match of the test answered is {string}")]
fn side_is(world: &mut Accounts, side: String, which: String, name: String) {
    assert_eq!(world.match_of_the_test(&which).sides[place(&side)], name);
}

#[then(
    expr = "the {word} side of the {word} match of the test answered is kept as the team player {string} is"
)]
async fn side_kept_as(world: &mut Accounts, side: String, which: String, name: String) {
    let tournament = world.the_tournament().await;
    let id = tournament
        .teams()
        .into_iter()
        .flat_map(|team| team.players())
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("No team of the tournament has a player called {name}."))
        .id()
        .value()
        .to_owned();
    assert_eq!(world.match_of_the_test(&which).player_ids[place(&side)], id);
}

#[then(
    expr = "the {word} side scored {string} in the {word} game of the {word} match of the test answered"
)]
fn side_scored(world: &mut Accounts, side: String, score: String, game: String, which: String) {
    assert_eq!(
        world.game_of_the_match(&game, &which).scores[place(&side)],
        score
    );
}

#[then(
    expr = "the {word} game of the {word} match of the test answered was won by the {word} side"
)]
fn match_game_won_by(world: &mut Accounts, game: String, which: String, side: String) {
    assert_eq!(
        world.game_of_the_match(&game, &which).winner,
        Some(place(&side))
    );
}

#[then(expr = "the {word} game of the {word} match of the test answered was won by neither side")]
fn match_game_drawn(world: &mut Accounts, game: String, which: String) {
    assert_eq!(world.game_of_the_match(&game, &which).winner, None);
}

#[then(expr = "the {word} match of the test answered was won by its {word} side")]
fn match_won_by(world: &mut Accounts, which: String, side: String) {
    assert_eq!(world.match_of_the_test(&which).winner, Some(place(&side)));
}

// A match not yet decided and one shared are both answered with no winner, as a page shows
// neither side as having won.
#[then(expr = "the {word} match of the test answered is not yet decided")]
fn match_undecided(world: &mut Accounts, which: String) {
    assert_eq!(world.match_of_the_test(&which).winner, None);
}

#[then(expr = "the {word} match of the test answered was won by neither side")]
fn match_shared(world: &mut Accounts, which: String) {
    assert_eq!(world.match_of_the_test(&which).winner, None);
}

// Its games ---------------------------------------------------------------------------------------

#[then(expr = "{int} game(s) of the test is/are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.test_page().games.len(), count);
}

#[then(expr = "the {word} game of the test answered was won by {string}")]
fn won_by(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.game_of_the_test(&which).winner.name, name);
}

#[then(expr = "the {word} game of the test answered was lost by {string}")]
fn lost_by(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.game_of_the_test(&which).loser.name, name);
}

#[then(expr = "the {word} game of the test answered has the winner's score {string}")]
fn winner_score(world: &mut Accounts, which: String, score: String) {
    assert_eq!(world.game_of_the_test(&which).winner_score, score);
}

#[then(expr = "the {word} game of the test answered has the loser's score {string}")]
fn loser_score(world: &mut Accounts, which: String, score: String) {
    assert_eq!(world.game_of_the_test(&which).loser_score, score);
}

#[then(expr = "the {word} game of the test answered was drawn")]
fn drawn(world: &mut Accounts, which: String) {
    assert!(world.game_of_the_test(&which).drawn);
}

#[then(expr = "the {word} game of the test answered was not drawn")]
fn not_drawn(world: &mut Accounts, which: String) {
    assert!(!world.game_of_the_test(&which).drawn);
}

#[then(expr = "the {word} game of the test answered was won by a player representing {string}")]
fn winner_representing(world: &mut Accounts, which: String, team: String) {
    assert_eq!(
        world.game_of_the_test(&which).winner.representing,
        Some(team)
    );
}

#[then(expr = "the {word} game of the test answered was lost by a player representing {string}")]
fn loser_representing(world: &mut Accounts, which: String, team: String) {
    assert_eq!(
        world.game_of_the_test(&which).loser.representing,
        Some(team)
    );
}

#[then(expr = "the {word} game of the test answered was won by a player flying the flag {string}")]
fn winner_flying(world: &mut Accounts, which: String, flag: String) {
    assert_eq!(world.game_of_the_test(&which).winner.flag, Some(flag));
}

#[then(expr = "the {word} game of the test answered was won by a player flying no flag")]
fn winner_flying_none(world: &mut Accounts, which: String) {
    assert_eq!(world.game_of_the_test(&which).winner.flag, None);
}

#[then(expr = "the {word} game of the test answered was won by a player found at {string}")]
fn winner_found_at(world: &mut Accounts, which: String, address: String) {
    assert_eq!(world.game_of_the_test(&which).winner.address, address);
}

#[then(expr = "the {word} game of the test answered was added at {string}")]
fn added_at(world: &mut Accounts, which: String, at: String) {
    assert_eq!(world.game_of_the_test(&which).added_at, moment(&at));
}
