//! The steps of asking the application's games, over the world of the application's features about
//! accounts and tournaments: what was done to a tournament and its competitions, done to them as
//! they are kept, through the domain, so that what is asked of the games does not wait on the
//! operations that do it; the games asked, as an operation asks them; and what they said. Whatever
//! was done last is what the next thing is done to: the tournament looked at, the competition and
//! the team added last. Included by the steps of asking whether games have been played.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::ports::games::Games;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use croquetscores_domain::tournaments::competition::value_objects::score::Score;
use croquetscores_domain::tournaments::competition::value_objects::scoring_fraction::ScoringFraction;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionPlayerId, CompetitionType, GameId, TestPlayer,
};
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::team::{TeamDetails, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::tournament::{
    CompetitionShape, KnockoutRoundsPlayed, TestDetails, TestPlayed, Tournament,
};
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::expected_matches::ExpectedMatches;
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::tournaments::value_objects::world_ranking_name::WorldRankingName;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, GamesSaid};
use crate::adding_competitions::round_index;

impl Accounts {
    /// What answers for the application's games.
    ///
    /// # Panics
    ///
    /// Where the application's games are not stood up.
    fn games(&self) -> Arc<dyn Games> {
        Arc::clone(
            &self
                .tournaments
                .games
                .as_ref()
                .expect("Nothing answers for the games: the application's games are not stood up.")
                .0,
        )
    }

    /// The tournament looked at, changed by `change` as its first manager asks at the scenario's
    /// moment, and kept, so that whatever reads it is told as it would be of an operation's change.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, nothing is kept of it, it has no manager, the
    /// application's tournaments are not stood up, cannot be read or do not take the change, or
    /// `change` panics.
    pub(crate) async fn change_the_tournament(
        &mut self,
        change: impl FnOnce(&mut Tournament, &Asker, ReadOnlyDate),
    ) {
        let mut tournament = self.the_tournament().await;
        let by = Asker::Account(
            tournament
                .managers()
                .first()
                .cloned()
                .expect("The tournament has no manager."),
        );
        change(&mut tournament, &by, self.moment());
        self.tournaments_keeping()
            .append(
                tournament.id().value(),
                tournament.expected_version(),
                tournament.recorded(),
            )
            .await;
    }

    /// The competition the scenario looks at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no competition.
    fn competition_looked_at(&self) -> CompetitionId {
        self.tournaments
            .competition_looking
            .clone()
            .expect("The scenario looks at no competition.")
    }

    /// The competition looked at, changed by `change` as the tournament tells it of itself, at the
    /// scenario's moment, by the tournament's first manager, and kept.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no competition or no tournament, nothing is kept of the
    /// tournament, it has no such competition, what is kept of the competition is not one, the
    /// application's tournaments are not stood up, cannot be read or do not take the change, or
    /// `change` panics. Otherwise never in practice: only where `Competition::from_stream` does,
    /// and it says why it does not.
    async fn change_the_competition(
        &mut self,
        change: impl FnOnce(&mut Competition, &CompetitionType, ReadOnlyDate, &Tournament),
    ) {
        let id = self.competition_looked_at();
        let keeping = self.tournaments_keeping();
        let events = keeping.stream_events(id.value()).await;
        let mut competition = Competition::from_stream(id.clone(), &events).expect("a competition");
        let tournament = self.the_tournament().await;
        let told = told_of(&tournament, &id);
        change(&mut competition, &told, self.moment(), &tournament);
        let recorded = competition.hand_over();
        keeping
            .append(id.value(), events.len() as u64, &recorded)
            .await;
    }

    fn said(&mut self, said: GamesSaid) {
        self.tournaments.games_said = Some(said);
    }
}

