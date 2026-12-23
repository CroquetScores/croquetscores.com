//! The steps of reading a test's page, over the world of the application's features about accounts
//! and tournaments: askings sent through the mediator the application's tournaments are stood up
//! in, by the tournament's address and the test's slug, with nobody signed in, and what they
//! answered: its teams, its matches, sides and games by their places, and its games by their place
//! in the list. What every page says of its tournament is in `reading_tournament_pages.rs`.
//! Included by the steps of reading a tournament's test.
use croquetscores_application::operations::tournaments::public_pages::public_test_of_tournament::{
    GameOfTest, GameOfTestMatch, MatchOfTest, PublicTestOfTournament, TeamOfTest, TestToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks the mediator for the test found at `slug` in the tournament at `address`, and keeps
    /// what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or asking the mediator panics, as
    /// `Mediator::query` says.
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

    /// The test's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page read was another page.
    fn test_page(&self) -> &TestToRead {
        self.page_answered_as::<TestToRead>()
    }

    /// The team of the test answered at the place `which`.
    ///
    /// # Panics
    ///
    /// Where no test's page was answered, `which` is no place in a list, or the test has no team at
    /// that place.
    fn team_of_the_test(&self, which: &str) -> &TeamOfTest {
        &self.test_page().test.teams[place(which)]
    }

    /// The match of the test answered at the place `which`.
    ///
    /// # Panics
    ///
    /// Where no test's page was answered, `which` is no place in a list, or no match of the test is
    /// answered at that place.
    fn match_of_the_test(&self, which: &str) -> &MatchOfTest {
        self.test_page()
            .matches
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} match of the test is answered."))
    }

    /// The game at the place `game` of the match of the test answered at the place `which`.
    ///
    /// # Panics
    ///
    /// Where no match of the test is answered at the place `which`, as `match_of_the_test` says,
    /// `game` is no place in a list, or the match has no game answered at that place.
    fn game_of_the_match(&self, game: &str, which: &str) -> &GameOfTestMatch {
        self.match_of_the_test(which)
            .games
            .get(place(game))
            .unwrap_or_else(|| panic!("The {which} match has no {game} game answered."))
    }

    /// The game of the test's list answered at the place `which`.
    ///
    /// # Panics
    ///
    /// Where no test's page was answered, `which` is no place in a list, or no game of the test is
    /// answered at that place.
    fn game_of_the_test(&self, which: &str) -> &GameOfTest {
        self.test_page()
            .games
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} game of the test is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the test `slug` of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or asking the mediator panics, as
/// `Mediator::query` says.
#[when(expr = "the test {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world.read_the_test(&address, &slug).await;
}

// The test and its teams --------------------------------------------------------------------------

/// Checks the name a team of the test answered is known by for short.
///
/// # Panics
///
/// Where no team of the test is answered at the place `which`, as `team_of_the_test` says, or it is
/// known for short by another name.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the public test answered is {string}")]
fn team_is(world: &mut Accounts, which: String, short_name: String) {
    assert_eq!(world.team_of_the_test(&which).short_name, short_name);
}

/// Checks the name of a team of the test answered.
///
/// # Panics
///
/// Where no team of the test is answered at the place `which`, as `team_of_the_test` says, or it is
/// called something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the test answered is called {string}")]
fn team_called(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.team_of_the_test(&which).name, name);
}

/// Checks how many games the test answered is the best of.
///
/// # Panics
///
/// Where no test's page was answered, or the test is the best of another number.
#[then(expr = "the test answered is the best of {int}")]
fn best_of(world: &mut Accounts, games: u32) {
    assert_eq!(world.test_page().test.best_of, games);
}

/// Checks how many matches a team of the test is answered with.
///
/// # Panics
///
/// Where no team of the test is answered at the place `which`, as `team_of_the_test` says, or it is
/// answered with another number of matches.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the test is answered with {int} match(es)")]
fn team_matches(world: &mut Accounts, which: String, count: usize) {
    assert_eq!(world.team_of_the_test(&which).matches, count);
}

