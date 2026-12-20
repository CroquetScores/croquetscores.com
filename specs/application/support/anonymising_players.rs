//! The steps of anonymising players, over the world of the application's features about accounts
//! and tournaments: the players chosen, each by what the scenario calls them and the tournament it
//! created as a name, the request sent through the mediator the application's tournaments are stood
//! up in, and what the tournaments and the read models are afterwards. A player anonymised is no
//! longer called what the scenario called them, so they are found afterwards by the id they were
//! chosen by. Included by the steps of anonymising players.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::anonymise_players::{
    AnonymisePlayers, ChosenPlayer,
};
use croquetscores_application::operations::tournaments::players_to_anonymise::{
    PlayerToAnonymise, PlayersToAnonymise, PlayersToAnonymiseFound, WritingKind, WritingToAnonymise,
};
use croquetscores_application::operations::tournaments::public_players_of_tournament::PublicPlayersOfTournament;
use croquetscores_domain::anonymisings::anonymising::{Anonymising, AnonymisingId};
use croquetscores_domain::events::Event;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::PairSide;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use croquetscores_domain::tournaments::commentary::{Commentary, CommentaryId};
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use croquetscores_domain::tournaments::tournament::{Tournament, TournamentId};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};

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
            side: None,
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
            side: None,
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
            side: None,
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
#[when(expr = "the public players of the tournament at {string} are asked for once anonymised")]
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

// Finding the players to anonymise ---------------------------------------------------------------

impl Accounts {
    /// Searches for the players to anonymise by `text`, as the account registered for `address`.
    ///
    /// # Panics
    ///
    /// Where no account was registered for `address`, or no part of the application has been stood
    /// up.
    async fn search_to_anonymise(&mut self, address: &str, text: String) {
        let account = self.account_id_for(address);
        self.tournaments.searched_for.clone_from(&text);
        let outcome = self
            .mediator()
            .query(PlayersToAnonymise {
                account: account.value().to_owned(),
                text,
            })
            .await;
        self.tournaments.to_anonymise = self.answered_or_refused(outcome);
    }

    /// What the last search for players to anonymise answered.
    ///
    /// # Panics
    ///
    /// Where none was answered.
    fn found_to_anonymise(&self) -> &PlayersToAnonymiseFound {
        self.tournaments
            .to_anonymise
            .as_ref()
            .expect("the players to anonymise were found")
    }

    /// The player found to anonymise called `name`, as their tournament has it.
    ///
    /// # Panics
    ///
    /// Where none was found, or none is called `name`.
    fn found_called(&self, name: &str) -> &PlayerToAnonymise {
        let found = &self.found_to_anonymise().players;
        found
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not found: {found:?}"))
    }

    /// The first player found to anonymise.
    ///
    /// # Panics
    ///
    /// Where none was found.
    fn first_found(&self) -> &PlayerToAnonymise {
        self.found_to_anonymise()
            .players
            .first()
            .expect("a player was found")
    }
}

#[when(
    expr = "the reader signed in to the account for {string} searches for players to anonymise called {string}"
)]
async fn searches_to_anonymise(world: &mut Accounts, address: String, text: String) {
    world.search_to_anonymise(&address, text).await;
}

/// Searches for the players to anonymise, and expects it answered.
///
/// # Panics
///
/// Where it was refused, or as `search_to_anonymise` says.
#[given(
    expr = "the reader signed in to the account for {string} has searched for players to anonymise called {string}"
)]
async fn has_searched_to_anonymise(world: &mut Accounts, address: String, text: String) {
    world.search_to_anonymise(&address, text).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is found to anonymise")]
fn found_to_anonymise(world: &mut Accounts, name: String) {
    world.found_called(&name);
}

/// Checks no player called `name` was found to anonymise.
///
/// # Panics
///
/// Where one was, or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "no player {string} is found to anonymise")]
fn not_found_to_anonymise(world: &mut Accounts, name: String) {
    let found = &world.found_to_anonymise().players;
    assert!(
        found.iter().all(|player| player.name != name),
        "{name} was found."
    );
}

/// Checks how many players were found to anonymise.
///
/// # Panics
///
/// Where another number were, or nothing was answered.
#[then(regex = r"^(\d+) players? (?:is|are) found to anonymise$")]
fn so_many_found_to_anonymise(world: &mut Accounts, count: usize) {
    assert_eq!(world.found_to_anonymise().players.len(), count);
}

/// Checks the player found to anonymise called `name` is of the tournament `tournament`.
///
/// # Panics
///
/// Where they are of another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of the tournament {string}")]
fn found_of_tournament(world: &mut Accounts, name: String, tournament: String) {
    assert_eq!(world.found_called(&name).tournament, tournament);
}

/// Checks the tournament of the player found to anonymise called `name` starts on `day`.
///
/// # Panics
///
/// Where it starts on another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of a tournament that starts on {string}")]
fn found_starting(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.found_called(&name).starts, day);
}