/// What the tournament tells its competition `id` of itself, as an operation on the competition
/// would: what kind it is, with a knockout's draw, and a test's teams' players.
///
/// # Panics
///
/// Where the tournament has no competition `id`.
fn told_of(tournament: &Tournament, id: &CompetitionId) -> CompetitionType {
    let found = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.id() == id)
        .expect("The tournament has no such competition.");
    match &found.shape {
        CompetitionShape::Block {
            best_of, rounds, ..
        } => CompetitionType::Block {
            best_of: best_of.count(),
            rounds: rounds.count(),
        },
        CompetitionShape::Swiss { .. } => CompetitionType::Swiss,
        CompetitionShape::Knockout { draw, losers_of } => CompetitionType::Knockout {
            draw: draw.clone(),
            losers: losers_of.is_some(),
        },
        CompetitionShape::Test {
            first_team,
            second_team,
            best_of,
            expected_matches,
            ..
        } => CompetitionType::Test {
            first_team: first_team.clone(),
            second_team: second_team.clone(),
            best_of: best_of.count(),
            expected_matches: expected_matches.count(),
            players: tournament
                .teams()
                .into_iter()
                .flat_map(|team| {
                    team.players().into_iter().map(|player| TestPlayer {
                        id: CompetitionPlayerId::from(player.id()),
                        team: team.id().clone(),
                        archived: player.archived(),
                    })
                })
                .collect(),
        },
    }
}

/// The id of the tournament's own player called `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`.
fn tournament_player_called(tournament: &Tournament, name: &str) -> TournamentPlayerId {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
        .id()
        .clone()
}

/// The id of the player called `name` of one of the tournament's teams.
///
/// # Panics
///
/// Where no team of the tournament has a player called `name`.
fn team_player_called(tournament: &Tournament, name: &str) -> TeamPlayerId {
    tournament
        .teams()
        .into_iter()
        .flat_map(|team| team.players().into_iter().cloned().collect::<Vec<_>>())
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("No team of the tournament has a player called {name}."))
        .id()
        .clone()
}

/// Who `name` is in the competition: in a test, the player of a team by their id in it, and in any
/// other competition the player entered, by the id the competition gave them.
///
/// # Panics
///
/// Where, in a test, no team of the tournament has a player called `name`, and in any other
/// competition, the tournament has no player called `name` or they are not entered in it.
fn competitor_called(
    tournament: &Tournament,
    competition: &Competition,
    told: &CompetitionType,
    name: &str,
) -> CompetitionPlayerId {
    if told.is_test() {
        return CompetitionPlayerId::from(&team_player_called(tournament, name));
    }
    let player = tournament_player_called(tournament, name);
    competition
        .players()
        .into_iter()
        .find(|entered| *entered.tournament_player() == player)
        .unwrap_or_else(|| panic!("{name} is not entered in the competition."))
        .id()
        .clone()
}

// What was done to the tournament --------------------------------------------------------------

/// Adds the player `name` to the tournament looked at.
///
/// # Panics
///
/// Where the domain refuses to add them, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_player` does, and it says why it does not.
#[given(expr = "the tournament has the player {string}")]
async fn has_the_player(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TournamentPlayerDetails {
                name: &name,
                representing: None,
                handicap: None,
                flag: None,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            tournament
                .add_player(TournamentPlayerId::mint(), &details, by, at)
                .expect("added");
        })
        .await;
}

/// Moves the tournament's player `name` up.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to move them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::move_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} is moved up")]
async fn player_moved_up(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .move_player(&player, Direction::Up, by, at)
                .expect("moved");
        })
        .await;
}

/// Archives the tournament's player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to archive them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::archive_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been archived")]
async fn player_archived(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .archive_player(&player, false, by, at)
                .expect("archived");
        })
        .await;
}

/// Restores the tournament's player `name`.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to restore them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::restore_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been restored")]
async fn player_restored(world: &mut Accounts, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let player = tournament_player_called(tournament, &name);
            tournament
                .restore_player(&player, by, at)
                .expect("restored");
        })
        .await;
}

/// Renamed and nothing else: what else they are is kept as it was.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the domain refuses to rename them, or the
/// tournament could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in
/// practice: only where `Tournament::update_player` does, and it says why it does not.
#[given(expr = "the tournament's player {string} has been renamed {string}")]
async fn player_renamed(world: &mut Accounts, name: String, renamed: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            let id = tournament_player_called(tournament, &name);
            let player = tournament
                .players()
                .into_iter()
                .find(|player| *player.id() == id)
                .cloned()
                .expect("a player");
            let details = TournamentPlayerDetails {
                name: &renamed,
                representing: player.representing(),
                handicap: player.handicap(),
                flag: player.flag().map(Flag::name),
                world_ranking_name: player.world_ranking_name().map(WorldRankingName::as_str),
                world_ranking_player_id: None,
            };
            tournament
                .update_player(&id, &details, by, at)
                .expect("renamed");
        })
        .await;
}

