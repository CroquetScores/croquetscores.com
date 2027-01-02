//! The steps of reading a tournament's rankings, over the world of the application's features about
//! accounts and tournaments: askings sent through the mediator the application's tournaments are
//! stood up in, by the tournament's address, with nobody signed in, and what they answered: the
//! tournament, its competitions by their places, each result by its place, and each game of a
//! result by its place. The file has no heading of the tournament's pages above it, so it says what
//! it says of the tournament here. Kept as every public page is, in `reading_tournament_pages.rs`.
//! Included by the steps of reading a tournament's rankings.
use croquetscores_application::operations::tournaments::public_pages::public_rankings_of_tournament::{
    CompetitionOfRanking, GameOfRanking, PublicRankingsOfTournament, Rankings, RankingsToRead,
    ResultOfRanking, WhyNoRankings, WinnerOfRanking,
};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the rankings of the tournament at `address` on `website`, keeping what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_rankings(&mut self, website: &str, address: &str) {
        let outcome = self
            .page_asked_for(PublicRankingsOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered_alone(outcome);
    }

    /// The rankings page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a rankings page.
    fn rankings_answered(&self) -> &RankingsToRead {
        self.page_answered_as::<RankingsToRead>()
    }

    /// The competitions the rankings answered count.
    ///
    /// # Panics
    ///
    /// Where the rankings answered are not available, or no rankings page was answered.
    fn competitions_of_the_rankings(&self) -> &[CompetitionOfRanking] {
        match &self.rankings_answered().rankings {
            Rankings::Available { competitions, .. } => competitions,
            Rankings::NotAvailable(why) => panic!("The rankings are not available: {why:?}."),
        }
    }

    /// The competition of the rankings answered called `name`.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` is answered, the rankings answered are not available, or
    /// no rankings page was answered.
    fn competition_of_the_rankings(&self, name: &str) -> &CompetitionOfRanking {
        self.competitions_of_the_rankings()
            .iter()
            .find(|competition| competition.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered in the rankings."))
    }

    /// The result in `which` place of the first competition answered.
    ///
    /// # Panics
    ///
    /// Where no result is answered at the place `which` of the first competition, no competition is
    /// answered, `which` is no place from first to fifth, the rankings answered are not available,
    /// or no rankings page was answered.
    fn result_of_the_rankings(&self, which: &str) -> &ResultOfRanking {
        self.competitions_of_the_rankings()
            .first()
            .expect("No competition is answered.")
            .results
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} result is answered."))
    }

    /// The game at the place `game` of the result at the place `result`.
    ///
    /// # Panics
    ///
    /// Where the result at the place `result` has no game at the place `game`, `game` is no place
    /// from first to fifth, or where no result is answered at the place `result` of the first
    /// competition, no competition is answered, `result` is no place from first to fifth, the
    /// rankings answered are not available, or no rankings page was answered.
    fn game_of_the_rankings(&self, game: &str, result: &str) -> &GameOfRanking {
        self.result_of_the_rankings(result)
            .games
            .get(place(game))
            .unwrap_or_else(|| panic!("The {result} result has no {game} game."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the rankings of the tournament at `address`, and counts what it asks of the database.
///
/// # Panics
///
/// Where the page is refused, no part of the application has been stood up, or the asking panics on
/// its way through the mediator, as `Mediator::query` says.
#[given(
    expr = "the questions asked of the database for the rankings of the tournament at {string} are counted"
)]
async fn questions_counted(world: &mut Accounts, address: String) {
    world.read_the_rankings("croquetscores.com", &address).await;
    world.questions_are_counted();
}

/// Asks for the rankings of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the rankings of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world.read_the_rankings("croquetscores.com", &address).await;
}

/// Asks for the rankings of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the rankings of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_rankings(&website, &address).await;
}

// The tournament ----------------------------------------------------------------------------------

/// Checks what the tournament of the rankings answered is called.
///
/// # Panics
///
/// Where it is called another name, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the rankings answered are of the tournament called {string}")]
fn called(world: &mut Accounts, name: String) {
    assert_eq!(world.rankings_answered().name, name);
}

/// Checks where the tournament of the rankings answered is found.
///
/// # Panics
///
/// Where it is found at another address, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the rankings answered are of the tournament found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.rankings_answered().address, address);
}

/// Checks the day the tournament of the rankings answered starts on.
///
/// # Panics
///
/// Where it starts on another day, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament of the rankings answered starts on {string}")]
fn starts_on(world: &mut Accounts, day: String) {
    assert_eq!(world.rankings_answered().starts, day);
}

/// Checks the day the tournament of the rankings answered finishes on.
///
/// # Panics
///
/// Where it finishes on another day, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament of the rankings answered finishes on {string}")]
fn finishes_on(world: &mut Accounts, day: String) {
    assert_eq!(world.rankings_answered().finishes, day);
}

