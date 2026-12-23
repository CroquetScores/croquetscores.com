//! The steps of asking for a tournament for an app, over the world of the application's features
//! about accounts and tournaments: the question sent through the mediator the application's
//! tournaments are stood up in, with nobody signed in, to the website the request came to, and what
//! was answered, each of the tournament's competitions, players and teams by its name. Included by
//! the steps of asking for a tournament for an app.
use croquetscores_application::operations::tournaments::for_apps::tournament_for_apps::TournamentForApps;
use croquetscores_application::operations::tournaments::itself::tournament_contents::TournamentForAppsRead;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    // Kept rather than asserted, since some scenarios are about how it is refused, which a step of
    // their own then says.
    /// Asks for the tournament written as `tournament`, as an app does, and keeps what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the question panics in the mediator,
    /// as `Mediator::query` says.
    async fn ask_for_the_tournament_for_apps(&mut self, tournament: String) {
        let website = self.website_asked_from();
        let outcome = self
            .mediator()
            .query(TournamentForApps {
                website,
                tournament,
            })
            .await;
        self.tournaments.for_apps = self.answered_or_refused(outcome);
    }

    /// The tournament answered, once it was not refused: a step reading it from a refusal would say
    /// it has nothing when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the tournament not having been asked for or the question having
    /// been refused.
    fn the_tournament_for_apps(&self) -> &TournamentForAppsRead {
        self.tournaments
            .for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

/// Asks for the tournament `name`, as an app does.
///
/// # Panics
///
/// Where no tournament called `name` was created, or the question could not be sent, as
/// `Accounts::ask_for_the_tournament_for_apps` says.
#[when(expr = "an app asks for the tournament {string}")]
async fn asks_for(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name).value().to_owned();
    world.ask_for_the_tournament_for_apps(tournament).await;
}

/// Asks for a tournament there is not, as an app does.
///
/// # Panics
///
/// Where the question could not be sent, as `Accounts::ask_for_the_tournament_for_apps` says.
#[when(expr = "an app asks for a tournament there is not")]
async fn asks_for_none(world: &mut Accounts) {
    let nothing = TournamentId::mint().value().to_owned();
    world.ask_for_the_tournament_for_apps(nothing).await;
}

/// Asks for the tournament written as `written`, as an app does.
///
/// # Panics
///
/// Where the question could not be sent, as `Accounts::ask_for_the_tournament_for_apps` says.
#[when(expr = "an app asks for the tournament written as {string}")]
async fn asks_for_written(world: &mut Accounts, written: String) {
    world.ask_for_the_tournament_for_apps(written).await;
}

/// Checks the tournament answered for the app is called `name`.
///
/// # Panics
///
/// Where it is called something else, or where nothing was answered, the tournament not having been
/// asked for or the question having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered for the app is called {string}")]
fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament_for_apps().name, name);
}

/// Checks the tournament answered for the app is at the address `address`.
///
/// # Panics
///
/// Where it is at another, or where nothing was answered, the tournament not having been asked for
/// or the question having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered for the app is at the address {string}")]
fn is_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_tournament_for_apps().address, address);
}

/// Checks the tournament answered for the app has the competition `name`.
///
/// # Panics
///
/// Where it does not, or where nothing was answered, the tournament not having been asked for or
/// the question having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered for the app has the competition {string}")]
fn has_the_competition(world: &mut Accounts, name: String) {
    let names: Vec<&str> = world
        .the_tournament_for_apps()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert!(
        names.contains(&name.as_str()),
        "The competitions answered are {names:?}."
    );
}

/// Checks the tournament answered for the app has no competitions.
///
/// # Panics
///
/// Where it has one, or where nothing was answered, the tournament not having been asked for or the
/// question having been refused.
#[then(expr = "the tournament answered for the app has no competitions")]
fn has_no_competitions(world: &mut Accounts) {
    let names: Vec<&str> = world
        .the_tournament_for_apps()
        .competitions
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert!(names.is_empty(), "The competitions answered are {names:?}.");
}

/// Checks the tournament answered for the app has the player `name`.
///
/// # Panics
///
/// Where it does not, or where nothing was answered, the tournament not having been asked for or
/// the question having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered for the app has the player {string}")]
fn has_the_player(world: &mut Accounts, name: String) {
    let names: Vec<&str> = world
        .the_tournament_for_apps()
        .players
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert!(
        names.contains(&name.as_str()),
        "The players answered are {names:?}."
    );
}

/// Checks the tournament answered for the app has the team `name`.
///
/// # Panics
///
/// Where it does not, or where nothing was answered, the tournament not having been asked for or
/// the question having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered for the app has the team {string}")]
fn has_the_team(world: &mut Accounts, name: String) {
    let names: Vec<&str> = world
        .the_tournament_for_apps()
        .teams
        .iter()
        .map(|each| each.name.as_str())
        .collect();
    assert!(
        names.contains(&name.as_str()),
        "The teams answered are {names:?}."
    );
}