// Each match the best of 1, played once: what the games are asked turns on whether a game was
// played, and not on how a block counts them.
/// Adds the block `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where `name` is not a competition's name, the domain refuses to add it, or the tournament could
/// not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only
/// where `CompetitionName::new` or `Tournament::add_block` does, and each says why it does not.
#[given(expr = "the tournament has the block {string}")]
async fn has_the_block(world: &mut Accounts, name: String) {
    let id = CompetitionId::mint();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .add_block(
                    &id,
                    &CompetitionName::new(&name).expect("a name"),
                    BestOf::new(1.0).expect("a best-of"),
                    Rounds::new(1.0).expect("rounds"),
                    None,
                    Some(TieBreak::from_str("who-beat-who").expect("a tie-break")),
                    by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

// Of four places, each round the best of 1, which the questions about changing its draw are asked
// against.
/// Adds the knockout `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where `name` is not a competition's name, the domain refuses to add it, or the tournament could
/// not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only
/// where `CompetitionName::new` or `Tournament::add_knockout` does, and each says why it does not.
#[given(expr = "the tournament has the knockout {string}")]
async fn has_the_knockout(world: &mut Accounts, name: String) {
    let id = CompetitionId::mint();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .add_knockout(
                    &id,
                    &CompetitionName::new(&name).expect("a name"),
                    &KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("a draw"),
                    None,
                    by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

// Changed as its manager would change it before it has any game, so nothing it is asked turns on
// what has been played.
/// Makes the `ordinal` round of the knockout looked at the best of `games`.
///
/// # Panics
///
/// Where the scenario looks at no competition, the tournament has no such competition, it is not a
/// knockout, `ordinal` is not a round a scenario says or the knockout has no such round, `games`
/// makes no draw, the domain refuses to update it, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::update_knockout` does, and it says why it does not.
#[given(expr = "the competition's {word} round is made the best of {int}")]
async fn round_made_the_best_of(world: &mut Accounts, ordinal: String, games: u32) {
    let id = world.competition_looked_at();
    world
        .change_the_tournament(|tournament, by, at| {
            let found = tournament
                .competitions()
                .into_iter()
                .find(|each| each.reference.id() == &id)
                .expect("The tournament has no such competition.");
            let CompetitionShape::Knockout { draw, .. } = &found.shape else {
                panic!("The competition is not a knockout.");
            };
            #[expect(
                clippy::cast_precision_loss,
                reason = "a count of games is small, which a float holds exactly"
            )]
            let mut rounds: Vec<f64> = draw
                .rounds()
                .iter()
                .map(|each| each.count() as f64)
                .collect();
            rounds[round_index(&ordinal)] = f64::from(games);
            #[expect(
                clippy::cast_precision_loss,
                reason = "a draw's places are a small count, which a float holds exactly"
            )]
            let draw = KnockoutDraw::new(draw.places() as f64, &rounds).expect("a draw");
            let name = found.reference.name().clone();
            tournament
                .update_knockout(
                    &id,
                    &name,
                    &draw,
                    false,
                    &KnockoutRoundsPlayed::default(),
                    false,
                    None,
                    by,
                    at,
                )
                .expect("updated");
        })
        .await;
}

// Known by the first three letters of its name, since a team must have a short name and nothing
// here asks for it.
/// Adds the team `name` to the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where the domain refuses to add it, or the tournament could not be changed, as
/// `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_team` does, and it says why it does not.
#[given(expr = "the tournament has the team {string}")]
async fn has_the_team(world: &mut Accounts, name: String) {
    let id = TeamId::mint();
    let short_name = name.chars().take(3).collect::<String>().to_uppercase();
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TeamDetails {
                name: &name,
                short_name: &short_name,
                flag: None,
            };
            tournament.add_team(&id, &details, by, at).expect("added");
        })
        .await;
    world.tournaments.team_looking = Some(id);
}

