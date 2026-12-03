// The steps of adding a player to a tournament's team, over the world of the application's features
// about accounts and tournaments: addings sent through the mediator the application's tournaments
// are stood up in, of the player the scenario describes, to the team it looks at, and the player
// added and the team's players, read back from where the tournament is kept. The player is
// described by adding players' steps, in adding_players.rs, as a tournament's player is. Included
// by the steps of each feature that adds a player to a team.
use croquetscores_application::operations::tournaments::add_team_player::{
    AddTeamPlayer, TeamPlayerRequest,
};
use croquetscores_domain::tournaments::team::{Team, TeamId};
use croquetscores_domain::tournaments::team_player::TeamPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    // The player the scenario describes: Sam Someone, with no world ranking name, unless it said
    // otherwise.
    fn team_player_to_add(&self) -> TeamPlayerRequest {
        TeamPlayerRequest {
            name: self
                .tournaments
                .player_name_said
                .clone()
                .unwrap_or_else(|| "Sam Someone".to_owned()),
            world_ranking_name: self.tournaments.player_said.world_ranking_name.clone(),
        }
    }

    fn team_looked_at(&self) -> TeamId {
        self.tournaments
            .team_looking
            .clone()
            .expect("The scenario looks at no team.")
    }

    async fn add_the_team_player(&mut self, account: &str, player: TeamPlayerRequest) {
        let tournament = self.tournament_asked_about().await;
        let team = self
            .tournaments
            .team_written_as
            .clone()
            .unwrap_or_else(|| self.team_looked_at().to_string());
        let command = AddTeamPlayer::new(account, &tournament, &team, player, Some(self.moment()))
            .expect("an adding");
        let outcome = self.mediator().send(command).await;
        self.tournaments.team_player_added = self.answered_or_refused(outcome);
    }

    async fn the_team(&self) -> Team {
        let id = self.team_looked_at();
        self.the_tournament()
            .await
            .teams()
            .into_iter()
            .find(|team| team.id() == &id)
            .cloned()
            .expect("The tournament does not have the team looked at.")
    }

    async fn the_team_player_added(&self) -> TeamPlayer {
        let id = self
            .tournaments
            .team_player_added
            .clone()
            .unwrap_or_else(|| panic!("No player was added: {:?}", self.failure));
        self.the_tournament()
            .await
            .teams()
            .into_iter()
            .find_map(|team| team.player_written(id.value()).cloned())
            .expect("No team has the player added.")
    }
}

// The team looked at ---------------------------------------------------------------------------

#[given(expr = "the team looked at is {string}")]
async fn team_looked_at(world: &mut Accounts, name: String) {
    let id = world
        .team_called(&name)
        .await
        .unwrap_or_else(|| panic!("The tournament has no team called {name}."))
        .id()
        .clone();
    world.tournaments.team_looking = Some(id);
}

// What was done before --------------------------------------------------------------------------

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be. The player has no world ranking name of their own, so is known in the rankings by
// their name: what the scenario said of the next player's is that player's alone.
#[given(expr = "{string} has added the player {string} to the team")]
async fn has_added(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let player = TeamPlayerRequest {
        name,
        world_ranking_name: None,
    };
    world.add_the_team_player(account.value(), player).await;
    assert_eq!(world.failure, None, "Adding the player was refused.");
}

// Archiving a team's player is not yet an operation of the application's, so the tournament is
// changed directly, as its manager would change it.
#[given(expr = "the team's player {string} is archived")]
async fn player_is_archived(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    let id = team
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map(|player| player.id().clone())
        .unwrap_or_else(|| panic!("The team has no player called {name}."));
    world
        .change_the_tournament(|tournament, by, at| {
            tournament
                .archive_team_player(team.id(), &id, false, by, at)
                .expect("archived");
        })
        .await;
}

// Adding ----------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} adds the player to the team")]
async fn adds(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let player = world.team_player_to_add();
    world.add_the_team_player(account.value(), player).await;
}

#[when(expr = "the reader signed in to that account adds the player to the team")]
async fn that_account_adds(world: &mut Accounts) {
    let account = world.account_held();
    let player = world.team_player_to_add();
    world.add_the_team_player(&account, player).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} adds the player to the team"
)]
async fn the_account_written_as_adds(world: &mut Accounts, written: String) {
    let player = world.team_player_to_add();
    world.add_the_team_player(&written, player).await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "{string} is one of the team's players")]
async fn is_one_of_its_players(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    assert!(
        team.players()
            .iter()
            .any(|player| player.name().as_str() == name),
        "{name} is not one of the team's players."
    );
}

#[then(expr = "it is answered with the id of the team's player {string}")]
async fn answered_with_the_id(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    let found = team
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .map(|player| player.id().clone())
        .unwrap_or_else(|| panic!("The team has no player called {name}."));
    assert_eq!(world.tournaments.team_player_added, Some(found));
}

#[then(expr = "the team player added has the world ranking name {string}")]
async fn has_the_world_ranking_name(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .the_team_player_added()
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(name)
    );
}

#[then(expr = "the team player added has the slug {string}")]
async fn has_the_slug(world: &mut Accounts, slug: String) {
    assert_eq!(world.the_team_player_added().await.slug().to_string(), slug);
}

#[then(expr = "the team's last player is {string}")]
async fn last_player(world: &mut Accounts, name: String) {
    let team = world.the_team().await;
    assert_eq!(
        team.players()
            .last()
            .map(|player| player.name().as_str().to_owned()),
        Some(name)
    );
}

#[then(expr = "the team has no players")]
async fn has_no_players(world: &mut Accounts) {
    assert!(world.the_team().await.players().is_empty());
}

// Where a page shows the rule last named: beside the player's fields.
#[then(expr = "that rule is about the player")]
fn about_the_player(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["player"]);
}
