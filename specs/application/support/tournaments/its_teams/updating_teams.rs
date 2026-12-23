//! The steps of correcting a tournament's team, over the world of the application's features about
//! accounts and tournaments: updates sent through the mediator the application's tournaments are
//! stood up in, of the team the scenario names, in the tournament it looks at, saying the team
//! again as it is but for what the scenario says the update changes, and the team updated, read
//! back from where the tournament is kept. Included by the steps of correcting a team.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::its_teams::add_team::TeamRequest;
use croquetscores_application::operations::tournaments::its_teams::update_team::UpdateTeam;
use croquetscores_domain::tournaments::team::{Team, TeamId};
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// The team called `name` as it is, with what the scenario says the update changes. Where the
    /// team asked about is written as the scenario says, the tournament has no such team, so it is
    /// said as the update says it, and as Australia otherwise.
    ///
    /// # Panics
    ///
    /// Where the scenario wrote no team asked about, and the application's tournaments are not
    /// stood up or none of the tournaments it created has a team called `name`.
    async fn team_update_of(&self, name: &str) -> TeamRequest {
        let found = if self.tournaments.team_written_as.is_some() {
            None
        } else {
            Some(
                self.team_called(name)
                    .await
                    .unwrap_or_else(|| panic!("The tournament has no team called {name}.")),
            )
        };
        let said = &self.tournaments.team_update;
        TeamRequest {
            name: said.name.clone().unwrap_or_else(|| {
                found
                    .as_ref()
                    .map_or_else(|| "Australia".to_owned(), |team| team.name().to_string())
            }),
            short_name: said.short_name.clone().unwrap_or_else(|| {
                found
                    .as_ref()
                    .map_or_else(|| "AUS".to_owned(), |team| team.short_name().to_string())
            }),
            flag: if self.tournaments.team_update_flies_no_flag {
                None
            } else {
                said.flag.clone().or_else(|| {
                    found
                        .as_ref()
                        .and_then(|team| team.flag().map(ToString::to_string))
                })
            },
        }
    }

    /// Sends an update of the team `name` from the account written as `account`, noting the team
    /// updated where it was not refused.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the tournament's events fails,
    /// the scenario looks at no tournament and wrote none, it wrote no team asked about and no
    /// tournament it created has a team called `name`, or the mediator panics on the update.
    async fn update_the_team(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_asked_about(name).await;
        let details = self.team_update_of(name).await;
        let command = UpdateTeam::new(account, &tournament, &team, details, self.moment());
        let outcome = self.mediator().send(command).await;
        // Only a team the update was not refused for is the team updated, so that a refusal is not
        // read back as a change.
        self.tournaments.team_updated = self
            .answered_or_refused(outcome)
            .and_then(|()| TeamId::from_str(&team).ok());
    }

    /// The team the last update updated, read back from where the tournament is kept.
    ///
    /// # Panics
    ///
    /// Where no update was sent or the last was refused, the scenario looks at no tournament or
    /// nothing is kept of it, or the tournament does not have the team updated.
    async fn the_team_updated(&self) -> Team {
        let id = self
            .tournaments
            .team_updated
            .clone()
            .expect("No team was updated.");
        self.the_tournament()
            .await
            .teams()
            .into_iter()
            .find(|team| team.id() == &id)
            .cloned()
            .expect("The tournament does not have the team updated.")
    }
}

// What the update is to change -----------------------------------------------------------------

#[given(expr = "the update calls the team {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.team_update.name = Some(name);
}

#[given(expr = "the update has the team known for short as {string}")]
fn update_known_for_short_as(world: &mut Accounts, short_name: String) {
    world.tournaments.team_update.short_name = Some(short_name);
}

#[given(expr = "the update has the team fly the flag {string}")]
fn update_flies(world: &mut Accounts, flag: String) {
    world.tournaments.team_update.flag = Some(flag);
    world.tournaments.team_update_flies_no_flag = false;
}

#[given(expr = "the update has the team fly no flag")]
fn update_flies_none(world: &mut Accounts) {
    world.tournaments.team_update.flag = None;
    world.tournaments.team_update_flies_no_flag = true;
}

// Updating ---------------------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Updates the team `name` from the account registered at `address`, and expects it done.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update was
/// refused or cannot be sent, as `update_the_team` says.
#[given(expr = "{string} has updated the team {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the team was refused.");
}

/// Updates the team `name` from the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the update cannot
/// be sent, as `update_the_team` says.
#[when(expr = "the reader signed in to the account for {string} updates the team {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team(account.value(), &name).await;
}

/// Updates the team `name` from the account the scenario took hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the update cannot be sent, as `update_the_team`
/// says.
#[when(expr = "the reader signed in to that account updates the team {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_team(&account, &name).await;
}

// What came of it --------------------------------------------------------------------------------

/// Checks what the team updated is called.
///
/// # Panics
///
/// Where it is called something else, or no team was updated, as `the_team_updated` says.
#[then(expr = "the team updated is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_team_updated().await.name().to_string(), name);
}

/// Checks what the team updated is known as for short.
///
/// # Panics
///
/// Where it is known for short as something else, or no team was updated, as `the_team_updated`
/// says.
#[then(expr = "the team updated is known for short as {string}")]
async fn is_known_for_short_as(world: &mut Accounts, short_name: String) {
    assert_eq!(
        world.the_team_updated().await.short_name().to_string(),
        short_name
    );
}

/// Checks the flag the team updated flies.
///
/// # Panics
///
/// Where it flies another flag or none, or no team was updated, as `the_team_updated` says.
#[then(expr = "the team updated flies the flag {string}")]
async fn flies_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(
        world
            .the_team_updated()
            .await
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the team updated flies no flag.
///
/// # Panics
///
/// Where it flies one, or no team was updated, as `the_team_updated` says.
#[then(expr = "the team updated flies no flag")]
async fn flies_no_flag(world: &mut Accounts) {
    assert_eq!(world.the_team_updated().await.flag(), None);
}

/// Where a page shows the rule last named: beside the team's fields, which an update calls its
/// details.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about fields other than the team's
/// details.
#[then(expr = "that rule is about the team's details")]
fn about_the_details(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["details"]
    );
}

/// Checks what the competition the scenario looks at is called, as the tournament keeps it.
///
/// # Panics
///
/// Where the scenario looks at no competition or no tournament, nothing is kept of the tournament,
/// the tournament does not have the competition, or it is called something else.
#[then(expr = "the competition looked at is called {string}")]
async fn the_competition_looked_at_is_called(world: &mut Accounts, name: String) {
    let id = world
        .tournaments
        .competition_looking
        .clone()
        .expect("The scenario looks at no competition.");
    let tournament = world.the_tournament().await;
    let found = tournament
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.id() == &id)
        .map(|competition| competition.reference.name().to_string())
        .expect("The tournament does not have the competition.");
    assert_eq!(found, name);
}