/// Checks the tournament of the player found to anonymise called `name` is on `website`.
///
/// # Panics
///
/// Where it is on another, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of a tournament on {string}")]
fn found_on_website(world: &mut Accounts, name: String, website: String) {
    assert_eq!(world.found_called(&name).website, website);
}

/// Checks the player found to anonymise called `name` played for the team `team`.
///
/// # Panics
///
/// Where they played for another, or for none, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} found to anonymise is of the team {string}")]
fn found_of_team(world: &mut Accounts, name: String, team: String) {
    assert_eq!(
        world.found_called(&name).team.as_deref(),
        Some(team.as_str())
    );
}

/// Checks whether the player found to anonymise called `name` is said to be archived.
///
/// # Panics
///
/// Where it is said otherwise, or as `found_called` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" found to anonymise is (not )?said to be archived$"#)]
fn found_archived(world: &mut Accounts, name: String, not: String) {
    assert_eq!(world.found_called(&name).archived, not.is_empty());
}

/// Checks the first player found to anonymise is called `name`.
///
/// # Panics
///
/// Where they are called otherwise, or nobody was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player found to anonymise is {string}")]
fn first_found_is(world: &mut Accounts, name: String) {
    assert_eq!(world.first_found().name, name);
}

/// Checks the first player found to anonymise is of the tournament `tournament`.
///
/// # Panics
///
/// Where they are of another, or nobody was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player found to anonymise is of the tournament {string}")]
fn first_found_of(world: &mut Accounts, tournament: String) {
    assert_eq!(world.first_found().tournament, tournament);
}

/// Checks whether the search for players to anonymise said there are more.
///
/// # Panics
///
/// Where it said otherwise, or nothing was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the search for players to anonymise (said|did not say) there are more$")]
fn more_to_anonymise(world: &mut Accounts, said: String) {
    assert_eq!(world.found_to_anonymise().more, said == "said");
}

impl Accounts {
    /// Chooses every player the last search found to anonymise, as it found them, and anonymises
    /// them as the account registered for `address`.
    ///
    /// # Panics
    ///
    /// Where nothing was found, or as `anonymise_the_chosen` says.
    async fn anonymise_the_found(&mut self, address: &str) {
        let found: Vec<(String, ChosenPlayer)> = self
            .found_to_anonymise()
            .players
            .iter()
            .map(|player| {
                (
                    player.name.clone(),
                    ChosenPlayer {
                        tournament: player.tournament_id.clone(),
                        team: player.team_id.clone(),
                        player: player.player_id.clone(),
                        side: player.side.map(|side| side.as_str().to_owned()),
                    },
                )
            })
            .collect();
        self.tournaments.players_chosen.extend(found);
        self.anonymise_the_chosen(address).await;
    }
}

#[when(expr = "the reader signed in to the account for {string} anonymises the players found")]
async fn anonymises_found(world: &mut Accounts, address: String) {
    world.anonymise_the_found(&address).await;
}

/// Anonymises the players found, and expects it done.
///
/// # Panics
///
/// Where it was refused, or as `anonymise_the_found` says.
#[given(expr = "the reader signed in to the account for {string} has anonymised the players found")]
async fn has_anonymised_found(world: &mut Accounts, address: String) {
    world.anonymise_the_found(&address).await;
    assert!(world.failure.is_none(), "{:?}", world.failure);
}

/// Checks the player of the team `team` chosen as `name` is anonymised.
///
/// # Panics
///
/// Where they are not, or as `tournament_called` and `chosen_in` say.
#[then(expr = "the player {string} of the team {string} of {string} is anonymised")]
async fn of_team_is_anonymised(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    team_player_is_anonymised(world, name, team, tournament).await;
}

// The record of each anonymising ------------------------------------------------------------------

// A feature's text cannot hold a line break, so a comment of more than one line says each as `\n`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment given is {string}")]
fn the_comment_given_is(world: &mut Accounts, comment: String) {
    world.tournaments.comment = comment.replace("\\n", "\n");
}

