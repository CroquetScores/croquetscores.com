//! The steps of anonymising players, over the world of the application's features about accounts
//! and tournaments: the players chosen, each by what the scenario calls them and the tournament it
//! created as a name, the request sent through the mediator the application's tournaments are stood
//! up in, and what the tournaments and the read models are afterwards. A player anonymised is no
//! longer called what the scenario called them, so they are found afterwards by the id they were
//! chosen by. Included by the steps of anonymising players.

// The steps, each part of what they say in a module of its own.
#[path = "anonymising_players/answered.rs"]
mod answered;
#[path = "anonymising_players/chosen.rs"]
mod chosen;
#[path = "anonymising_players/found.rs"]
mod found;
#[path = "anonymising_players/pairs.rs"]
mod pairs;
#[path = "anonymising_players/recorded.rs"]
mod recorded;
#[path = "anonymising_players/writing.rs"]
mod writing;

use croquetscores_application::operations::tournaments::anonymising::anonymise_players::{
    AnonymisePlayers, ChosenPlayer,
};
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::anonymised_name_of;
use croquetscores_domain::tournaments::tournament::Tournament;

use crate::accounts::Accounts;

impl Accounts {
    /// The tournament the scenario created as `name`, read back afresh.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, nothing keeps tournaments, or nothing is kept
    /// of it.
    async fn tournament_called(&self, name: &str) -> Tournament {
        let id = self.tournament_named(name);
        self.tournaments_keeping()
            .tournament(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of {name}."))
    }

    /// Chooses the player called `name` of the tournament called `tournament`, by their id.
    ///
    /// # Panics
    ///
    /// Where the tournament cannot be read back, as `tournament_called` says, or it has no player
    /// called `name`.
    async fn choose(&mut self, name: &str, tournament: &str) {
        let read = self.tournament_called(tournament).await;
        let player = read
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .unwrap_or_else(|| panic!("{tournament} has no player called {name}."))
            .id()
            .value()
            .to_owned();
        self.tournaments.players_chosen.push((
            name.to_owned(),
            ChosenPlayer {
                tournament: read.id().value().to_owned(),
                team: None,
                player,
                side: None,
            },
        ));
    }

    /// The anonymous name of the player the scenario chose as `name`, which the player's id says.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was chosen.
    fn anonymous_name_of(&self, name: &str) -> String {
        anonymised_name_of(uuid_of(&self.chosen_as(name).player))
    }

    /// The player the scenario chose as `name`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was chosen.
    fn chosen_as(&self, name: &str) -> &ChosenPlayer {
        self.tournaments
            .players_chosen
            .iter()
            .find(|(called, _)| called == name)
            .map_or_else(
                || panic!("No player called {name} was chosen."),
                |(_, chosen)| chosen,
            )
    }

    /// Anonymises the players chosen as the account registered for `address`, noting how many
    /// events the tournament looked at had before.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, nothing keeps tournaments, or no part of the
    /// application has been stood up.
    async fn anonymise_the_chosen(&mut self, address: &str) {
        let account = self.account_id_for(address);
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let players = self
            .tournaments
            .players_chosen
            .iter()
            .map(|(_, chosen)| chosen.clone())
            .collect();
        let chosen_of = |kind: &str| -> Vec<String> {
            self.tournaments
                .writing_chosen
                .iter()
                .filter(|(chosen, ..)| chosen == kind)
                .map(|(.., id)| id.clone())
                .collect()
        };
        let command = AnonymisePlayers::new(
            account.value(),
            players,
            self.tournaments.comment.clone(),
            self.moment(),
        )
        .with_writing(
            chosen_of("commentary"),
            chosen_of("note"),
            self.tournaments.name_to_take_out.clone(),
        );
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Choosing ---------------------------------------------------------------------------------------

// Anonymising ------------------------------------------------------------------------------------

// What the tournaments are afterwards ------------------------------------------------------------

// What the read models answer --------------------------------------------------------------------

// Every event kept, before and after --------------------------------------------------------------

// Finding the players to anonymise ---------------------------------------------------------------

// The record of each anonymising ------------------------------------------------------------------

// Pairs ------------------------------------------------------------------------------------------

// The commentaries and notes the name is taken out of -------------------------------------------