/// Adds the player `name` to the team looked at.
///
/// # Panics
///
/// Where the scenario looks at no team, the domain refuses to add them, or the tournament could not
/// be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_team_player` does, and it says why it does not.
#[given(expr = "the team has the player {string}")]
async fn the_team_has_the_player(world: &mut Accounts, name: String) {
    let team = world
        .tournaments
        .team_looking
        .clone()
        .expect("The scenario looks at no team.");
    world
        .change_the_tournament(|tournament, by, at| {
            let details = TeamPlayerDetails {
                name: &name,
                world_ranking_name: None,
                world_ranking_player_id: None,
            };
            tournament
                .add_team_player(&team, &TeamPlayerId::mint(), &details, by, at)
                .expect("added");
        })
        .await;
}

#[given(expr = "the test is to be expected to have {int} matches")]
fn expected_matches(world: &mut Accounts, count: u32) {
    world.tournaments.test_expected_matches = Some(f64::from(count));
}

#[given(expr = "the test's matches are to be each the best of {int}")]
fn test_best_of(world: &mut Accounts, games: u32) {
    world.tournaments.test_best_of = Some(f64::from(games));
}

// Between its first two teams, played on the tournament's first day, expected to have 1 match each
// the best of 1 unless the scenario said otherwise.
/// Adds a test between the first two teams of the tournament looked at, and looks at it.
///
/// # Panics
///
/// Where the tournament has fewer than two teams, the expected matches or the best-of the scenario
/// said are not ones a test may have, the domain refuses to add it, or the tournament could not be
/// changed, as `Accounts::change_the_tournament` says. Otherwise never in practice: only where
/// `Tournament::add_test` or `Tournament::starts` does, and each says why it does not.
#[given(expr = "the tournament has a test between its teams")]
async fn has_a_test(world: &mut Accounts) {
    let id = CompetitionId::mint();
    let expected = world.tournaments.test_expected_matches.unwrap_or(1.0);
    let best_of = world.tournaments.test_best_of.unwrap_or(1.0);
    world
        .change_the_tournament(|tournament, by, at| {
            let teams: Vec<TeamId> = tournament
                .teams()
                .into_iter()
                .map(|team| team.id().clone())
                .collect();
            let details = TestDetails {
                first_team: &teams[0],
                second_team: &teams[1],
                starts: tournament.starts(),
                finishes: tournament.starts(),
                expected_matches: ExpectedMatches::new(expected).expect("expected matches"),
                best_of: BestOf::new(best_of).expect("a best-of"),
                group: None,
                rules: None,
            };
            tournament.add_test(&id, &details, by, at).expect("added");
        })
        .await;
    world.tournaments.competition_looking = Some(id);
}

/// Archives the competition looked at.
///
/// # Panics
///
/// Where the scenario looks at no competition, the domain refuses to archive it, or the tournament
/// could not be changed, as `Accounts::change_the_tournament` says. Otherwise never in practice:
/// only where `Tournament::archive_competition` does, and it says why it does not.
#[given(expr = "the competition is archived")]
async fn competition_archived(world: &mut Accounts) {
    let id = world.competition_looked_at();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .archive_competition(&id, &TestPlayed::default(), by, at)
                .expect("archived");
        })
        .await;
}

/// Looks at the tournament the scenario created as `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tournament asked about is the one called {string}")]
fn asked_about_called(world: &mut Accounts, name: String) {
    world.tournaments.looking = Some(world.tournament_named(&name));
}

/// Looks at the competition `name` of the tournament looked at.
///
/// # Panics
///
/// Where the tournament has no competition called `name`, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[given(expr = "the competition looked at is {string}")]
async fn the_competition_looked_at_is(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let id = tournament
        .competitions()
        .into_iter()
        .find(|each| each.reference.name().as_str() == name)
        .unwrap_or_else(|| panic!("The tournament has no competition called {name}."))
        .reference
        .id()
        .clone();
    world.tournaments.competition_looking = Some(id);
}