#[given(expr = "the comment given is {int} characters long")]
fn the_comment_given_is_long(world: &mut Accounts, count: usize) {
    world.tournaments.comment = "x".repeat(count);
}

impl Accounts {
    /// The last anonymising kept, rebuilt from its stream.
    ///
    /// # Panics
    ///
    /// Where none is kept, or its stream does not make one, or nothing keeps tournaments.
    async fn last_anonymising(&self) -> Anonymising {
        let kept = self.tournaments_keeping().anonymisings_kept().await;
        let stream = kept.last().expect("an anonymising is kept");
        let events = self.tournaments_keeping().stream_events(stream).await;
        let id = AnonymisingId::from_str(stream).expect("an anonymising's id");
        Anonymising::from_stream(id, &events).expect("an anonymising")
    }
}

/// Checks `count` anonymisings are kept.
///
/// # Panics
///
/// Where some other number is, or nothing keeps tournaments.
#[then(regex = r"^(no|\d+) anonymisings? (?:is|are) recorded$")]
async fn anonymisings_recorded(world: &mut Accounts, count: String) {
    let expected = if count == "no" {
        0
    } else {
        count.parse().expect("a count")
    };
    assert_eq!(
        world.tournaments_keeping().anonymisings_kept().await.len(),
        expected
    );
}

/// Checks the last anonymising kept has `comment`, exactly.
///
/// # Panics
///
/// Where it has another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded has the comment {string}")]
async fn last_anonymising_has_the_comment(world: &mut Accounts, comment: String) {
    assert_eq!(world.last_anonymising().await.comment(), comment);
}

/// Checks the last anonymising kept chose the tournament's own player chosen as `name`.
///
/// # Panics
///
/// Where it did not, or as `last_anonymising`, `tournament_called` and `chosen_in` say.
#[then(expr = "the last anonymising recorded chose {string} of {string}")]
async fn last_anonymising_chose(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let anonymising = world.last_anonymising().await;
    assert!(
        anonymising
            .players()
            .iter()
            .any(|kept| kept.team().is_none()
                && kept.tournament().value() == chosen.tournament
                && kept.player() == chosen.player),
        "{:?}",
        anonymising.players()
    );
}

/// Checks the last anonymising kept chose the team's player chosen as `name`.
///
/// # Panics
///
/// Where it did not, or as `last_anonymising`, `tournament_called` and `chosen_in` say.
#[then(
    expr = "the last anonymising recorded chose the team's player {string} of {string} in {string}"
)]
async fn last_anonymising_chose_the_team_player(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let written = chosen.team.clone().expect("a team's player was chosen");
    let anonymising = world.last_anonymising().await;
    assert!(
        anonymising.players().iter().any(|kept| kept
            .team()
            .is_some_and(|kept| kept.value() == written)
            && kept.tournament().value() == chosen.tournament
            && kept.player() == chosen.player),
        "{team}: {:?}",
        anonymising.players()
    );
}

/// Checks the last anonymising kept was caused by the account registered for `address`.
///
/// # Panics
///
/// Where it was caused by another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded was caused by the account for {string}")]
async fn last_anonymising_caused_by(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let anonymising = world.last_anonymising().await;
    let kept = world
        .tournaments_keeping()
        .stream_events(anonymising.id().value())
        .await;
    assert_eq!(
        kept.first().and_then(Event::created_by),
        Some(account.value())
    );
}

/// Checks the last anonymising kept was recorded at `moment`.
///
/// # Panics
///
/// Where it was recorded at another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded happened at {string}")]
async fn last_anonymising_happened_at(world: &mut Accounts, at: String) {
    assert_eq!(world.last_anonymising().await.recorded_at(), moment(&at));
}

// Pairs ------------------------------------------------------------------------------------------

/// Chooses the `side` side of the player chosen last, which the step before chose.
fn side_chosen_last(world: &mut Accounts, side: &str) {
    let (_, chosen) = world
        .tournaments
        .players_chosen
        .last_mut()
        .expect("a player was chosen");
    chosen.side = Some(side.to_owned());
}

#[given(
    regex = r#"^the (first|second) side of "([^"]*)" of "([^"]*)" is chosen to be anonymised$"#
)]
async fn side_chosen(world: &mut Accounts, side: String, name: String, tournament: String) {
    world.choose(&name, &tournament).await;
    side_chosen_last(world, &side);
}

