//! The steps of asking the application's games, in `support/ports/tournaments/asking_games.rs`:
//! what the games are asked.

use crate::accounts::{Accounts, GamesSaid};
use croquetscores_domain::tournaments::tournament::{KnockoutRoundsPlayed, TestPlayed};
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use cucumber::when;

use super::{team_player_called, tournament_player_called};

/// Asks the games whether the tournament's player `name` has played.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the scenario looks at no tournament, nothing
/// is kept of it, the application's tournaments are not stood up or cannot be read, or the
/// application's games are not stood up or fail to answer.
#[when(expr = "the games are asked whether {string} has played")]
async fn asked_whether_played(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let player = tournament_player_called(&tournament, &name);
    let answer = world
        .games()
        .has_played(tournament.id(), &player)
        .await
        .expect("an answer");
    world.said(GamesSaid::YesOrNo(answer));
}

/// Asks the games whether the team's player `name` has played.
///
/// # Panics
///
/// Where no team of the tournament has a player called `name`, the scenario looks at no tournament,
/// nothing is kept of it, the application's tournaments are not stood up or cannot be read, or the
/// application's games are not stood up or fail to answer.
#[when(expr = "the games are asked whether {string} of a team has played")]
async fn asked_whether_team_player_played(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let player = team_player_called(&tournament, &name);
    let answer = world
        .games()
        .team_player_has_played(tournament.id(), &player)
        .await
        .expect("an answer");
    world.said(GamesSaid::YesOrNo(answer));
}

/// Asks the games which players in teams have played.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing is kept of it, the application's tournaments
/// are not stood up or cannot be read, or the application's games are not stood up or fail to
/// answer.
#[when(expr = "the games are asked which players in teams have played")]
async fn asked_which_team_players_played(world: &mut Accounts) {
    let tournament = world.the_tournament().await;
    let played = world
        .games()
        .team_players_who_have_played(tournament.id())
        .await
        .expect("an answer");
    world.said(GamesSaid::Players(
        played.iter().map(ToString::to_string).collect(),
    ));
}

/// Asks the games which players have played.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing is kept of it, the application's tournaments
/// are not stood up or cannot be read, or the application's games are not stood up or fail to
/// answer.
#[when(expr = "the games are asked which players have played")]
async fn asked_which_players_played(world: &mut Accounts) {
    let tournament = world.the_tournament().await;
    let played = world
        .games()
        .players_who_have_played(tournament.id())
        .await
        .expect("an answer");
    world.said(GamesSaid::Players(
        played.iter().map(ToString::to_string).collect(),
    ));
}

/// Each round of the draw the best of 1.
///
/// # Panics
///
/// Where `places` makes no draw, the scenario looks at no tournament or no competition, or the
/// application's games are not stood up or fail to answer.
#[when(
    expr = "the games are asked whether changing the competition to {int} places moves a player who has played"
)]
async fn asked_whether_places_move(world: &mut Accounts, places: u32) {
    let rounds = vec![1.0; places.trailing_zeros() as usize];
    let draw = KnockoutDraw::new(f64::from(places), &rounds).expect("a draw");
    let tournament = world.tournament_looked_at();
    let competition = world.competition_looked_at();
    let moves = world
        .games()
        .moves_a_player_who_has_played(&tournament, &competition, &draw)
        .await
        .expect("an answer");
    world.said(GamesSaid::YesOrNo(moves));
}

/// A knockout as the scenarios add it: four places, each round the best of 1. Only its last round,
/// the final, is given another best-of.
///
/// # Panics
///
/// Where `games` makes no draw, the scenario looks at no tournament or no competition, or the
/// application's games are not stood up or fail to answer.
#[when(
    expr = "the games are asked whether making the final of the competition the best of {int} moves a player who has played"
)]
async fn asked_whether_best_of_moves(world: &mut Accounts, games: u32) {
    let draw = KnockoutDraw::new(4.0, &[1.0, f64::from(games)]).expect("a draw");
    let tournament = world.tournament_looked_at();
    let competition = world.competition_looked_at();
    let moves = world
        .games()
        .moves_a_player_who_has_played(&tournament, &competition, &draw)
        .await
        .expect("an answer");
    world.said(GamesSaid::YesOrNo(moves));
}