/// Checks the sport the tournament of the rankings answered is for.
///
/// # Panics
///
/// Where it is for another sport, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament of the rankings answered is for the sport {string}")]
fn for_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.rankings_answered().sport, sport);
}

/// Checks the country the tournament of the rankings answered is played in.
///
/// # Panics
///
/// Where it is played in another, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament of the rankings answered is played in {string}")]
fn played_in(world: &mut Accounts, country: String) {
    assert_eq!(world.rankings_answered().country, country);
}

/// Checks the tournament of the rankings answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no rankings page was answered.
#[then(expr = "the tournament of the rankings answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.rankings_answered().played_by_teams);
}

/// Checks the tournament of the rankings answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no rankings page was answered.
#[then(expr = "the tournament of the rankings answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.rankings_answered().played_by_teams);
}

// Whether there are rankings ----------------------------------------------------------------------

/// Checks the rankings answered are available.
///
/// # Panics
///
/// Where they are not, or no rankings page was answered.
#[then(expr = "the rankings answered are available")]
fn available(world: &mut Accounts) {
    assert!(matches!(
        world.rankings_answered().rankings,
        Rankings::Available { .. }
    ));
}

/// Checks the rankings answered are not available.
///
/// # Panics
///
/// Where they are, or no rankings page was answered.
#[then(expr = "the rankings answered are not available")]
fn not_available(world: &mut Accounts) {
    assert!(matches!(
        world.rankings_answered().rankings,
        Rankings::NotAvailable(_)
    ));
}

/// Checks the reason the rankings answered are not available.
///
/// # Panics
///
/// Where they are available, or not for another reason; `reason` is neither the sport nor that none
/// of its competitions counts; or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reason the rankings answered are not available is {string}")]
fn not_available_because(world: &mut Accounts, reason: String) {
    let why = match reason.as_str() {
        "the sport" => WhyNoRankings::Sport,
        "none of its competitions counts" => WhyNoRankings::NotCounted,
        other => panic!("{other} is no reason the rankings are not available."),
    };
    assert_eq!(
        world.rankings_answered().rankings,
        Rankings::NotAvailable(why)
    );
}

/// Checks how many competitions are counted in the rankings answered.
///
/// # Panics
///
/// Where another number are, the rankings answered are not available, or no rankings page was
/// answered.
#[then(expr = "{int} competition(s) is/are counted in the rankings answered")]
fn so_many_counted(world: &mut Accounts, count: usize) {
    let Rankings::Available {
        competition_count, ..
    } = world.rankings_answered().rankings
    else {
        panic!("The rankings are not available.");
    };
    assert_eq!(competition_count, count);
}

// Its competitions --------------------------------------------------------------------------------

/// Checks the competition of the rankings answered at the place `which`.
///
/// # Panics
///
/// Where another competition is answered there, or none; `which` is no place from first to fifth;
/// or the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} competition of the rankings answered is {string}")]
fn competition_in_place(world: &mut Accounts, which: String, name: String) {
    assert_eq!(
        world
            .competitions_of_the_rankings()
            .get(place(&which))
            .map(|competition| competition.name.as_str()),
        Some(name.as_str())
    );
}

/// Checks no competition of the rankings answered is at the place `which`.
///
/// # Panics
///
/// Where one is; `which` is no place from first to fifth; or the rankings answered are not
/// available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "there is no {word} competition in the rankings answered")]
fn no_competition_in_place(world: &mut Accounts, which: String) {
    assert!(
        world
            .competitions_of_the_rankings()
            .get(place(&which))
            .is_none()
    );
}

/// Checks no competition is answered.
///
/// # Panics
///
/// Where one is, the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "no competition is answered")]
fn no_competition(world: &mut Accounts) {
    assert!(world.competitions_of_the_rankings().is_empty());
}

/// Checks how many results the competition of the rankings answered at the place `which` has.
///
/// # Panics
///
/// Where it has another number, or no competition is answered there; `which` is no place from first
/// to fifth; or the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} competition of the rankings answered has {int} result(s)")]
fn so_many_results(world: &mut Accounts, which: String, count: usize) {
    let competition = world
        .competitions_of_the_rankings()
        .get(place(&which))
        .unwrap_or_else(|| panic!("No {which} competition is answered."));
    assert_eq!(competition.results.len(), count);
}

/// Checks the winner of the competition `name` is answered as `winner`.
///
/// # Panics
///
/// Where another winner is answered, or nobody, or none; or where no competition called `name` is
/// answered, the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the winner of the competition {string} is answered as {string}")]
fn competition_won_by(world: &mut Accounts, name: String, winner: String) {
    assert_eq!(
        world.competition_of_the_rankings(&name).winner,
        WinnerOfRanking::Player(winner)
    );
}