/// Checks how many games a team of the test is answered with.
///
/// # Panics
///
/// Where no team of the test is answered at the place `which`, as `team_of_the_test` says, or it is
/// answered with another number of games.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the test is answered with {int} game(s)")]
fn team_games(world: &mut Accounts, which: String, count: usize) {
    assert_eq!(world.team_of_the_test(&which).games, count);
}

/// Checks how many hoops a team of the test is answered with.
///
/// # Panics
///
/// Where no team of the test is answered at the place `which`, as `team_of_the_test` says, or it is
/// answered with another number of hoops.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} team of the test is answered with {int} hoops")]
fn team_hoops(world: &mut Accounts, which: String, count: u64) {
    assert_eq!(world.team_of_the_test(&which).hoops, count);
}

// Its matches -------------------------------------------------------------------------------------

/// Checks how many matches of the test are answered.
///
/// # Panics
///
/// Where no test's page was answered, or another number of matches are answered.
#[then(expr = "{int} match(es) of the test is/are answered")]
fn so_many_matches(world: &mut Accounts, count: usize) {
    assert_eq!(world.test_page().matches.len(), count);
}

/// Checks the name of a side of a match of the test answered.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, as `match_of_the_test` says, `side`
/// is no place in a list, the match has no side at that place, or the side is called something
/// else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} side of the {word} match of the test answered is {string}")]
fn side_is(world: &mut Accounts, side: String, which: String, name: String) {
    assert_eq!(world.match_of_the_test(&which).sides[place(&side)], name);
}

/// Checks a side of a match of the test answered is kept by the id of the team player called
/// `name`.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing keeps tournaments or nothing is kept of the
/// tournament, no team of it has a player called `name`, no match of the test is answered at the
/// place `which`, as `match_of_the_test` says, `side` is no place in a list, the match has no side
/// at that place, or the side is kept as another player.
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

/// Checks what a side scored in a game of a match of the test answered.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, or it has no game answered at the
/// place `game`, as `game_of_the_match` says, `side` is no place in a list, the game has no score
/// at that place, or the side scored something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the {word} side scored {string} in the {word} game of the {word} match of the test answered"
)]
fn side_scored(world: &mut Accounts, side: String, score: String, game: String, which: String) {
    assert_eq!(
        world.game_of_the_match(&game, &which).scores[place(&side)],
        score
    );
}

/// Checks which side won a game of a match of the test answered.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, or it has no game answered at the
/// place `game`, as `game_of_the_match` says, `side` is no place in a list, or the game was won by
/// the other side, or neither.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the {word} game of the {word} match of the test answered was won by the {word} side"
)]
fn match_game_won_by(world: &mut Accounts, game: String, which: String, side: String) {
    assert_eq!(
        world.game_of_the_match(&game, &which).winner,
        Some(place(&side))
    );
}

/// Checks a game of a match of the test answered was won by neither side.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, or it has no game answered at the
/// place `game`, as `game_of_the_match` says, or a side won it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the {word} match of the test answered was won by neither side")]
fn match_game_drawn(world: &mut Accounts, game: String, which: String) {
    assert_eq!(world.game_of_the_match(&game, &which).winner, None);
}

/// Checks which side won a match of the test answered.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, as `match_of_the_test` says, `side`
/// is no place in a list, or the match was won by the other side, or neither.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of the test answered was won by its {word} side")]
fn match_won_by(world: &mut Accounts, which: String, side: String) {
    assert_eq!(world.match_of_the_test(&which).winner, Some(place(&side)));
}

// A match not yet decided and one shared are both answered with no winner, as a page shows
// neither side as having won.
/// Checks a match of the test answered is not yet decided.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, as `match_of_the_test` says, or a
/// side won it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of the test answered is not yet decided")]
fn match_undecided(world: &mut Accounts, which: String) {
    assert_eq!(world.match_of_the_test(&which).winner, None);
}

