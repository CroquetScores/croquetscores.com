//! The steps of asking the application's games, over the world of the application's features about
//! accounts and tournaments: what was done to a tournament and its competitions, done to them as
//! they are kept, through the domain, so that what is asked of the games does not wait on the
//! operations that do it; the games asked, as an operation asks them; and what they said. Whatever
//! was done last is what the next thing is done to: the tournament looked at, the competition and
//! the team added last. Included by the steps of asking whether games have been played.

// The steps, each part of what they say in a module of its own.
#[path = "asking_games/asked.rs"]
mod asked;
#[path = "asking_games/done_to_the_competition.rs"]
mod done_to_the_competition;
#[path = "asking_games/done_to_the_tournament.rs"]
mod done_to_the_tournament;
#[path = "asking_games/said.rs"]
mod said;

use std::sync::Arc;

use croquetscores_application::ports::tournaments::games::Games;
use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::{
    Competition, CompetitionId, CompetitionPlayerId, CompetitionType, TestPlayer,
};
use croquetscores_domain::tournaments::team_player::TeamPlayerId;
use croquetscores_domain::tournaments::tournament::{CompetitionShape, Tournament};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;

use crate::accounts::{Accounts, GamesSaid};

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

// What was done to the competition --------------------------------------------------------------

// What the games are asked -----------------------------------------------------------------------

// What they said ----------------------------------------------------------------------------------
