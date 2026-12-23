//! The steps of refreshing the names of one sport's players, over the world of the application's
//! features about the world rankings (`support/world_rankings/world_rankings.rs`): refreshes sent
//! through the mediator the refresh is stood up in, as the list of a sport's players sends them
//! when it is asked for from the start. What was kept, logged and emailed is looked at by the steps
//! the import shares (`support/world_rankings/world_rankings.rs` and
//! `support/world_rankings/importing_world_ranking_players.rs`). Included by the steps of the
//! feature about refreshing the names.
use croquetscores_application::operations::world_rankings::refresh_world_ranking_player_names::RefreshWorldRankingPlayerNames;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};
use crate::world_rankings::sport_called;

impl Accounts {
    /// Sends the mediator a refresh of the names of `sport`'s players at `at`, and keeps what it
    /// was answered with.
    ///
    /// # Panics
    ///
    /// Where `sport` has no world ranking list, no part of the application has been stood up, or
    /// sending the refresh through the mediator panics, as `Mediator::send` says.
    async fn refresh_at(&mut self, sport: &str, at: ReadOnlyDate) {
        let command =
            RefreshWorldRankingPlayerNames::new(at, "croquetscores.com", sport_called(sport));
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

/// Refreshes the names of `sport`'s players at the scenario's moment.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending the refresh through the mediator
/// panics, as `Mediator::send` says.
#[when(regex = r"^the (association croquet|golf croquet) names are refreshed$")]
async fn refreshed(world: &mut Accounts, sport: String) {
    let at = world.moment();
    world.refresh_at(&sport, at).await;
}

// Given as well as when, since a scenario says what was refreshed before its own request.
/// Refreshes the names of `sport`'s players at the moment `written`.
///
/// # Panics
///
/// Where `written` cannot be read as a moment, or no part of the application has been stood up, or
/// sending the refresh through the mediator panics, as `Mediator::send` says.
#[given(regex = r#"^the (association croquet|golf croquet) names are refreshed at "([^"]*)"$"#)]
#[when(regex = r#"^the (association croquet|golf croquet) names are refreshed at "([^"]*)"$"#)]
async fn refreshed_at(world: &mut Accounts, sport: String, written: String) {
    let at = moment(&written);
    world.refresh_at(&sport, at).await;
}

// Each in a request of its own, both underway at once, as two readers asking for the same list
// together are.
/// Refreshes the names of `sport`'s players twice at once, at the scenario's moment.
///
/// # Panics
///
/// Where no part of the application has been stood up, or sending either refresh through the
/// mediator panics, as `Mediator::send` says.
#[when(regex = r"^the (association croquet|golf croquet) names are refreshed twice at once$")]
async fn refreshed_twice_at_once(world: &mut Accounts, sport: String) {
    let at = world.moment();
    let commands = [(); 2].map(|()| {
        RefreshWorldRankingPlayerNames::new(at, "croquetscores.com", sport_called(&sport))
    });
    let mediator = world.mediator();
    let outcomes =
        futures::future::join_all(commands.into_iter().map(|command| mediator.send(command))).await;
    for outcome in outcomes {
        world.answered_or_refused(outcome);
    }
}

/// Checks the last refresh failed.
///
/// # Panics
///
/// Where the last refresh did not fail.
#[then(expr = "the refresh failed")]
fn the_refresh_failed(world: &mut Accounts) {
    assert!(world.failure.is_some(), "The refresh did not fail.");
}