/// Checks a match of the test answered was won by neither side.
///
/// # Panics
///
/// Where no match of the test is answered at the place `which`, as `match_of_the_test` says, or a
/// side won it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} match of the test answered was won by neither side")]
fn match_shared(world: &mut Accounts, which: String) {
    assert_eq!(world.match_of_the_test(&which).winner, None);
}

// Its games ---------------------------------------------------------------------------------------

/// Checks how many games of the test are answered.
///
/// # Panics
///
/// Where no test's page was answered, or another number of games are answered.
#[then(expr = "{int} game(s) of the test is/are answered")]
fn so_many_games(world: &mut Accounts, count: usize) {
    assert_eq!(world.test_page().games.len(), count);
}

/// Checks who won a game of the test answered.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or
/// someone else won it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was won by {string}")]
fn won_by(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.game_of_the_test(&which).winner.name, name);
}

/// Checks who lost a game of the test answered.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or
/// someone else lost it.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was lost by {string}")]
fn lost_by(world: &mut Accounts, which: String, name: String) {
    assert_eq!(world.game_of_the_test(&which).loser.name, name);
}

/// Checks the winner's score of a game of the test answered.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// winner's score is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered has the winner's score {string}")]
fn winner_score(world: &mut Accounts, which: String, score: String) {
    assert_eq!(world.game_of_the_test(&which).winner_score, score);
}

/// Checks the loser's score of a game of the test answered.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// loser's score is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered has the loser's score {string}")]
fn loser_score(world: &mut Accounts, which: String, score: String) {
    assert_eq!(world.game_of_the_test(&which).loser_score, score);
}

/// Checks a game of the test answered was drawn.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or it
/// was not drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was drawn")]
fn drawn(world: &mut Accounts, which: String) {
    assert!(world.game_of_the_test(&which).drawn);
}

/// Checks a game of the test answered was not drawn.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or it
/// was drawn.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was not drawn")]
fn not_drawn(world: &mut Accounts, which: String) {
    assert!(!world.game_of_the_test(&which).drawn);
}

/// Checks the team the winner of a game of the test answered represents.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// winner represents another team, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was won by a player representing {string}")]
fn winner_representing(world: &mut Accounts, which: String, team: String) {
    assert_eq!(
        world.game_of_the_test(&which).winner.representing,
        Some(team)
    );
}

/// Checks the team the loser of a game of the test answered represents.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// loser represents another team, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was lost by a player representing {string}")]
fn loser_representing(world: &mut Accounts, which: String, team: String) {
    assert_eq!(
        world.game_of_the_test(&which).loser.representing,
        Some(team)
    );
}

/// Checks the flag the winner of a game of the test answered flies.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// winner flies another flag, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was won by a player flying the flag {string}")]
fn winner_flying(world: &mut Accounts, which: String, flag: String) {
    assert_eq!(world.game_of_the_test(&which).winner.flag, Some(flag));
}

/// Checks the winner of a game of the test answered flies no flag.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// winner flies a flag.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was won by a player flying no flag")]
fn winner_flying_none(world: &mut Accounts, which: String) {
    assert_eq!(world.game_of_the_test(&which).winner.flag, None);
}

/// Checks the address the winner of a game of the test answered is found at.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, or the
/// winner is found at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was won by a player found at {string}")]
fn winner_found_at(world: &mut Accounts, which: String, address: String) {
    assert_eq!(world.game_of_the_test(&which).winner.address, address);
}

/// Checks when a game of the test answered was added.
///
/// # Panics
///
/// Where no game of the test is answered at the place `which`, as `game_of_the_test` says, `at`
/// cannot be read as a moment, or the game was added at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the test answered was added at {string}")]
fn added_at(world: &mut Accounts, which: String, at: String) {
    assert_eq!(world.game_of_the_test(&which).added_at, moment(&at));
}
