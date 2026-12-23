//! The steps of a competition's players and games, in `support/read_models/kept_games.rs`: a game
//! known by when it was added.

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionError, CompetitionId, CompetitionPlayerId, GameId,
};
use croquetscores_domain::tournaments::team::TeamId;
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{CompetitionShape, Tournament};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use cucumber::{given, then, when};

use crate::held_tournaments::{HeldTournaments, changed_at_held, millis_of};

use super::read_back::projected_again;
use super::tests::test_between;
use super::{Doing, draws_allowed_in, found};

/// What a game added at `moment` is called among the games made, with its competition and
/// tournament, the moment written to the millisecond so that it is the same however it is said.
///
/// # Panics
///
/// Where `moment` is not a moment, which is a fault in the scenario.
fn added_at(moment: &str, competition: &str, tournament: &str) -> String {
    let at = ReadOnlyDate::from_millis(millis_of(moment)).expect("a moment");
    format!(
        "the game added at {} in {competition} of {tournament}",
        at.to_iso_string()
    )
}

impl HeldTournaments {
    /// The id of the game added to `competition` of `tournament` at `moment`.
    ///
    /// # Panics
    ///
    /// Where `moment` is not a moment, or no game was added then to `competition` of `tournament`.
    fn the_game_added(&self, moment: &str, competition: &str, tournament: &str) -> GameId {
        found(
            &self.games.games,
            &added_at(moment, competition, tournament),
        )
        .clone()
    }