// What was done to the competition --------------------------------------------------------------

/// Enters the tournament's player `name` in the competition looked at.
///
/// # Panics
///
/// Where the tournament has no player called `name`, the tournament looked at has no manager, the
/// domain refuses to enter them, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::enter_player` does, and it says why it does not.
#[given(expr = "{string} is entered in the competition")]
async fn entered(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = tournament
                .players()
                .into_iter()
                .find(|player| player.name().as_str() == name)
                .unwrap_or_else(|| panic!("The tournament has no player called {name}."));
            #[expect(
                clippy::cast_precision_loss,
                reason = "a player's order is a small count, which a float holds exactly"
            )]
            competition
                .enter_player(
                    &CompetitionPlayerId::mint(),
                    player.id(),
                    player.order() as f64,
                    told,
                    &by,
                    at,
                )
                .expect("entered");
        })
        .await;
}

/// Enters a bye in the competition looked at.
///
/// # Panics
///
/// Where the tournament looked at has no manager, the domain refuses to enter it, or the
/// competition could not be changed, as `Accounts::change_the_competition` says. Otherwise never in
/// practice: only where `Competition::enter_bye` does, and it says why it does not.
#[given(expr = "a bye is entered in the competition")]
async fn bye_entered(world: &mut Accounts) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, _| {
            competition.enter_bye(told, &by, at).expect("entered");
        })
        .await;
}

/// Won 26 to 17, as nothing here turns on the scores.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// the tournament looked at has no manager, the domain refuses to add the game, or the competition
/// could not be changed, as `Accounts::change_the_competition` says. Otherwise never in practice:
/// only where `Competition::add_game` does, and it says why it does not.
#[given(expr = "{string} has beaten {string} in the competition")]
async fn has_beaten(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    let id = GameId::mint();
    let game = id.clone();
    world
        .change_the_competition(|competition, told, at, tournament| {
            let winner = competitor_called(tournament, competition, told, &winner);
            let loser = competitor_called(tournament, competition, told, &loser);
            competition
                .add_game(
                    &game,
                    &winner,
                    &loser,
                    &(
                        Score::kept("26", false).expect("a score"),
                        Score::kept("17", false).expect("a score"),
                    ),
                    told,
                    false,
                    &by,
                    at,
                )
                .expect("added");
        })
        .await;
    world.tournaments.last_game = Some(id);
}

/// Withdraws `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// withdraw them, or the competition could not be changed, as `Accounts::change_the_competition`
/// says. Otherwise never in practice: only where `Competition::withdraw_player` does, and it says
/// why it does not.
#[given(expr = "{string} has withdrawn from the competition")]
async fn has_withdrawn(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .withdraw_player(&player, told, &by, at)
                .expect("withdrawn");
        })
        .await;
}

/// Moves `name` down in the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to move
/// them, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::move_player` does, and it says why it does
/// not.
#[given(expr = "{string} is moved down in the competition")]
async fn moved_down(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .move_player(&player, Direction::Down, told, &by, at)
                .expect("moved");
        })
        .await;
}

/// Archives the game added last.
///
/// # Panics
///
/// Where no game has been added, the tournament looked at has no manager, the domain refuses to
/// archive it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::archive_game` does, and it says why it
/// does not.
#[given(expr = "the last game is archived")]
async fn last_game_archived(world: &mut Accounts) {
    let by = world.first_manager().await;
    let game = world
        .tournaments
        .last_game
        .clone()
        .expect("No game has been added.");
    world
        .change_the_competition(|competition, told, at, _| {
            competition
                .archive_game(&game, told, &by, at)
                .expect("archived");
        })
        .await;
}

/// Restores the game added last.
///
/// # Panics
///
/// Where no game has been added, the tournament looked at has no manager, the domain refuses to
/// restore it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::restore_game` does, and it says why it
/// does not.
#[given(expr = "the last game is restored")]
async fn last_game_restored(world: &mut Accounts) {
    let by = world.first_manager().await;
    let game = world
        .tournaments
        .last_game
        .clone()
        .expect("No game has been added.");
    world
        .change_the_competition(|competition, told, at, _| {
            competition
                .restore_game(&game, told, &by, at)
                .expect("restored");
        })
        .await;
}

