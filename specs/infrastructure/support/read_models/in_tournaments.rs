//! The steps of a tournament's teams, their players and its competitions, and of what an app and
//! the players' pages are told of what is in it, over the world of the tournaments the read models
//! hold, in `support/read_models/held_tournaments.rs`. Each is added and changed by the tournament
//! itself, so that what the read model is given is what the application would give it, and what it
//! answers is asked as the application asks. Included by the steps of the features about what is in
//! a tournament.

// The steps, each part of what they say in a module of its own.
#[path = "in_tournaments/competitions.rs"]
mod competitions;
#[path = "in_tournaments/for_apps.rs"]
mod for_apps;
#[path = "in_tournaments/held.rs"]
mod held;
#[path = "in_tournaments/pages.rs"]
mod pages;
#[path = "in_tournaments/teams.rs"]
mod teams;

use std::sync::Arc;

use croquetscores_application::operations::tournaments::itself::tournament_contents::{
    CompetitionForApps, PlayerForApps, TeamForApps, TournamentContents as _, TournamentForAppsRead,
};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::{
    PeopleOfTournament, PlayerOfTournamentPage, TeamPlayerOfTournamentPage,
};
use croquetscores_domain::tournaments::team::TeamDetails;
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use serde_json::Value;

use crate::held_tournaments::{HeldTournaments, TeamMade, TeamPlayerMade};

/// The website every tournament is on, where a scenario names none.
const ITS_WEBSITE: &str = "croquetscores.com";

/// A competition of one game a match.
///
/// # Panics
///
/// Never in practice: one is a best of.
fn one() -> BestOf {
    BestOf::new(1.0).expect("a best of")
}

/// The competition's name `name`.
///
/// # Panics
///
/// Where `name` is not one a competition can have, which is a fault in the scenario. Otherwise
/// never in practice: only where `CompetitionName::new` does, and it says why it does not.
fn named(name: &str) -> CompetitionName {
    CompetitionName::new(name).expect("a name")
}

impl HeldTournaments {
    /// The id of the tournament `called`, as it is written.
    ///
    /// # Panics
    ///
    /// Where no tournament called `called` was created.
    pub(crate) fn the_id_of(&self, called: &str) -> String {
        self.made
            .iter()
            .find(|(each, _, _)| each == called)
            .unwrap_or_else(|| panic!("No tournament called {called} was created."))
            .1
            .value()
            .to_owned()
    }

    /// The team called `name` that was added to `tournament`.
    ///
    /// # Panics
    ///
    /// Where `tournament` has no team called `name`.
    fn the_team_made(&mut self, name: &str, tournament: &str) -> &mut TeamMade {
        self.in_it
            .teams
            .iter_mut()
            .find(|made| made.name == name && made.tournament == tournament)
            .unwrap_or_else(|| panic!("{tournament} has no team called {name}."))
    }

    /// The player called `name` that was added to `team` of `tournament`.
    ///
    /// # Panics
    ///
    /// Where `team` of `tournament` has no player called `name`.
    fn the_team_player_made(&self, name: &str, team: &str, tournament: &str) -> TeamPlayerMade {
        self.in_it
            .team_players
            .iter()
            .find(|made| made.name == name && made.team == team && made.tournament == tournament)
            .cloned()
            .unwrap_or_else(|| panic!("{team} of {tournament} has no player called {name}."))
    }

    /// The team said again as it is now, since an update says everything it is.
    ///
    /// # Panics
    ///
    /// Where `tournament` has no team called `name`; or, as `done_to` does, where no tournament
    /// called `tournament` was created, it refuses the change, or the read models do not take what
    /// it records. Otherwise never in practice: only where `Tournament::update_team` does, and it
    /// says why it does not.
    async fn team_updated(&mut self, name: &str, tournament: &str) {
        let team = self.the_team_made(name, tournament).clone();
        self.done_to(tournament, |each, by, at| {
            let details = TeamDetails {
                name: &team.called,
                short_name: &team.short_name,
                flag: None,
            };
            each.update_team(&team.id, &details, by, at)
        })
        .await;
    }

    /// The tournament an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for, or none was read.
    fn read_for_an_app(&self) -> &TournamentForAppsRead {
        self.in_it
            .read
            .expect_found("No tournament was asked for.", "No tournament was read.")
    }

    /// The player called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no player called
    /// `name` was read.
    fn player_read(&self, name: &str) -> &PlayerForApps {
        self.read_for_an_app()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The team called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no team called
    /// `name` was read.
    fn team_read(&self, name: &str) -> &TeamForApps {
        self.read_for_an_app()
            .teams
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The competition called `name` an app was told of.
    ///
    /// # Panics
    ///
    /// Where no tournament was asked for or read, as `read_for_an_app` does, or no competition
    /// called `name` was read.
    fn competition_read(&self, name: &str) -> &CompetitionForApps {
        self.read_for_an_app()
            .competitions
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The people of the tournament the players' pages were told of.
    ///
    /// # Panics
    ///
    /// Where nobody was asked for, or the asking failed.
    pub(crate) fn people_read(&self) -> &PeopleOfTournament {
        self.in_it
            .people
            .as_ref()
            .expect("Nobody was asked for.")
            .as_ref()
            .unwrap_or_else(|failure| panic!("Nobody was read back: {failure}"))
    }

    /// The player called `name` the players' pages were told of.
    ///
    /// # Panics
    ///
    /// As `people_read` does, where nobody was asked for or the asking failed, or where no player
    /// called `name` was read.
    fn player_of_the_pages(&self, name: &str) -> &PlayerOfTournamentPage {
        self.people_read()
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// The player called `name` of `team` the players' pages were told of.
    ///
    /// # Panics
    ///
    /// As `people_read` does, where nobody was asked for or the asking failed, or where `team` was
    /// not read with a player called `name`.
    fn team_player_of_the_pages(&self, name: &str, team: &str) -> &TeamPlayerOfTournamentPage {
        self.people_read()
            .teams
            .iter()
            .find(|each| each.name == team)
            .and_then(|team| team.players.iter().find(|each| each.name == name))
            .unwrap_or_else(|| panic!("{name} was not read."))
    }

    /// What the read model holds of the team player called `name`.
    ///
    /// # Panics
    ///
    /// Where it holds no team player called `name`.
    fn held_team_player(&self, name: &str) -> &Value {
        self.in_it
            .team_players_held
            .iter()
            .find(|held| held["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not held: {:?}", self.in_it.team_players_held))
    }

    /// The tournament whose id is written `id` asked for as the API asks, in a request of its own.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `standing` does, or the asking fails.
    async fn ask_for_an_app(&mut self, website: &str, id: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async { contents.tournament(website, id).await })
            .await
            .expect("read");
        self.in_it.read = read.into();
    }

    /// The competition `competition` of `tournament` asked for as the API asks, in a request of its
    /// own.
    ///
    /// # Panics
    ///
    /// Where the scenario's database cannot be made, as `standing` does, or the asking fails.
    async fn ask_for_a_competition(&mut self, tournament: &str, competition: &str) {
        let standing = self.standing().await;
        let contents = Arc::clone(&standing.contents);
        let read = standing
            .unit_of_work
            .in_transaction(|| async {
                contents
                    .competition(ITS_WEBSITE, tournament, competition)
                    .await
            })
            .await
            .expect("read");
        self.in_it.competition = Some(read);
    }
}

// Its teams and their players ---------------------------------------------------------------------

// Its competitions --------------------------------------------------------------------------------

// What an app is told -----------------------------------------------------------------------------

// What the players' pages are told ----------------------------------------------------------------

// What is held of a team's players -----------------------------------------------------------------