    /// The game added to `competition` of `tournament` at `moment` changed by `doing`, at `at`.
    ///
    /// # Panics
    ///
    /// Where no game was added then to `competition` of `tournament`, as `the_game_added` does, or
    /// as `done_to_competition_at` does: where no competition called `competition` was made in
    /// `tournament`, either cannot be read from what it recorded, the competition refuses what is
    /// done to it, or the read models do not take what it records.
    async fn game_added_changed(
        &mut self,
        (competition, tournament, moment): (&str, &str, &str),
        at: ReadOnlyDate,
        doing: impl FnOnce(&mut Competition, &GameId, &Doing<'_>) -> Result<(), CompetitionError>,
    ) {
        let game = self.the_game_added(moment, competition, tournament);
        self.done_to_competition_at(competition, tournament, at, |each, with| {
            doing(each, &game, with)
        })
        .await;
    }
}

/// The kinds of competition a game can be added to besides a block, each match the best of 1. A
/// knockout has two places and a losers knockout takes the losers of the first round of a knockout
/// of four made for it, which is two places as well, so that the two players a game is between are
/// drawn to meet; either takes the one game. A test is between two teams made for it, each known
/// by the short name the test's name says, in a tournament played by teams, since no other has a
/// test.
///
/// # Panics
///
/// Where `name` is not one a competition can have; where a test's name does not say its two teams'
/// short names either side of " v "; or where the scenario already has a competition called `name`,
/// or where no tournament called `tournament` was created, it cannot be read back or refuses the
/// change, or the read models do not take what it records, as `HeldTournaments::done_to_at` says.
/// Where `HeldTournaments::the_tournament`, `test_between` or `HeldTournaments::competition_added`
/// does, as each says. Otherwise never in practice: only where `CompetitionName::new`,
/// `Tournament::add_knockout`, `Tournament::add_losers_knockout` or `Tournament::format` does, and
/// each says why it does not.
#[given(regex = r#"^the (knockout|losers knockout|Swiss|test) "([^"]*)" is added to "([^"]*)"$"#)]
async fn competition_of_kind_added(
    world: &mut HeldTournaments,
    kind: String,
    name: String,
    tournament: String,
) {
    match kind.as_str() {
        "knockout" => {
            world
                .competition_added(&tournament, &name, "knockout", false)
                .await;
        }
        "Swiss" => {
            world
                .competition_added(&tournament, &name, "swiss", false)
                .await;
        }
        "losers knockout" => {
            let id = world.competition_remembered(&name, &tournament);
            world
                .done_to(&tournament, |each, by, at| {
                    let called = |name: &str| CompetitionName::new(name).expect("a name");
                    let source = CompetitionId::mint();
                    let draw = KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("a draw");
                    let source_called = called(&format!("{name} source"));
                    each.add_knockout(&source, &source_called, &draw, None, by, at)?;
                    each.add_losers_knockout(&id, &called(&name), &source, 0.0, None, by, at)
                })
                .await;
        }
        _ => {
            if !world.the_tournament(&tournament).format().is_team_format() {
                world.played_by_teams(&tournament).await;
            }
            let short_names: Vec<&str> = name.split(" v ").collect();
            let teams = [short_names[0], short_names[1]].map(|each| (each, each));
            test_between(world, &name, &tournament, teams).await;
        }
    }
}

/// How the two who play a game added come to be in its competition.
pub(super) enum Playing {
    /// Players of the tournament, entered in the competition.
    Entered,
    /// Players of the tournament, each put in a place of a losers knockout, as the matches of the
    /// round it takes put them there.
    Losers,
    /// A player of each of a test's teams, named by their own ids, since nobody is entered in a
    /// test.
    Teams([TeamId; 2]),
}

/// How the two who play a game of the competition `id` of `tournament` come to be in it.
///
/// # Panics
///
/// Where the tournament has no competition `id`.
fn playing_in(tournament: &Tournament, id: &CompetitionId) -> Playing {
    let shape = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .expect("a competition of the tournament")
        .shape
        .clone();
    match shape {
        CompetitionShape::Knockout {
            losers_of: Some(_), ..
        } => Playing::Losers,
        CompetitionShape::Test {
            first_team,
            second_team,
            ..
        } => Playing::Teams([first_team, second_team]),
        _ => Playing::Entered,
    }
}

/// Between two players made for the game and put in the competition when it is added, so that no
/// game of a block, a Swiss or a test is ever refused for a match already decided. Who won, and by
/// how much, is not what these scenarios are about. The players are put there at the usual moment
/// and only the game at `at`, so that the game is what says when the competition last changed.
///
/// # Panics
///
/// Where no competition called `competition` was made in `tournament`, or the tournament cannot be
/// read back or has no such competition; where `moment` is not a moment; or where no competition
/// called `competition` was made in `tournament`, either cannot be read from what it recorded, the
/// competition refuses what is done to it, or the read models do not take what it records, as
/// `HeldTournaments::done_to_competition_at` says. Where `HeldTournaments::the_tournament` or
/// `add_players_for_a_game` does, as each says. Otherwise never in practice: only where
/// `Competition::add_game`, `Competition::enter_loser`, `Competition::enter_player` or
/// `Tournament::website` does, and each says why it does not.
#[given(expr = "a game is added to {string} of {string} at {string}")]
#[when(expr = "a game is added to {string} of {string} at {string}")]
async fn a_game_added_at(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
) {
    let id = world.the_competition_id(&competition, &tournament);
    let playing = playing_in(&world.the_tournament(&tournament), &id);
    // Named by how many games were added before it, so that no two players share a name.
    let first = world.games.games.len() * 2 + 1;
    let names = [first, first + 1].map(|each| format!("Player {each}"));
    let players = [TournamentPlayerId::mint(), TournamentPlayerId::mint()];
    let team_players = [TeamPlayerId::mint(), TeamPlayerId::mint()];
    // Remembered where they are the tournament's own, which a test's are not.
    if !matches!(playing, Playing::Teams(_)) {
        for (player, name) in players.iter().zip(&names) {
            world
                .games
                .players
                .push((format!("{name} of {tournament}"), player.clone()));
        }
    }
    add_players_for_a_game(
        world,
        &tournament,
        &playing,
        &names,
        &players,
        &team_players,
    )
    .await;
    let entries = match &playing {
        Playing::Teams(_) => [&team_players[0], &team_players[1]].map(CompetitionPlayerId::from),
        _ => [CompetitionPlayerId::mint(), CompetitionPlayerId::mint()],
    };
    let game = GameId::mint();
    world
        .games
        .games
        .push((added_at(&moment, &competition, &tournament), game.clone()));
    let at = ReadOnlyDate::from_millis(millis_of(&moment)).expect("a moment");
    world
        .done_to_competition_at(&competition, &tournament, at, |each, with| {
            for (place, (entry, player)) in entries.iter().zip(&players).enumerate() {
                match &playing {
                    Playing::Teams(_) => {}
                    Playing::Losers => each.enter_loser(
                        entry,
                        Some(player),
                        i64::try_from(place).expect("a place"),
                        with.told,
                        with.by,
                        HeldTournaments::moment(),
                    )?,
                    Playing::Entered => {
                        let order = with
                            .tournament
                            .players()
                            .into_iter()
                            .find(|one| one.id() == player)
                            .expect("just added")
                            .order();
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "a player's order is a small count, which a float holds exactly"
                        )]
                        let order = order as f64;
                        each.enter_player(
                            entry,
                            player,
                            order,
                            with.told,
                            with.by,
                            HeldTournaments::moment(),
                        )?;
                    }
                }
            }
            let website = with.tournament.website();
            let scores = (
                Score::read("26", website).expect("a score"),
                Score::read("17", website).expect("a score"),
            );
            each.add_game(
                &game,
                &entries[0],
                &entries[1],
                &scores,
                with.told,
                draws_allowed_in(with.tournament, with.id),
                with.by,
                with.at,
            )
        })
        .await;
}