impl Accounts {
    /// What the games say of the rounds played in the knockout looked at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament or no competition, or the application's games are
    /// not stood up or fail to answer. Where `Games::knockout_rounds_played` does, as it says an
    /// implementation may.
    async fn knockout_rounds_played(&self) -> KnockoutRoundsPlayed {
        self.games()
            .knockout_rounds_played(&self.tournament_looked_at(), &self.competition_looked_at())
            .await
            .expect("an answer")
    }
}

/// Asks the games which rounds of the knockout looked at have a decided match.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer. Where `knockout_rounds_played` does, as it says.
#[when(expr = "the games are asked which rounds of the competition have a decided match")]
async fn asked_rounds_decided(world: &mut Accounts) {
    let played = world.knockout_rounds_played().await;
    world.said(GamesSaid::Rounds(played.rounds_with_decided_match));
}

/// Asks the games which rounds of the knockout looked at have a game.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer. Where `knockout_rounds_played` does, as it says.
#[when(expr = "the games are asked which rounds of the competition have a game")]
async fn asked_rounds_with_games(world: &mut Accounts) {
    let played = world.knockout_rounds_played().await;
    world.said(GamesSaid::Rounds(played.rounds_with_games));
}

impl Accounts {
    /// What the games say was played in the test looked at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament or no competition, or the application's games are
    /// not stood up or fail to answer.
    async fn played_in_the_test(&self) -> TestPlayed {
        self.games()
            .played_in(&self.tournament_looked_at(), &self.competition_looked_at())
            .await
            .expect("an answer")
    }

    /// Whoever acts on the competition: the tournament's first manager.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no manager, or the
    /// application's tournaments are not stood up or cannot be read.
    pub(super) async fn first_manager(&self) -> croquetscores_domain::accounts::account::AccountId {
        self.the_tournament()
            .await
            .managers()
            .first()
            .cloned()
            .expect("The tournament has no manager.")
    }
}

// A test has games in use where it has a match started, since a match is started by a game in use
// between its two players.
/// Asks the games whether the test looked at has any games in use.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer.
#[when(expr = "the games are asked whether the competition has any games in use")]
async fn asked_whether_any_in_use(world: &mut Accounts) {
    let played = world.played_in_the_test().await;
    world.said(GamesSaid::YesOrNo(played.matches_started > 0));
}

/// Asks the games whether the test looked at has any game kept.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer.
#[when(expr = "the games are asked whether the competition has any game kept")]
async fn asked_whether_any_kept(world: &mut Accounts) {
    let played = world.played_in_the_test().await;
    world.said(GamesSaid::YesOrNo(played.has_games));
}

/// Asks the games whether the competition looked at keeps any game.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer.
#[when(expr = "the games are asked whether the competition keeps any game")]
async fn asked_whether_it_keeps_any(world: &mut Accounts) {
    let kept = world
        .games()
        .has_any_in(
            &world.tournament_looked_at(),
            &world.competition_looked_at(),
        )
        .await
        .expect("an answer");
    world.said(GamesSaid::YesOrNo(kept));
}

/// Asks the games how many matches of the test looked at have started.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer.
#[when(expr = "the games are asked how many matches of the competition have started")]
async fn asked_how_many_started(world: &mut Accounts) {
    let played = world.played_in_the_test().await;
    world.said(GamesSaid::Count(played.matches_started));
}

/// Asks the games the most games two players have played in the test looked at.
///
/// # Panics
///
/// Where the scenario looks at no tournament or no competition, or the application's games are not
/// stood up or fail to answer.
#[when(expr = "the games are asked the most games two players have played in the competition")]
async fn asked_most_games(world: &mut Accounts) {
    let played = world.played_in_the_test().await;
    world.said(GamesSaid::Count(played.most_games_between_two));
}
