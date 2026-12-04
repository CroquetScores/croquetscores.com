// The steps of correcting a player in a tournament's team, over the world of the application's
// features about accounts and tournaments: updates sent through the mediator the application's
// tournaments are stood up in, of the player the scenario names, in the team it looks at, saying
// the player again as they are but for what the scenario says the update changes, and the player
// updated, read back from where the tournament is kept. Included by the steps of correcting a
// team's player, and of each feature that needs one corrected.
use croquetscores_application::operations::tournaments::add_team_player::TeamPlayerRequest;
use croquetscores_application::operations::tournaments::update_team_player::UpdateTeamPlayer;
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerId};
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    // The player called `name` as they are, with what the scenario says the update changes. Where
    // the player asked about is written as the scenario says, the team has no such player, so they
    // are said as the update says, and as the name the scenario gave otherwise.
    async fn team_player_update_of(&self, name: &str) -> TeamPlayerRequest {
        let found = if self.tournaments.team_player_written_as.is_some() {
            None
        } else {
            Some(self.team_player_called(name).await)
        };
        let said = &self.tournaments.team_player_update;
        TeamPlayerRequest {
            name: said.name.clone().unwrap_or_else(|| {
                found
                    .as_ref()
                    .map_or_else(|| name.to_owned(), |player| player.name().to_string())
            }),
            world_ranking_name: said.world_ranking_name.clone().unwrap_or_else(|| {
                found
                    .as_ref()
                    .and_then(|player| player.world_ranking_name().map(ToString::to_string))
            }),
        }
    }

    async fn update_the_team_player(&mut self, account: &str, name: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let player = self.team_player_asked_about(name).await;
        let details = self.team_player_update_of(name).await;
        let command = UpdateTeamPlayer::new(
            account,
            &tournament,
            &team,
            &player,
            details,
            Some(self.moment()),
        )
        .expect("an update");
        let outcome = self.mediator().send(command).await;
        // Only an update that was not refused has a player updated to read back.
        self.tournaments.team_player_updated = self
            .answered_or_refused(outcome)
            .and_then(|()| TeamPlayerId::read(&player).ok());
    }

    async fn the_team_player_updated(&self) -> TeamPlayer {
        let id = self
            .tournaments
            .team_player_updated
            .clone()
            .unwrap_or_else(|| panic!("No player was updated: {:?}", self.failure));
        self.the_team()
            .await
            .player_written(id.value())
            .cloned()
            .expect("The team does not have the player updated.")
    }
}

// What the next update is to change --------------------------------------------------------------

#[given(expr = "the update calls the player {string}")]
fn update_calls(world: &mut Accounts, name: String) {
    world.tournaments.team_player_update.name = Some(name);
}

#[given(expr = "the update gives the player the world ranking name {string}")]
fn update_gives_world_ranking_name(world: &mut Accounts, name: String) {
    world.tournaments.team_player_update.world_ranking_name = Some(Some(name));
}

#[given(expr = "the update gives the player no world ranking name")]
fn update_gives_no_world_ranking_name(world: &mut Accounts) {
    world.tournaments.team_player_update.world_ranking_name = Some(None);
}

// Updating ---------------------------------------------------------------------------------------

// Not refused: a scenario that says it was done is not about whether it could be.
#[given(expr = "{string} has updated the team's player {string}")]
async fn has_updated(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team_player(account.value(), &name).await;
    assert_eq!(
        world.failure, None,
        "Updating the team's player was refused."
    );
}

#[when(
    expr = "the reader signed in to the account for {string} updates the team's player {string}"
)]
async fn updates(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world.update_the_team_player(account.value(), &name).await;
}

#[when(expr = "the reader signed in to that account updates the team's player {string}")]
async fn that_account_updates(world: &mut Accounts, name: String) {
    let account = world.account_held();
    world.update_the_team_player(&account, &name).await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "the team player updated is called {string}")]
async fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_team_player_updated().await.name().as_str(), name);
}

#[then(expr = "the team player updated has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_team_player_updated()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

#[then(expr = "the team player updated has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(
        world.the_team_player_updated().await.slug().to_string(),
        slug
    );
}

// Where a page shows the rule last named: beside the player's fields, which an update calls their
// details.
#[then(expr = "that rule is about the player's details")]
fn about_the_details(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["details"]
    );
}