#[given(
    regex = r#"^the (first|second) side of the team's player "([^"]*)" of "([^"]*)" in "([^"]*)" is chosen to be anonymised$"#
)]
async fn side_of_team_player_chosen(
    world: &mut Accounts,
    side: String,
    name: String,
    team: String,
    tournament: String,
) {
    team_player_chosen(world, name, team, tournament).await;
    side_chosen_last(world, &side);
}

/// Checks the player found as `name` was found by the side the step says, or by neither.
///
/// # Panics
///
/// Where they were found by another, or no player called `name` was found.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" found to anonymise is said to be found by (its first|its second|neither) side$"#
)]
fn found_by_side(world: &mut Accounts, name: String, side: String) {
    let expected = match side.as_str() {
        "its first" => Some(PairSide::First),
        "its second" => Some(PairSide::Second),
        _ => None,
    };
    let found = world.found_called(&name);
    assert_eq!(found.side, expected, "{found:?}");
}

// The pair chosen as `name` in `tournament`, as the tournament has it now.
async fn pair_now(world: &Accounts, name: &str, tournament: &str) -> (String, String) {
    let read = world.tournament_called(tournament).await;
    let id = world.chosen_in(name, &read).player;
    let pair = read
        .players()
        .into_iter()
        .find(|player| player.id().value() == id)
        .unwrap_or_else(|| panic!("{tournament} no longer has {name}."));
    assert!(pair.anonymised(), "{pair:?}");
    (pair.name().as_str().to_owned(), id)
}

/// Checks the pair chosen as `name` is called by the anonymous name in place of one side and
/// `partner` in the other's, in whichever order the pair was.
///
/// # Panics
///
/// Where it is called anything else, or as `pair_now` says.
#[then(expr = "the pair that was {string} in {string} keeps the partner {string}")]
async fn pair_keeps_the_partner(
    world: &mut Accounts,
    name: String,
    tournament: String,
    partner: String,
) {
    let (called, id) = pair_now(world, &name, &tournament).await;
    let anonymous = anonymised_name_of(uuid_of(&id));
    assert!(
        called == format!("{anonymous} & {partner}")
            || called == format!("{partner} & {anonymous}"),
        "{called}"
    );
}

/// Checks the pair chosen as `name` is called by the anonymous name alone.
///
/// # Panics
///
/// Where it is called anything else, or as `pair_now` says.
#[then(expr = "the pair that was {string} in {string} is called by its id alone")]
async fn pair_called_by_id(world: &mut Accounts, name: String, tournament: String) {
    let (called, id) = pair_now(world, &name, &tournament).await;
    assert_eq!(called, anonymised_name_of(uuid_of(&id)));
}

// The commentaries and notes the name is taken out of -------------------------------------------

/// What the scenario calls a kind of writing: `commentary` or `note`.
fn kind_said(kind: WritingKind) -> &'static str {
    match kind {
        WritingKind::Commentary => "commentary",
        WritingKind::Note => "note",
    }
}

impl Accounts {
    /// The commentaries and notes the last search found.
    fn writing_found(&self) -> &[WritingToAnonymise] {
        &self.found_to_anonymise().writing
    }

    /// The writing found of `kind` called `title`, of the tournament created as `tournament`.
    fn writing_found_called(
        &self,
        kind: &str,
        title: &str,
        tournament: &str,
    ) -> Option<&WritingToAnonymise> {
        let id = self.tournament_named(tournament);
        self.writing_found().iter().find(|found| {
            kind_said(found.kind) == kind
                && found.title == title
                && found.tournament_id == id.value()
        })
    }

    /// The id of the `kind` first called `title` of the tournament created as `tournament`: as it
    /// was chosen where it was, since the name may since have been taken out of its title, and
    /// otherwise as it is called now.
    async fn first_called(&self, kind: &str, title: &str, tournament: &str) -> String {
        if let Some((.., id)) =
            self.tournaments
                .writing_chosen
                .iter()
                .find(|(chosen, called, created, _)| {
                    chosen == kind && called == title && created == tournament
                })
        {
            return id.clone();
        }
        let id = self.tournament_named(tournament);
        if kind == "commentary" {
            self.commentary_in(&id, title).await.value().to_owned()
        } else {
            self.manager_note_in(&id, title).await.value().to_owned()
        }
    }