/// Checks nobody is answered as the winner of the competition `name`.
///
/// # Panics
///
/// Where a winner is answered, or none; or where no competition called `name` is answered, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "nobody is answered as the winner of the competition {string}")]
fn competition_won_by_nobody(world: &mut Accounts, name: String) {
    assert_eq!(
        world.competition_of_the_rankings(&name).winner,
        WinnerOfRanking::Nobody
    );
}

/// Checks no winner is answered for the competition `name`.
///
/// # Panics
///
/// Where a winner is answered, or nobody; or where no competition called `name` is answered, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no winner is answered for the competition {string}")]
fn competition_not_placed(world: &mut Accounts, name: String) {
    assert_eq!(
        world.competition_of_the_rankings(&name).winner,
        WinnerOfRanking::NotPlaced
    );
}

// Its results -------------------------------------------------------------------------------------

/// Checks the winner of the result at the place `which`.
///
/// # Panics
///
/// Where it was won by another player; or where no result is answered at the place `which` of the
/// first competition, no competition is answered, `which` is no place from first to fifth, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the winner of the {word} result is {string}")]
fn result_won_by(world: &mut Accounts, which: String, winner: String) {
    assert_eq!(world.result_of_the_rankings(&which).winner, winner);
}

/// Checks the loser of the result at the place `which`.
///
/// # Panics
///
/// Where it was lost by another player; or where no result is answered at the place `which` of the
/// first competition, no competition is answered, `which` is no place from first to fifth, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the loser of the {word} result is {string}")]
fn result_lost_by(world: &mut Accounts, which: String, loser: String) {
    assert_eq!(world.result_of_the_rankings(&which).loser, loser);
}

/// Checks how many games the result at the place `which` has.
///
/// # Panics
///
/// Where it has another number; or where no result is answered at the place `which` of the first
/// competition, no competition is answered, `which` is no place from first to fifth, the rankings
/// answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} result has {int} game(s)")]
fn so_many_games(world: &mut Accounts, which: String, count: usize) {
    assert_eq!(world.result_of_the_rankings(&which).games.len(), count);
}

/// Checks the winner's score in the game at the place `game` of the result at the place `result`.
///
/// # Panics
///
/// Where another score is answered; or where the result at the place `result` has no game at the
/// place `game`, `game` is no place from first to fifth, or where no result is answered at the
/// place `result` of the first competition, no competition is answered, `result` is no place from
/// first to fifth, the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the winner's score in the {word} game of the {word} result is {string}")]
fn winner_score(world: &mut Accounts, game: String, result: String, score: String) {
    assert_eq!(
        world.game_of_the_rankings(&game, &result).winner_score,
        score
    );
}

/// Checks the loser's score in the game at the place `game` of the result at the place `result`.
///
/// # Panics
///
/// Where another score is answered; or where the result at the place `result` has no game at the
/// place `game`, `game` is no place from first to fifth, or where no result is answered at the
/// place `result` of the first competition, no competition is answered, `result` is no place from
/// first to fifth, the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the loser's score in the {word} game of the {word} result is {string}")]
fn loser_score(world: &mut Accounts, game: String, result: String, score: String) {
    assert_eq!(
        world.game_of_the_rankings(&game, &result).loser_score,
        score
    );
}

/// Checks the game at the place `game` of the result at the place `result` is won by the result's
/// winner.
///
/// # Panics
///
/// Where it is not; or where the result at the place `result` has no game at the place `game`,
/// `game` is no place from first to fifth, or where no result is answered at the place `result` of
/// the first competition, no competition is answered, `result` is no place from first to fifth, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the {word} result is won by the result's winner")]
fn won_by_winner(world: &mut Accounts, game: String, result: String) {
    assert!(world.game_of_the_rankings(&game, &result).won_by_winner);
}

/// Checks the game at the place `game` of the result at the place `result` is not won by the
/// result's winner.
///
/// # Panics
///
/// Where it is; or where the result at the place `result` has no game at the place `game`, `game`
/// is no place from first to fifth, or where no result is answered at the place `result` of the
/// first competition, no competition is answered, `result` is no place from first to fifth, the
/// rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} game of the {word} result is not won by the result's winner")]
fn not_won_by_winner(world: &mut Accounts, game: String, result: String) {
    assert!(!world.game_of_the_rankings(&game, &result).won_by_winner);
}

/// Checks the day of the game at the place `game` of the result at the place `result`.
///
/// # Panics
///
/// Where it was played on another day; or where the result at the place `result` has no game at the
/// place `game`, `game` is no place from first to fifth, or where no result is answered at the
/// place `result` of the first competition, no competition is answered, `result` is no place from
/// first to fifth, the rankings answered are not available, or no rankings page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the day of the {word} game of the {word} result is {string}")]
fn day_of(world: &mut Accounts, game: String, result: String, day: String) {
    assert_eq!(world.game_of_the_rankings(&game, &result).day, day);
}
