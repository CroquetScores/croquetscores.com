// The steps of listing a competition's games, over the world of the application's features about
// accounts and tournaments: listings sent through the mediator the application's tournaments are
// stood up in, of the competition the scenario names, in the tournament it asks about, and what
// they answered, each game named by its players as the listing calls them. The competition a
// request asks about is found as correcting one finds it, in support/updating_competitions.rs; the
// tournament a request asks about, and a team by its name, are team_requests.rs's. Included by the
// steps of listing a competition's games.
use croquetscores_application::operations::competitions::games_of_competition::{
    GamesOfCompetition, ListedGame,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn list_the_games(&mut self, account: &str, competition: &str) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(competition).await;
        let outcome = self
            .mediator()
            .query(GamesOfCompetition {
                account: account.to_owned(),
                tournament,
                competition,
            })
            .await;
        self.tournaments.games_listed = self.answered_or_refused(outcome);
    }

    // The games answered, once listing was not refused: a step reading them from a refused listing
    // would say there are none when the truth is that nobody was told.
    fn games_answered(&self) -> &[ListedGame] {
        self.tournaments
            .games_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the games was refused: {:?}", self.failure))
    }

    fn game_answered(&self, winner: &str, loser: &str) -> &ListedGame {
        self.games_answered()
            .iter()
            .find(|game| game.winner == winner && game.loser == loser)
            .unwrap_or_else(|| panic!("No game of {winner} beating {loser} was answered."))
    }

    fn first_game_answered(&self) -> &ListedGame {
        self.games_answered()
            .first()
            .unwrap_or_else(|| panic!("No game was answered."))
    }
}

// Listing ----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the games of {string}")]
async fn lists(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world.list_the_games(account.value(), &competition).await;
}

#[when(expr = "the reader signed in to that account lists the games of {string}")]
async fn that_account_lists(world: &mut Accounts, competition: String) {
    let account = world.account_held();
    world.list_the_games(&account, &competition).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} lists the games of {string}"
)]
async fn written_account_lists(world: &mut Accounts, written: String, competition: String) {
    world.list_the_games(&written, &competition).await;
}

// What was answered ------------------------------------------------------------------------------

#[then("no games are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.games_answered(), &[]);
}

#[then(regex = r#"^the game of "([^"]*)" beating "([^"]*)" (\S+) to (\S+) is answered$"#)]
fn is_answered(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!(
        (game.winner_score.as_str(), game.loser_score.as_str()),
        (winner_score.as_str(), loser_score.as_str())
    );
}

#[then(expr = "the first game answered is of {string} beating {string}")]
fn first_is_of(world: &mut Accounts, winner: String, loser: String) {
    let game = world.first_game_answered();
    assert_eq!(
        (game.winner.as_str(), game.loser.as_str()),
        (winner.as_str(), loser.as_str())
    );
}

#[then(regex = r#"^the first game answered is (\S+) to (\S+)$"#)]
fn first_is_scored(world: &mut Accounts, winner_score: String, loser_score: String) {
    let game = world.first_game_answered();
    assert_eq!(
        (game.winner_score.as_str(), game.loser_score.as_str()),
        (winner_score.as_str(), loser_score.as_str())
    );
}

#[then(expr = "the first game answered is kept as {string} to {string}")]
fn first_is_kept_as(world: &mut Accounts, winner_score: String, loser_score: String) {
    first_is_scored(world, winner_score, loser_score);
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" is answered as (archived|not archived)$"#
)]
fn is_answered_as_archived(world: &mut Accounts, winner: String, loser: String, said: String) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!(game.archived, said == "archived");
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" is answered as (withdrawn|not withdrawn)$"#
)]
fn is_answered_as_withdrawn(world: &mut Accounts, winner: String, loser: String, said: String) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!(game.withdrawn, said == "withdrawn");
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" is answered as one that (can|cannot) be archived$"#
)]
fn is_answered_as_archivable(world: &mut Accounts, winner: String, loser: String, can: String) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!(game.archivable, can == "can");
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" is answered as one that (can|cannot) be withdrawn$"#
)]
fn is_answered_as_withdrawable(world: &mut Accounts, winner: String, loser: String, can: String) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!(game.withdrawable, can == "can");
}

#[then(
    regex = r#"^the game of "([^"]*)" beating "([^"]*)" is answered with the (winner|loser) playing for "([^"]*)"$"#
)]
async fn is_answered_with_team(
    world: &mut Accounts,
    winner: String,
    loser: String,
    side: String,
    team: String,
) {
    let team = world.team_asked_about(&team).await;
    let game = world.game_answered(&winner, &loser);
    let playing_for = if side == "winner" {
        &game.winner_team
    } else {
        &game.loser_team
    };
    assert_eq!(playing_for.as_ref(), Some(&team));
}

#[then(
    expr = "the game of {string} beating {string} is answered with neither player playing for a team"
)]
fn is_answered_with_no_team(world: &mut Accounts, winner: String, loser: String) {
    let game = world.game_answered(&winner, &loser);
    assert_eq!((&game.winner_team, &game.loser_team), (&None, &None));
}

#[then(regex = r#"^the first game answered has (\d+) of (\d+) to (\d+) of (\d+)$"#)]
fn first_has_hoops_and_targets(
    world: &mut Accounts,
    winner_hoops: u64,
    winner_target: u64,
    loser_hoops: u64,
    loser_target: u64,
) {
    let game = world.first_game_answered();
    assert_eq!(
        [
            game.winner_hoops,
            game.winner_target,
            game.loser_hoops,
            game.loser_target
        ],
        [
            Some(winner_hoops),
            Some(winner_target),
            Some(loser_hoops),
            Some(loser_target)
        ]
    );
}

#[then("the first game answered has no hoops and targets")]
fn first_has_no_hoops_and_targets(world: &mut Accounts) {
    let game = world.first_game_answered();
    assert_eq!(
        [
            game.winner_hoops,
            game.winner_target,
            game.loser_hoops,
            game.loser_target
        ],
        [None; 4]
    );
}

#[then(regex = r"^the first game answered (has|does not have) its winner declared$")]
fn first_has_winner_declared(world: &mut Accounts, has: String) {
    assert_eq!(world.first_game_answered().winner_won, Some(has == "has"));
}
