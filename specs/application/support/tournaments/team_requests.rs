//! What every request about a tournament's team shares, over the world of the application's
//! features about accounts and tournaments: the team a scenario names, found among the tournaments
//! it created, and the team and the tournament a request asks about, as their ids are written.
//! Included by the steps of each feature about a team.
use croquetscores_domain::tournaments::team::{Team, TeamId};
use cucumber::given;

use crate::accounts::Accounts;

impl Accounts {
    /// The team called `name` among those of the tournaments the scenario created, so that it is
    /// found whichever tournament the scenario asks about.
    ///
    /// # Panics
    ///
    /// Where nothing keeps tournaments, or reading a tournament's events fails or they are not a
    /// tournament.
    pub(crate) async fn team_called(&self, name: &str) -> Option<Team> {
        let keeping = self.tournaments_keeping();
        for created in &self.tournaments.created {
            if let Some(tournament) = keeping.tournament(created).await
                && let Some(team) = tournament
                    .teams()
                    .into_iter()
                    .find(|team| team.name().to_string() == name)
            {
                return Some(team.clone());
            }
        }
        None
    }

    /// The team a request names, as its id is written: as the scenario wrote it, where it did, and
    /// the team called `name` otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no team and none of the tournaments it created has a team called
    /// `name`; or where reading them fails, as `team_called` says.
    pub(crate) async fn team_asked_about(&self, name: &str) -> String {
        match self.tournaments.team_written_as.clone() {
            Some(written) => written,
            None => self
                .team_called(name)
                .await
                .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
                .id()
                .to_string(),
        }
    }

    /// The tournament a request names, as its id is written, with what it has recorded counted
    /// where there is one, so that what the request leaves recorded can be told from what was
    /// there before.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one; or where it looks at one and
    /// nothing keeps tournaments, or reading its events fails.
    pub(crate) async fn tournament_asked_about(&mut self) -> String {
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        self.tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned())
    }
}

#[given(expr = "the team asked about is one the tournament does not have")]
fn team_not_had(world: &mut Accounts) {
    world.tournaments.team_written_as = Some(TeamId::mint().to_string());
}

#[given(expr = "the team asked about is written as {string}")]
fn team_written_as(world: &mut Accounts, written: String) {
    world.tournaments.team_written_as = Some(written);
}
