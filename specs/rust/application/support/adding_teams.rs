// The steps of adding a team to a tournament, over the world of the application's features about
// accounts and tournaments: addings sent through the mediator the application's tournaments are
// stood up in, of the team the scenario describes, to the tournament it looks at, and the team
// added, read back from where the tournament is kept, which the scenario then looks at. Included by
// the steps of adding a team.
use croquetscores_application::operations::tournaments::add_team::{AddTeam, TeamRequest};
use croquetscores_domain::tournaments::team::Team;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

// What a team is known for short as where the scenario does not say: the first three letters of
// its name, in capitals, as the domain's steps make it.
fn short_name_for(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

impl Accounts {
    // The team the scenario describes: Australia, known for short by the start of its name and
    // flying no flag, unless it said otherwise.
    fn team_to_add(&self) -> TeamRequest {
        let said = &self.tournaments.team_said;
        let name = said.name.clone().unwrap_or_else(|| "Australia".to_owned());
        TeamRequest {
            short_name: said
                .short_name
                .clone()
                .unwrap_or_else(|| short_name_for(&name)),
            flag: said.flag.clone(),
            name,
        }
    }

    async fn add_the_team(&mut self, account: &str, team: TeamRequest) {
        let tournament = self
            .tournaments
            .written_as
            .clone()
            .unwrap_or_else(|| self.tournament_looked_at().value().to_owned());
        // Counted where there is a tournament to count, so that what the request leaves recorded
        // can be told from what was there before.
        if let Some(looked_at) = self.tournaments.looking.clone() {
            self.tournaments.events_before = self
                .tournaments_keeping()
                .tournament_events(&looked_at)
                .await
                .len();
        }
        let command =
            AddTeam::new(account, &tournament, team, Some(self.moment())).expect("an adding");
        let outcome = self.mediator().send(command).await;
        self.tournaments.team_added = self.answered_or_refused(outcome);
        // The team added is the one the scenario goes on to be about, as a team the tournament is
        // given directly is.
        if let Some(added) = self.tournaments.team_added.clone() {
            self.tournaments.team_looking = Some(added);
        }
    }

    async fn the_team_added(&self) -> Team {
        let id = self
            .tournaments
            .team_added
            .clone()
            .unwrap_or_else(|| panic!("No team was added: {:?}", self.failure));
        self.the_tournament()
            .await
            .teams()
            .into_iter()
            .find(|team| team.id() == &id)
            .cloned()
            .expect("The tournament does not have the team added.")
    }
}

// What the next team is to be ------------------------------------------------------------------

#[given(expr = "the team's name is to be {string}")]
fn name_is_to_be(world: &mut Accounts, name: String) {
    world.tournaments.team_said.name = Some(name);
}

#[given(expr = "the team is to be known for short as {string}")]
fn known_for_short_as(world: &mut Accounts, short_name: String) {
    world.tournaments.team_said.short_name = Some(short_name);
}

#[given(expr = "the team is to fly the flag {string}")]
fn to_fly_the_flag(world: &mut Accounts, flag: String) {
    world.tournaments.team_said.flag = Some(flag);
}

// What was done before --------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. The team is the one the scenario has not described, known for short by the start of
// its name, so that what the scenario says of the next team is kept for that one.
#[given(expr = "{string} has added the team {string}")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let team = TeamRequest {
        short_name: short_name_for(&name),
        name,
        flag: None,
    };
    world.add_the_team(account.value(), team).await;
    assert_eq!(world.failure, None, "Adding the team was refused.");
}

// The team the scenario described, sent as the account asks and not refused.
#[given(expr = "{string} has added the team described")]
async fn has_added_the_team_described(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let team = world.team_to_add();
    world.add_the_team(account.value(), team).await;
    assert_eq!(world.failure, None, "Adding the team was refused.");
}

// Adding ----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} adds the team")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let team = world.team_to_add();
    world.add_the_team(account.value(), team).await;
}

#[when(expr = "the reader signed in to that account adds the team")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    let team = world.team_to_add();
    world.add_the_team(&account, team).await;
}

#[when(expr = "the reader signed in to the account written as {string} adds the team")]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    let team = world.team_to_add();
    world.add_the_team(&written, team).await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "{string} is one of the tournament's teams")]
async fn is_one_of_its_teams(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    assert!(
        tournament
            .teams()
            .iter()
            .any(|team| team.name().to_string() == name),
        "{name} is not one of its teams."
    );
}

#[then(expr = "it is answered with the id of the tournament's team {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let tournament = world.the_tournament().await;
    let found = tournament
        .teams()
        .into_iter()
        .find(|team| team.name().to_string() == name)
        .map(|team| team.id().clone())
        .unwrap_or_else(|| panic!("The tournament has no team called {name}."));
    assert_eq!(world.tournaments.team_added, Some(found));
}

#[then(expr = "the team added is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_team_added().await.name().to_string(), name);
}

#[then(expr = "the team added is known for short as {string}")]
async fn is_known_for_short_as(world: &mut Accounts, short_name: String) {
    assert_eq!(
        world.the_team_added().await.short_name().to_string(),
        short_name
    );
}

#[then(expr = "the team added flies the flag {string}")]
async fn flies_the_flag(world: &mut Accounts, flag: String) {
    assert_eq!(
        world.the_team_added().await.flag().map(ToString::to_string),
        Some(flag)
    );
}

#[then(expr = "the team added has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_team_added().await.slug().to_string(), slug);
}

// Where a page shows the rule last named: beside the team's fields.
#[then(expr = "that rule is about the team")]
fn about_the_team(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["team"]);
}

#[then(expr = "the tournament has no teams")]
async fn has_no_teams(world: &mut Accounts) {
    assert!(world.the_tournament().await.teams().is_empty());
}
