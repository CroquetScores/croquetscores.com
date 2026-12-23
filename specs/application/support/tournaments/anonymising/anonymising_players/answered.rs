//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`:
//! what the read models answer afterwards, and every event kept before and after.

use crate::accounts::Accounts;
use croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::PublicPlayersOfTournament;
use croquetscores_domain::id::uuid_of;
use croquetscores_domain::tournaments::anonymised_player::{
    anonymised_name_of, anonymised_slug_of,
};
use cucumber::{given, then, when};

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
    ) -> &[croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::PlayerOfPlayers]
{
        &self
            .page_answered_as::<croquetscores_application::operations::tournaments::public_pages::public_players_of_tournament::TournamentPlayersToRead>()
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