// Drawn where the scores are equal: whether the competition allows a drawn game is the operation's
// to ask, and nothing here turns on it. Each score as it would be typed, as "26tp", neither marked.
/// Adds a game of `winner` beating `loser` by the scores given.
///
/// # Panics
///
/// Where either score is not one a game keeps, or the game could not be added, as `play` says.
#[given(expr = "{string} has beaten {string} {word} to {word} in the competition")]
async fn has_beaten_by(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    play(world, winner, loser, scores_of(&winner_score, &loser_score)).await;
}

// Each side's scoring fraction kept as an Advantage game keeps it, as the percentage its hoops and
// target make, neither declared the winner's.
/// Adds a game of `winner` beating `loser` by the scoring fractions given.
///
/// # Panics
///
/// Where either is not a scoring fraction, or the game could not be added, as `play` says.
#[given(expr = "{string} has beaten {string} {int} of {int} to {int} of {int} in the competition")]
async fn has_beaten_by_fractions(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_hoops: u32,
    winner_target: u32,
    loser_hoops: u32,
    loser_target: u32,
) {
    let fraction = |hoops: u32, target: u32| {
        let fraction = ScoringFraction::new(f64::from(hoops), f64::from(target), false)
            .expect("a scoring fraction");
        Score::kept(&fraction.to_string(), false).expect("a score")
    };
    let scores = (
        fraction(winner_hoops, winner_target),
        fraction(loser_hoops, loser_target),
    );
    play(world, winner, loser, scores).await;
}

/// Adds a game of `winner` beating `loser` by `scores` to the competition looked at, and notes it
/// as the game added last.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// the tournament looked at has no manager, the domain refuses to add the game, or the competition
/// could not be changed, as `Accounts::change_the_competition` says. Otherwise never in practice:
/// only where `Competition::add_game` does, and it says why it does not.
async fn play(world: &mut Accounts, winner: String, loser: String, scores: (Score, Score)) {
    let by = world.first_manager().await;
    let id = GameId::mint();
    let game = id.clone();
    world
        .change_the_competition(|competition, told, at, tournament| {
            let winner = competitor_called(tournament, competition, told, &winner);
            let loser = competitor_called(tournament, competition, told, &loser);
            competition
                .add_game(&game, &winner, &loser, &scores, told, true, &by, at)
                .expect("added");
        })
        .await;
    world.tournaments.last_game = Some(id);
}

/// Corrects the score of the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to correct it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::correct_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been corrected to {int} to {int}")]
async fn corrected(
    world: &mut Accounts,
    winner: String,
    loser: String,
    winner_score: u32,
    loser_score: u32,
) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .correct_game(
                    &game,
                    &scores_of(&winner_score.to_string(), &loser_score.to_string()),
                    None,
                    told,
                    true,
                    &by,
                    at,
                )
                .expect("corrected");
        })
        .await;
}

/// Withdraws the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to withdraw it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::withdraw_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been withdrawn")]
async fn game_withdrawn(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .withdraw_game(&game, told, &by, at)
                .expect("withdrawn");
        })
        .await;
}

/// Archives the game of `winner` beating `loser`.
///
/// # Panics
///
/// Where no such game is in use, as `game_between` says, the tournament looked at has no manager,
/// the domain refuses to archive it, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::archive_game` does, and it says why it does not.
#[given(expr = "the score of {string} beating {string} has been archived")]
async fn game_archived(world: &mut Accounts, winner: String, loser: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let game = game_between(tournament, competition, told, &winner, &loser);
            competition
                .archive_game(&game, told, &by, at)
                .expect("archived");
        })
        .await;
}

/// Reverses the withdrawal of `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// reverse it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::reverse_withdrawal` does, and it says why
/// it does not.
#[given(expr = "the withdrawal of {string} from the competition has been reversed")]
async fn withdrawal_reversed(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .reverse_withdrawal(&player, told, &by, at)
                .expect("reversed");
        })
        .await;
}