    /// The commentary first called `title` of `tournament`, as its events now make it.
    async fn commentary_first_called(&self, title: &str, tournament: &str) -> Commentary {
        let id = CommentaryId::from_str(&self.first_called("commentary", title, tournament).await)
            .expect("a commentary's id");
        self.commentaries_keeping()
            .commentary(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of the commentary {title}."))
    }

    /// The note first called `title` of `tournament`, as its events now make it.
    async fn note_first_called(&self, title: &str, tournament: &str) -> ManagerNote {
        let id = ManagerNoteId::from_str(&self.first_called("note", title, tournament).await)
            .expect("a note's id");
        self.manager_notes_keeping()
            .manager_note(&id)
            .await
            .unwrap_or_else(|| panic!("Nothing is kept of the note {title}."))
    }

    /// What the last anonymising kept calls the person in the writing it took the name out of.
    async fn last_anonymous_name(&self) -> String {
        anonymised_name_of(self.last_anonymising().await.id().uuid())
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^(the|no) (commentary|note) "([^"]*)" of "([^"]*)" is found to anonymise$"#)]
fn writing_found(
    world: &mut Accounts,
    the: String,
    kind: String,
    title: String,
    tournament: String,
) {
    let found = world
        .writing_found_called(&kind, &title, &tournament)
        .is_some();
    assert_eq!(found, the == "the", "{:?}", world.writing_found());
}

#[then(regex = r"^(\d+) (?:commentary or note is|commentaries or notes are) found to anonymise$")]
fn so_much_writing_found(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.writing_found().len(),
        count,
        "{:?}",
        world.writing_found()
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the commentary {string} found to anonymise is of {string}, which starts on {string}, on {string}"
)]
fn writing_found_of(
    world: &mut Accounts,
    title: String,
    tournament: String,
    starts: String,
    website: String,
) {
    let found = world
        .writing_found()
        .iter()
        .find(|found| found.title == title)
        .unwrap_or_else(|| panic!("{title} was not found."));
    assert_eq!(
        (
            found.tournament.as_str(),
            found.starts.as_str(),
            found.website.as_str()
        ),
        (tournament.as_str(), starts.as_str(), website.as_str())
    );
}

#[then("it is said that more commentaries and notes were found")]
fn more_writing_found(world: &mut Accounts) {
    assert!(world.found_to_anonymise().more_writing);
}

/// Starts `count` commentaries on the tournament `name`, each titled `title` and a number, as the
/// account that created it.
///
/// # Panics
///
/// Where starting one fails, or as `has_started_the_commentary` says.
#[given(
    expr = "{int} commentaries titled {string} followed by a number have been started on {string}"
)]
async fn so_many_commentaries(world: &mut Accounts, count: usize, title: String, name: String) {
    let tournament = world.tournament_named(&name);
    let account = world.account_id_for("organiser@example.com");
    for number in 1..=count {
        let command = world.start_of(
            account.value(),
            tournament.value(),
            &format!("{title} {number}"),
        );
        world.mediator().send(command).await.expect("started");
    }
}

/// Takes the name searched for out of every commentary and note the last search found, as the
/// account registered for `address`.
#[when(
    expr = "the reader signed in to the account for {string} anonymises the commentaries and notes found"
)]
async fn anonymises_writing_found(world: &mut Accounts, address: String) {
    let found: Vec<(String, String, String, String)> = world
        .writing_found()
        .iter()
        .map(|found| {
            (
                kind_said(found.kind).to_owned(),
                found.title.clone(),
                found.tournament.clone(),
                found.id.clone(),
            )
        })
        .collect();
    world.tournaments.writing_chosen.extend(found);
    world.tournaments.name_to_take_out = world.tournaments.searched_for.clone();
    world.anonymise_the_chosen(&address).await;
}

#[then(expr = "the commentary first called {string} of {string} no longer says {string}")]
async fn no_longer_says(world: &mut Accounts, title: String, tournament: String, name: String) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    assert!(
        !commentary.title().as_str().contains(&name),
        "{}",
        commentary.title()
    );
}

#[given(expr = "the name to take out is {string}")]
fn name_to_take_out(world: &mut Accounts, name: String) {
    world.tournaments.name_to_take_out = name;
}

#[given(
    regex = r#"^the (commentary|note) "([^"]*)" of "([^"]*)" is chosen to have the name taken out$"#
)]
async fn writing_chosen(world: &mut Accounts, kind: String, title: String, tournament: String) {
    let id = world.first_called(&kind, &title, &tournament).await;
    world
        .tournaments
        .writing_chosen
        .push((kind, title, tournament, id));
}

