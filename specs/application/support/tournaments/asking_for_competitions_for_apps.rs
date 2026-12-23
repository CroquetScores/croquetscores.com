//! The steps of asking for a competition of a tournament as an app is told of it, over the world of
//! the application's features about accounts and tournaments: the asking sent through the mediator
//! the application's tournaments are stood up in, with nobody signed in, to the website the request
//! came to, about the tournament the scenario looks at, or as it wrote its id, and the competition
//! it looks at, or as it wrote that; and what the competition answered is. Included by the steps of
//! asking for a competition for an app.
use croquetscores_application::operations::tournaments::for_apps::competition_of_tournament_for_apps::{
    CompetitionOfTournamentForApps, CompetitionToTell,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// The competition answered for an app.
    ///
    /// # Panics
    ///
    /// Where no competition was answered, it not having been asked for or the asking having been
    /// refused.
    fn competition_answered_for_apps(&self) -> &CompetitionToTell {
        self.tournaments
            .competition_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("No competition was answered: {:?}", self.failure))
    }
}

/// Asks for the competition looked at, or as the scenario wrote its id, as an app does.
///
/// # Panics
///
/// Where the scenario neither wrote the tournament's id nor looks at a tournament, neither wrote
/// the competition's id nor looks at a competition, or no part of the application has been stood up
/// or the asking panics in the mediator, as `Mediator::query` says.
#[when(expr = "an app asks for the competition")]
async fn asks(world: &mut Accounts) {
    let tournament = world
        .tournaments
        .written_as
        .clone()
        .unwrap_or_else(|| world.tournament_looked_at().value().to_owned());
    let competition = world
        .tournaments
        .competition_written_as
        .clone()
        .or_else(|| {
            world
                .tournaments
                .competition_looking
                .as_ref()
                .map(ToString::to_string)
        })
        .expect("The scenario looks at no competition.");
    let outcome = world
        .mediator()
        .query(CompetitionOfTournamentForApps {
            website: world.website_asked_from(),
            tournament,
            competition,
        })
        .await;
    world.tournaments.competition_for_apps = world.answered_or_refused(outcome);
}

/// Checks the competition answered has the id of the competition looked at.
///
/// # Panics
///
/// Where the scenario looks at no competition, the competition answered has another id, or no
/// competition was answered, it not having been asked for or the asking having been refused.
#[then(expr = "the competition answered has the id of the competition looked at")]
fn has_the_id(world: &mut Accounts) {
    let looked_at = world
        .tournaments
        .competition_looking
        .as_ref()
        .expect("The scenario looks at no competition.")
        .to_string();
    assert_eq!(
        world.competition_answered_for_apps().competition.id,
        looked_at
    );
}

/// Checks the competition answered is called `name`.
///
/// # Panics
///
/// Where it is called something else, or no competition was answered, it not having been asked for
/// or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition answered is called {string}")]
fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_answered_for_apps().competition.name, name);
}

/// Checks the competition answered is of the kind `kind`.
///
/// # Panics
///
/// Where it is of another kind, or no competition was answered, it not having been asked for or the
/// asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition answered is a {word}")]
fn is_a(world: &mut Accounts, kind: String) {
    assert_eq!(world.competition_answered_for_apps().competition.kind, kind);
}

/// Checks the competition answered is at the address `address`.
///
/// # Panics
///
/// Where it is at another address, or no competition was answered, it not having been asked for or
/// the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition answered is at the address {string}")]
fn is_at(world: &mut Accounts, address: String) {
    assert_eq!(world.competition_answered_for_apps().address, address);
}

/// Checks the competition answered was last changed at `written`.
///
/// # Panics
///
/// Where it was last changed at another moment, `written` is not a moment, or no competition was
/// answered, it not having been asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition answered was last changed at {string}")]
fn last_changed_at(world: &mut Accounts, written: String) {
    assert_eq!(
        world.competition_answered_for_apps().competition.changed_at,
        moment(&written)
    );
}