/// Removes `name` from the competition looked at.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// remove them, or the competition could not be changed, as `Accounts::change_the_competition`
/// says. Otherwise never in practice: only where `Competition::remove_player` does, and it says why
/// it does not.
#[given(expr = "{string} has been removed from the competition")]
async fn removed(world: &mut Accounts, name: String) {
    let by = world.first_manager().await;
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .remove_player(&player, told, &by, at)
                .expect("removed");
        })
        .await;
}

/// Moves `name` up or down in the competition looked at.
///
/// # Panics
///
/// Where `direction` is neither up nor down, `name` is neither the tournament's player entered in
/// the competition nor, in a test, a player of one of its teams, the tournament looked at has no
/// manager, the domain refuses to move them, or the competition could not be changed, as
/// `Accounts::change_the_competition` says. Otherwise never in practice: only where
/// `Competition::move_player` does, and it says why it does not.
#[given(expr = "{string} has been moved {word} in the competition")]
async fn moved(world: &mut Accounts, name: String, direction: String) {
    let by = world.first_manager().await;
    let direction = match direction.as_str() {
        "up" => Direction::Up,
        "down" => Direction::Down,
        other => panic!("{other} is no way to move."),
    };
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .move_player(&player, direction, told, &by, at)
                .expect("moved");
        })
        .await;
}

/// One count carried forward, and nothing of the rest.
///
/// # Panics
///
/// Where `name` is neither the tournament's player entered in the competition nor, in a test, a
/// player of one of its teams, the tournament looked at has no manager, the domain refuses to
/// change it, or the competition could not be changed, as `Accounts::change_the_competition` says.
/// Otherwise never in practice: only where `Competition::change_carry_forward` does, and it says
/// why it does not.
#[given(
    regex = r#"^"([^"]*)" has been given a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+)$"#
)]
async fn carried_forward(world: &mut Accounts, name: String, what: String, count: i32) {
    let by = world.first_manager().await;
    let count = Some(f64::from(count));
    let mut counts = CarryForwardCounts::default();
    match what.as_str() {
        "match wins" => counts.match_wins = count,
        "match losses" => counts.match_losses = count,
        "game wins" => counts.game_wins = count,
        "game losses" => counts.game_losses = count,
        "hoops for" => counts.hoops_for = count,
        "hoops against" => counts.hoops_against = count,
        "net SF%" => counts.net_sf = count,
        other => panic!("{other} is not a count a carry forward has"),
    }
    world
        .change_the_competition(|competition, told, at, tournament| {
            let player = competitor_called(tournament, competition, told, &name);
            competition
                .change_carry_forward(&player, counts, told, &by, at)
                .expect("carried forward");
        })
        .await;
}

/// Each score as it would be typed, neither marked.
///
/// # Panics
///
/// Where either is not a score a game keeps.
fn scores_of(winner: &str, loser: &str) -> (Score, Score) {
    (
        Score::kept(winner, false).expect("a score"),
        Score::kept(loser, false).expect("a score"),
    )
}

/// The game in use in which `winner` beat `loser`.
///
/// # Panics
///
/// Where `winner` or `loser` is not one who plays in the competition, as `competitor_called` says,
/// or no game in use is of `winner` beating `loser`.
fn game_between(
    tournament: &Tournament,
    competition: &Competition,
    told: &CompetitionType,
    winner: &str,
    loser: &str,
) -> GameId {
    let winner = competitor_called(tournament, competition, told, winner);
    let loser = competitor_called(tournament, competition, told, loser);
    competition
        .games()
        .iter()
        .find(|game| !game.archived() && *game.winner() == winner && *game.loser() == loser)
        .map(|game| game.id().clone())
        .expect("No such game has been added.")
}