/// Adds the two players of a game about to be added to `tournament`, called `names`: as team
/// players of its teams where `playing` is between teams, or as players of the tournament.
///
/// # Panics
///
/// As `HeldTournaments::done_to` does: where no tournament called `tournament` was created, it
/// cannot be read back or refuses the players, or the events it records cannot be projected.
/// Otherwise never in practice: only where `Tournament::add_player` or
/// `Tournament::add_team_player` does, and each says why it does not.
async fn add_players_for_a_game(
    world: &mut HeldTournaments,
    tournament: &str,
    playing: &Playing,
    names: &[String; 2],
    players: &[TournamentPlayerId; 2],
    team_players: &[TeamPlayerId; 2],
) {
    world
        .done_to(tournament, |each, by, at| {
            for (at_place, name) in names.iter().enumerate() {
                if let Playing::Teams(teams) = playing {
                    let details = TeamPlayerDetails {
                        name,
                        world_ranking_name: None,
                        world_ranking_player_id: None,
                    };
                    each.add_team_player(
                        &teams[at_place],
                        &team_players[at_place],
                        &details,
                        by,
                        at,
                    )?;
                } else {
                    let details = TournamentPlayerDetails {
                        name,
                        representing: None,
                        handicap: None,
                        flag: None,
                        world_ranking_name: None,
                        world_ranking_player_id: None,
                    };
                    each.add_player(players[at_place].clone(), &details, by, at)?;
                }
            }
            Ok(())
        })
        .await;
}

/// Corrects the game added to `competition` of `tournament` at `moment`, at `corrected`.
///
/// # Panics
///
/// Where `corrected` or `moment` is not a moment, or no game was added then to `competition` of
/// `tournament`; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise
/// never in practice: only where `Competition::correct_game` or `Tournament::website` does, and
/// each says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is corrected at {string}")]
async fn game_added_corrected(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    corrected: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&corrected)).expect("a moment");
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            at,
            |each, game, with| {
                let website = with.tournament.website();
                let scores = (
                    Score::read("26", website).expect("a score"),
                    Score::read("20", website).expect("a score"),
                );
                each.correct_game(
                    game,
                    &scores,
                    None,
                    with.told,
                    draws_allowed_in(with.tournament, with.id),
                    with.by,
                    with.at,
                )
            },
        )
        .await;
}

/// Archives the game added to `competition` of `tournament` at `moment`.
///
/// # Panics
///
/// Where `moment` is not a moment, or no game was added then to `competition` of `tournament`; or
/// where no competition called `competition` was made in `tournament`, either cannot be read from
/// what it recorded, the competition refuses what is done to it, or the read models do not take
/// what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise never in practice:
/// only where `Competition::archive_game` does, and it says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is archived")]
async fn game_added_archived(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
) {
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            HeldTournaments::moment(),
            |each, game, with| each.archive_game(game, with.told, with.by, with.at),
        )
        .await;
}

/// Restores the game added to `competition` of `tournament` at `moment`, at `restored`.
///
/// # Panics
///
/// Where `restored` or `moment` is not a moment, or no game was added then to `competition` of
/// `tournament`; or where no competition called `competition` was made in `tournament`, either
/// cannot be read from what it recorded, the competition refuses what is done to it, or the read
/// models do not take what it records, as `HeldTournaments::done_to_competition_at` says. Otherwise
/// never in practice: only where `Competition::restore_game` does, and it says why it does not.
#[given(expr = "the game added to {string} of {string} at {string} is restored at {string}")]
async fn game_added_restored(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    restored: String,
) {
    let at = ReadOnlyDate::from_millis(millis_of(&restored)).expect("a moment");
    world
        .game_added_changed(
            (&competition, &tournament, &moment),
            at,
            |each, game, with| each.restore_game(game, with.told, with.by, with.at),
        )
        .await;
}

/// Every event of the competition's own stream, from its first, as rebuilding would give them.
///
/// # Panics
///
/// As `projected_again` does: where no competition called `competition` was made in `tournament`,
/// or it has no events, or they cannot be projected.
#[when(expr = "the events of {string} of {string} are projected again")]
async fn added_projected_again(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
) {
    projected_again(world, competition, tournament).await;
}

/// Checks the game added to `competition` of `tournament` at `moment` is held as last changed at
/// `changed`.
///
/// # Panics
///
/// Where `moment` or `changed` is not a moment, or no game was added then to `competition` of
/// `tournament`; where the database cannot be reached, or holds no row of the game; or where it is
/// held as last changed at another moment.
#[then(
    expr = "the game added to {string} of {string} at {string} is held as last changed at {string}"
)]
async fn game_added_held_last_changed_at(
    world: &mut HeldTournaments,
    competition: String,
    tournament: String,
    moment: String,
    changed: String,
) {
    let game = world.the_game_added(&moment, &competition, &tournament);
    let held = changed_at_held(world, "competition_games", "game_id", game.value()).await;
    assert_eq!(held, millis_of(&changed));
}