#[given(regex = r"^a (commentary|note) there is not is chosen to have the name taken out$")]
fn writing_of_none_chosen(world: &mut Accounts, kind: String) {
    let id = if kind == "commentary" {
        CommentaryId::mint().value().to_owned()
    } else {
        ManagerNoteId::mint().value().to_owned()
    };
    world
        .tournaments
        .writing_chosen
        .push((kind, String::new(), String::new(), id));
}

#[then(
    regex = r#"^the comments of the commentary first called "([^"]*)" of "([^"]*)" say "(.*)", where \{name\} is the last anonymising's anonymous name$"#
)]
async fn comments_say(world: &mut Accounts, title: String, tournament: String, said: String) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let expected = said.replace("{name}", &world.last_anonymous_name().await);
    let comments: Vec<String> = commentary
        .comments()
        .iter()
        .map(|comment| comment.text.to_string())
        .collect();
    assert_eq!(comments, vec![expected]);
}

#[then(
    regex = r#"^the commentary first called "([^"]*)" of "([^"]*)" is called "(.*?)"(, where \{name\} is the last anonymising's anonymous name)?$"#
)]
async fn commentary_called(
    world: &mut Accounts,
    title: String,
    tournament: String,
    called: String,
    anonymous: String,
) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let expected = if anonymous.is_empty() {
        called
    } else {
        called.replace("{name}", &world.last_anonymous_name().await)
    };
    assert_eq!(commentary.title().as_str(), expected);
}

#[then(
    regex = r#"^the commentary first called "([^"]*)" of "([^"]*)" is found at "(.*)", where \{slug\} is the last anonymising's anonymous slug$"#
)]
async fn commentary_found_at(
    world: &mut Accounts,
    title: String,
    tournament: String,
    slug: String,
) {
    let commentary = world.commentary_first_called(&title, &tournament).await;
    let anonymous = anonymised_slug_of(world.last_anonymising().await.id().uuid());
    assert_eq!(
        commentary.slug().as_str(),
        slug.replace("{slug}", &anonymous)
    );
}

#[then(
    regex = r#"^the note first called "([^"]*)" of "([^"]*)" is called "(.*)" and says "(.*)", where \{name\} is the last anonymising's anonymous name$"#
)]
async fn note_called(
    world: &mut Accounts,
    title: String,
    tournament: String,
    called: String,
    says: String,
) {
    let note = world.note_first_called(&title, &tournament).await;
    let anonymous = world.last_anonymous_name().await;
    assert_eq!(note.title().as_str(), called.replace("{name}", &anonymous));
    assert_eq!(
        note.description().map(|said| said.as_str().to_owned()),
        Some(says.replace("{name}", &anonymous))
    );
}

#[then(expr = "no event kept holds {string}")]
async fn no_event_kept_holds(world: &mut Accounts, words: String) {
    let mut events: Vec<Event> = Vec::new();
    for (kind, .., id) in &world.tournaments.writing_chosen {
        if kind == "commentary" {
            let id = CommentaryId::from_str(id).expect("a commentary's id");
            events.extend(world.commentaries_keeping().commentary_events(&id).await);
        } else {
            let id = ManagerNoteId::from_str(id).expect("a note's id");
            events.extend(world.manager_notes_keeping().manager_note_events(&id).await);
        }
    }
    let kept = world.tournaments_keeping().anonymisings_kept().await;
    for stream in kept {
        events.extend(world.tournaments_keeping().stream_events(&stream).await);
    }
    assert!(!events.is_empty(), "no event was read");
    for event in events {
        let said = format!("{event:?}");
        assert!(!said.contains(&words), "{said}");
    }
}

#[then(
    regex = r#"^the last anonymising recorded chose the (commentary|note) first called "([^"]*)" of "([^"]*)"$"#
)]
async fn last_anonymising_chose_writing(
    world: &mut Accounts,
    kind: String,
    title: String,
    tournament: String,
) {
    let id = world.first_called(&kind, &title, &tournament).await;
    let anonymising = world.last_anonymising().await;
    let writing = anonymising.writing();
    let chose = if kind == "commentary" {
        writing
            .commentaries
            .iter()
            .any(|chosen| chosen.value() == id)
    } else {
        writing.notes.iter().any(|chosen| chosen.value() == id)
    };
    assert!(chose, "{writing:?}");
}
