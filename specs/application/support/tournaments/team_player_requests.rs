//! What every request about a team's player shares, over the world of the application's features
//! about accounts and tournaments: the team the scenario looks at, which is the one it added last
//! unless it said otherwise, read back from where the tournament is kept; the player it names,
//! found in that team; and the team and the player a request asks about, as their ids are written.
//! Included by the steps of each feature about a team's players.
use croquetscores_domain::tournaments::team::{Team, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerId};
use cucumber::given;

use crate::accounts::Accounts;

impl Accounts {
    /// The id of the team the scenario looks at.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no team.
    pub(crate) fn team_looked_at(&self) -> TeamId {
        self.tournaments
            .team_looking
            .clone()
            .expect("The scenario looks at no team.")
    }

    /// The team looked at, as it is kept, found among the tournaments the scenario created, so that
    /// it is found whichever tournament the scenario asks about.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no team, or none of the tournaments it created has that team; or
    /// where nothing keeps tournaments, or reading a tournament's events fails or they are not a
    /// tournament.
    pub(crate) async fn the_team(&self) -> Team {
        let id = self.team_looked_at();
        let keeping = self.tournaments_keeping();
        for created in &self.tournaments.created {
            if let Some(tournament) = keeping.tournament(created).await
                && let Some(team) = tournament.teams().into_iter().find(|team| team.id() == &id)
            {
                return team.clone();
            }
        }
        panic!("No tournament the scenario created has the team looked at.")
    }

    /// The player of the team looked at called `name`, archived or not.
    ///
    /// # Panics
    ///
    /// Where the team has no player called `name`, or the team cannot be found, as `the_team` says.
    pub(crate) async fn team_player_called(&self, name: &str) -> TeamPlayer {
        self.the_team()
            .await
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .cloned()
            .unwrap_or_else(|| panic!("The team has no player called {name}."))
    }

    /// The team a request about its players names, as its id is written: as the scenario wrote it,
    /// where it did, and the team looked at otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no team and looks at none.
    pub(crate) fn team_of_players_asked_about(&self) -> String {
        self.tournaments
            .team_written_as
            .clone()
            .unwrap_or_else(|| self.team_looked_at().to_string())
    }

    /// The player a request names, as their id is written: as the scenario wrote it, where it did,
    /// and the team's player called `name` otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no player and the team looked at has none called `name`, as
    /// `team_player_called` says.
    pub(crate) async fn team_player_asked_about(&self, name: &str) -> String {
        match self.tournaments.team_player_written_as.clone() {
            Some(written) => written,
            None => self.team_player_called(name).await.id().to_string(),
        }
    }
}

/// Looks at the team called `name`.
///
/// # Panics
///
/// Where none of the tournaments the scenario created has a team called `name`; or where reading
/// them fails, as `team_called` says.
#[given(expr = "the team looked at is {string}")]
async fn team_looked_at(world: &mut Accounts, name: String) {
    let id = world
        .team_called(&name)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
        .id()
        .clone();
    world.tournaments.team_looking = Some(id);
}

#[given(expr = "the team's player asked about is one the team does not have")]
fn player_not_had(world: &mut Accounts) {
    world.tournaments.team_player_written_as = Some(TeamPlayerId::mint().to_string());
}

#[given(expr = "the team's player asked about is written as {string}")]
fn player_written_as(world: &mut Accounts, written: String) {
    world.tournaments.team_player_written_as = Some(written);
}
