//! The steps of anonymising players, over the world of the application's features about accounts
//! and tournaments: the players chosen, each by what the scenario calls them and the tournament it
//! created as a name, the request sent through the mediator the application's tournaments are stood
//! up in, and what the tournaments and the read models are afterwards. A player anonymised is no
//! longer called what the scenario called them, so they are found afterwards by the id they were
//! chosen by. Included by the steps of anonymising players.
use croquetscores_application::operations::tournaments::anonymise_players::{
    AnonymisePlayers, ChosenPlayer,
};
use croquetscores_application::operations::tournaments::public_players_of_tournament::PublicPlayersOfTournament;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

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
        let command = AnonymisePlayers::new(account.value(), players, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

// Choosing ---------------------------------------------------------------------------------------

#[given(expr = "{string} of {string} is chosen to be anonymised")]
async fn chosen(world: &mut Accounts, name: String, tournament: String) {
    world.choose(&name, &tournament).await;
}

#[given(expr = "the team's player {string} of {string} in {string} is chosen to be anonymised")]
async fn team_player_chosen(world: &mut Accounts, name: String, team: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let found = read
        .teams()
        .into_iter()
        .find(|had| had.name().as_str() == team)
        .unwrap_or_else(|| panic!("{tournament} has no team called {team}."));
    let player = found
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{team} has no player called {name}."))
        .id()
        .value()
        .to_owned();
    world.tournaments.players_chosen.push((
        name,
        ChosenPlayer {
            tournament: read.id().value().to_owned(),
            team: Some(found.id().value().to_owned()),
            player,
        },
    ));
}

#[given(expr = "a player of a tournament there is not is chosen to be anonymised")]
fn player_of_none_chosen(world: &mut Accounts) {
    world.tournaments.players_chosen.push((
        String::new(),
        ChosenPlayer {
            tournament: TournamentId::mint().value().to_owned(),
            team: None,
            player: TournamentPlayerId::mint().value().to_owned(),
        },
    ));
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a player {string} does not have is chosen to be anonymised")]
fn player_not_had_chosen(world: &mut Accounts, tournament: String) {
    let id = world.tournament_named(&tournament);
    world.tournaments.players_chosen.push((
        String::new(),
        ChosenPlayer {
            tournament: id.value().to_owned(),
            team: None,
            player: TournamentPlayerId::mint().value().to_owned(),
        },
    ));
}

// Anonymising ------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} anonymises the players chosen")]
async fn anonymises(world: &mut Accounts, address: String) {
    world.anonymise_the_chosen(&address).await;
}

/// Anonymises the players chosen, and expects it done: a scenario that says it was done is not
/// about whether it could be. Those chosen stay chosen, so a scenario that chooses more afterwards
/// asks again for those done already, which anonymises them no further.
///
/// # Panics
///
/// Where it was refused, or as `anonymise_the_chosen` says.
#[given(
    expr = "the reader signed in to the account for {string} has anonymised the players chosen"
)]
async fn has_anonymised(world: &mut Accounts, address: String) {
    world.anonymise_the_chosen(&address).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

// What the tournaments are afterwards ------------------------------------------------------------

/// Checks the player chosen as `name` of the tournament `tournament` is anonymised, and called
/// what an anonymised player is called.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_as` say.
#[then(expr = "the player {string} of {string} is anonymised")]
async fn is_anonymised(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let id = &world.chosen_in(&name, &read).player;
    let player = read
        .players()
        .into_iter()
        .find(|player| player.id().value() == id)
        .unwrap_or_else(|| panic!("{tournament} no longer has {name}."));
    assert!(player.anonymised(), "{player:?}");
    assert_eq!(player.name().as_str(), anonymised_name_of(uuid_of(id)));
}

/// Checks the tournament `tournament` still has a player, or a pair, called `name` and not
/// anonymised.
///
/// # Panics
///
/// Where it has none, or they are anonymised, or as `tournament_called` says.
#[then(regex = r#"^the (?:player|pair) "([^"]*)" of "([^"]*)" is not anonymised$"#)]
async fn is_not_anonymised(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let player = read
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .unwrap_or_else(|| panic!("{tournament} has no player called {name}."));
    assert!(!player.anonymised(), "{player:?}");
}

/// Checks the team's player chosen as `name` is anonymised, and called what an anonymised player
/// is called.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_as` say.
#[then(expr = "the team's player {string} of {string} in {string} is anonymised")]
async fn team_player_is_anonymised(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let written = chosen.team.clone().expect("a team's player was chosen");
    let found = read
        .teams()
        .into_iter()
        .find(|had| had.id().value() == written)
        .unwrap_or_else(|| panic!("{tournament} no longer has {team}."));
    let player = found
        .player_written(&chosen.player)
        .unwrap_or_else(|| panic!("{team} no longer has {name}."));
    assert!(player.anonymised(), "{player:?}");
    assert_eq!(
        player.name().as_str(),
        anonymised_name_of(uuid_of(&chosen.player))
    );
}

impl Accounts {
    /// The player chosen as `name` in `tournament`.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was chosen in it.
    fn chosen_in(&self, name: &str, tournament: &Tournament) -> ChosenPlayer {
        self.tournaments
            .players_chosen
            .iter()
            .find(|(called, chosen)| called == name && chosen.tournament == tournament.id().value())
            .map_or_else(
                || panic!("No player called {name} was chosen there."),
                |(_, chosen)| chosen.clone(),
            )
    }
}

// What the read models answer --------------------------------------------------------------------

/// Checks the player who was `name` is listed by the name an anonymised player is called.
///
/// # Panics
///
/// Where they are not, or nothing was listed, or no player called `name` was chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player who was {string} is answered by their anonymous name")]
fn answered_anonymously(world: &mut Accounts, name: String) {
    let anonymous = world.anonymous_name_of(&name);
    let listed = world
        .tournaments
        .players_listed
        .as_deref()
        .unwrap_or_default();
    assert!(
        listed.iter().any(|player| player.name == anonymous),
        "{anonymous} was not answered: {listed:?}"
    );
}

/// Checks no player called `name` is listed.
///
/// # Panics
///
/// Where one is, or nothing was listed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is not answered")]
fn not_answered(world: &mut Accounts, name: String) {
    let listed = world
        .tournaments
        .players_listed
        .as_deref()
        .expect("the players were listed");
    assert!(
        listed.iter().all(|player| player.name != name),
        "{name} was answered."
    );
}

/// Checks the player who was `name` is listed in the competition `competition`.
///
/// # Panics
///
/// Where they are not, or nothing was listed, or no player called `name` was chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player who was {string} is answered in the competition {string}")]
fn answered_in(world: &mut Accounts, name: String, competition: String) {
    let anonymous = world.anonymous_name_of(&name);
    let listed = world
        .tournaments
        .players_listed
        .as_deref()
        .expect("the players were listed");
    let player = listed
        .iter()
        .find(|player| player.name == anonymous)
        .unwrap_or_else(|| panic!("{anonymous} was not answered."));
    assert!(
        player.competitions.contains(&competition),
        "{anonymous} was not answered in {competition}."
    );
}

/// Checks the tournament's public players include the player who was `name`, by the name an
/// anonymised player is called. Not by place: they are answered in order of name, and the
/// anonymous name sorts among the others by what the id happened to be.
///
/// # Panics
///
/// Where none is, or no players' page was answered, or no player called `name` was chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "a player answered is the anonymous name of the player who was {string}")]
fn public_is_anonymous(world: &mut Accounts, name: String) {
    let anonymous = world.anonymous_name_of(&name);
    let answered = world.public_players_answered();
    assert!(
        answered.iter().any(|player| player.name == anonymous),
        "{anonymous} was not answered: {answered:?}"
    );
}

/// Checks the player who was `name` is found at the slug an anonymised player is found at.
///
/// # Panics
///
/// Where they are found elsewhere, or not answered, or no players' page was answered, or no player
/// called `name` was chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player who was {string} is answered as found at their anonymous slug")]
fn found_at_anonymous_slug(world: &mut Accounts, name: String) {
    let chosen = world.chosen_as(&name).player.clone();
    let anonymous = anonymised_name_of(uuid_of(&chosen));
    let player = world
        .public_players_answered()
        .iter()
        .find(|player| player.name == anonymous)
        .unwrap_or_else(|| panic!("{anonymous} was not answered."));
    assert!(
        player.address.ends_with(&format!(
            "/players/{}",
            anonymised_slug_of(uuid_of(&chosen))
        )),
        "{} is not their anonymous slug.",
        player.address
    );
}

/// Checks no event read holds `words`, in anything it carried.
///
/// # Panics
///
/// Where one does, or no events were read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no event answered holds {string}")]
fn no_event_holds(world: &mut Accounts, words: String) {
    let read = world
        .tournaments
        .events_read
        .as_ref()
        .expect("the events were read");
    assert!(!read.events.is_empty(), "no events were read");
    for event in &read.events {
        let carried = event.carried.to_string();
        assert!(
            !carried.contains(&words),
            "{} holds it: {carried}",
            event.kind
        );
    }
}

/// Checks the first game listed is won by the player who was `name`, by the name an anonymised
/// player is called.
///
/// # Panics
///
/// Where it is won by another, or no game was listed, or no player called `name` was chosen.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game answered is won by the player who was {string}")]
fn first_won_by(world: &mut Accounts, name: String) {
    let anonymous = world.anonymous_name_of(&name);
    assert_eq!(world.first_game_listed().winner, anonymous);
}

/// Checks the first game listed is lost by `name`.
///
/// # Panics
///
/// Where it is lost by another, or no game was listed.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first game answered is lost by {string}")]
fn first_lost_by(world: &mut Accounts, name: String) {
    assert_eq!(world.first_game_listed().loser, name);
}

impl Accounts {
    /// The first game listed.
    ///
    /// # Panics
    ///
    /// Where no game was listed, or listing was refused.
    fn first_game_listed(
        &self,
    ) -> &croquetscores_application::operations::competitions::games_of_competition::ListedGame
    {
        self.tournaments
            .games_listed
            .as_deref()
            .and_then(<[_]>::first)
            .expect("a game was listed")
    }

    /// The tournament's own players on the players' page last read.
    ///
    /// # Panics
    ///
    /// Where no players' page was answered.
    fn public_players_answered(
        &self,
    ) -> &[croquetscores_application::operations::tournaments::public_players_of_tournament::PlayerOfPlayers]
{
        &self
            .page_answered_as::<croquetscores_application::operations::tournaments::public_players_of_tournament::TournamentPlayersToRead>()
            .players
    }
}

/// Asks for the players' page of the tournament at `address`, as `reading_public_players.rs` does;
/// its own steps are not included beside those of listing a tournament's players, which share the
/// names of their helpers.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public players of the tournament at {string} are asked for")]
async fn public_players_asked_for(world: &mut Accounts, address: String) {
    let outcome = world
        .mediator()
        .query(PublicPlayersOfTournament {
            website: "croquetscores.com".to_owned(),
            address,
        })
        .await;
    world.page_answered(outcome, |page| page.tournament.clone());
}

// Every event kept, before and after --------------------------------------------------------------

/// Notes every event kept of every tournament the scenario created, as it was kept.
///
/// # Panics
///
/// Where nothing keeps tournaments, or reading their events fails.
#[given(expr = "every event is noted")]
async fn every_event_noted(world: &mut Accounts) {
    world.tournaments.events_noted = world.every_event().await;
}

/// Checks every event kept of every tournament the scenario created is as it was noted.
///
/// # Panics
///
/// Where one is not, or there are more or fewer, or nothing was noted.
#[then(expr = "every event is kept exactly as it was noted")]
async fn kept_as_noted(world: &mut Accounts) {
    assert!(
        !world.tournaments.events_noted.is_empty(),
        "nothing was noted"
    );
    assert_eq!(world.every_event().await, world.tournaments.events_noted);
}

impl Accounts {
    /// Every event kept of every tournament the scenario created, as it was kept, tournament by
    /// tournament.
    async fn every_event(&self) -> Vec<serde_json::Value> {
        let mut every = Vec::new();
        for (_, id) in &self.tournaments.by_name {
            for event in self.tournaments_keeping().tournament_events(id).await {
                every.push(serde_json::json!({ "name": event.name(), "data": event.data() }));
            }
        }
        every
    }
}