// What the games are asked -----------------------------------------------------------------------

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
    async fn first_manager(&self) -> croquetscores_domain::accounts::account::AccountId {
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

// What they said ----------------------------------------------------------------------------------

/// Checks the games said yes.
///
/// # Panics
///
/// Where they said no or something else, or the games have not been asked.
#[then(expr = "they say yes")]
fn yes(world: &mut Accounts) {
    assert_eq!(world.tournaments.games_said, Some(GamesSaid::YesOrNo(true)));
}

/// Checks the games said no.
///
/// # Panics
///
/// Where they said yes or something else, or the games have not been asked.
#[then(expr = "they say no")]
fn no(world: &mut Accounts) {
    assert_eq!(
        world.tournaments.games_said,
        Some(GamesSaid::YesOrNo(false))
    );
}

/// Checks the games said `count`.
///
/// # Panics
///
/// Where they said another number or something else, or the games have not been asked.
#[then(expr = "they say {int}")]
fn so_many(world: &mut Accounts, count: u64) {
    assert_eq!(world.tournaments.games_said, Some(GamesSaid::Count(count)));
}

impl Accounts {
    /// The players the games named, where they named players, each as their id is written.
    ///
    /// # Panics
    ///
    /// Where the games named no players, or the games have not been asked.
    fn players_named(&self) -> &std::collections::HashSet<String> {
        match &self.tournaments.games_said {
            Some(GamesSaid::Players(named)) => named,
            said => panic!("The games named no players: they said {said:?}."),
        }
    }
}

impl Accounts {
    /// The rounds of a knockout the games named, where they named rounds.
    ///
    /// # Panics
    ///
    /// Where the games named no rounds, or the games have not been asked.
    fn rounds_named(&self) -> &[u64] {
        match &self.tournaments.games_said {
            Some(GamesSaid::Rounds(named)) => named,
            said => panic!("The games named no rounds: they said {said:?}."),
        }
    }
}

/// Checks the games named no round.
///
/// # Panics
///
/// Where they named one or named no rounds at all, or the games have not been asked.
#[then(expr = "they name no round")]
fn name_no_round(world: &mut Accounts) {
    assert_eq!(world.rounds_named(), &[] as &[u64]);
}

/// Checks the games named the `ordinal` round.
///
/// # Panics
///
/// Where they did not, `ordinal` is not a round a scenario says, they named no rounds at all, or
/// the games have not been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "they name the {word} round")]
fn name_the_round(world: &mut Accounts, ordinal: String) {
    let round = round_index(&ordinal) as u64;
    assert!(
        world.rounds_named().contains(&round),
        "The {ordinal} round is not named."
    );
}

/// Checks the games named the `ordinal` round and no other.
///
/// # Panics
///
/// Where they named others or not it, `ordinal` is not a round a scenario says, they named no
/// rounds at all, or the games have not been asked.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "they name the {word} round alone")]
fn name_the_round_alone(world: &mut Accounts, ordinal: String) {
    assert_eq!(world.rounds_named(), &[round_index(&ordinal) as u64]);
}

/// Checks the games named nobody.
///
/// # Panics
///
/// Where they named somebody or named no players at all, or the games have not been asked.
#[then(expr = "they name nobody")]
fn name_nobody(world: &mut Accounts) {
    assert!(world.players_named().is_empty());
}

/// The id of the player called `name`, as it is written: one of the tournament's own players, or
/// where it has none called that, a player of one of its teams.
///
/// # Panics
///
/// Where neither the tournament nor any of its teams has a player called `name`.
fn player_named(tournament: &Tournament, name: &str) -> String {
    tournament
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map_or_else(
            || team_player_called(tournament, name).to_string(),
            |player| player.id().to_string(),
        )
}

/// Checks the games named `name`.
///
/// # Panics
///
/// Where they did not, neither the tournament looked at nor its teams have a player called `name`,
/// they named no players at all, the games have not been asked, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "they name {string}")]
async fn names(world: &mut Accounts, name: String) {
    let player = player_named(&world.the_tournament().await, &name);
    assert!(
        world.players_named().contains(&player),
        "{name} is not named."
    );
}

/// Checks the games did not name `name`.
///
/// # Panics
///
/// Where they did, neither the tournament looked at nor its teams have a player called `name`, they
/// named no players at all, the games have not been asked, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "they do not name {string}")]
async fn do_not_name(world: &mut Accounts, name: String) {
    let player = player_named(&world.the_tournament().await, &name);
    assert!(!world.players_named().contains(&player), "{name} is named.");
}
