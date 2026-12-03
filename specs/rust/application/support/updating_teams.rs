// The steps of correcting a tournament's team, over the world of the application's features about
// accounts and tournaments: updates sent through the mediator the application's tournaments are
// stood up in, of the team the scenario names, in the tournament it looks at, saying the team again
// as it is but for what the scenario says the update changes, and the team updated, read back from
// where the tournament is kept. Archiving a team is made to the tournament through the domain, as
// its manager would, since it is not yet an operation of its own. Included by the steps of
// correcting a team.
use croquetscores_application::operations::tournaments::add_team::TeamRequest;
use croquetscores_application::operations::tournaments::update_team::UpdateTeam;
use croquetscores_domain::tournaments::team::{Team, TeamId};
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    // The team called `name` among those of the tournaments the scenario created, so that it is
    // found whichever tournament the scenario asks about.
    async fn team_called(&self, name: &str) -> Option<Team> {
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

    // The team called `name` as it is, with what the scenario says the update changes. Where the
    // team asked about is written as the scenario says, the tournament has no such team, so it is
    // said as the update says it, and as Australia otherwise.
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

    async fn update_the_team(&mut self, account: &str, name: &str) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        let team = match self.tournaments.team_written_as.clone() {
            Some(written) => written,
            None => self
                .team_called(name)
                .await
                .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
                .id()
                .to_string(),
        };
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let details = self.team_update_of(name).await;
        let command = UpdateTeam::new(account, &tournament, &team, details, Some(self.moment()))
            .expect("an update");
        let outcome = self.mediator().send(command).await;
        // Only a team the update was not refused for is the team updated, so that a refusal is not
        // read back as a change.
        self.tournaments.team_updated = self
            .answered_or_refused(outcome)
            .and_then(|()| TeamId::read(&team).ok());
    }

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

// The team asked about --------------------------------------------------------------------------

#[given(expr = "the team asked about is one the tournament does not have")]
fn team_not_had(world: &mut Accounts) {
    world.tournaments.team_written_as = Some(TeamId::mint().to_string());
}

#[given(expr = "the team asked about is written as {string}")]
fn team_written_as(world: &mut Accounts, written: String) {
    world.tournaments.team_written_as = Some(written);
}

#[given(expr = "the team {string} has been archived")]
async fn team_archived(world: &mut Accounts, name: String) {
    let id = world
        .team_called(&name)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
        .id()
        .clone();
    world
        .change_the_tournament(|tournament, by, at| {
            tournament.archive_team(&id, by, at).expect("archived");
        })
        .await;
}

// Updating ---------------------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
#[given(expr = "{string} has updated the team {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team(account.value(), &name).await;
    assert_eq!(world.failure, None, "Updating the team was refused.");
}

#[when(expr = "the reader signed in to the account for {string} updates the team {string}")]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account updates the team {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_team(&account, &name).await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "the team updated is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_team_updated().await.name().to_string(), name);
}

#[then(expr = "the team updated is known for short as {string}")]
async fn is_known_for_short_as(world: &mut Accounts, short_name: String) {
    assert_eq!(
        world.the_team_updated().await.short_name().to_string(),
        short_name
    );
}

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

#[then(expr = "the team updated flies no flag")]
async fn flies_no_flag(world: &mut Accounts) {
    assert_eq!(world.the_team_updated().await.flag(), None);
}

// Where a page shows the rule last named: beside the team's fields, which an update calls its
// details.
#[then(expr = "that rule is about the team's details")]
fn about_the_details(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["details"]
    );
}

#[then(expr = "the competition looked at is called {string}")]
async fn competition_called(world: &mut Accounts, name: String) {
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
