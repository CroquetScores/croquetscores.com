// The steps of listing the players of a tournament's team, over the world of the application's
// features about accounts and tournaments: listings sent through the mediator the application's
// tournaments are stood up in, of the team the scenario looks at, and what they answered, each
// player named by what they are called. Included by the steps of listing a team's players.
use croquetscores_application::operations::tournaments::players_of_team::{
    ListedTeamPlayer, PlayersOfTeam,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn list_the_team_players(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_of_players_asked_about();
        let outcome = self
            .mediator()
            .query(PlayersOfTeam {
                account: account.to_owned(),
                tournament,
                team,
            })
            .await;
        self.tournaments.team_players_listed = self.answered_or_refused(outcome);
    }

    fn team_players_answered(&self) -> &[ListedTeamPlayer] {
        self.tournaments
            .team_players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the team's players was refused: {:?}", self.failure))
    }

    fn team_player_answered(&self, name: &str) -> &ListedTeamPlayer {
        self.team_players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }
}

// Listing ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the team's players")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_team_players(account.value()).await;
}

#[when(expr = "the reader signed in to that account lists the team's players")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_team_players(&account).await;
}

// What was answered ------------------------------------------------------------------------------

#[then(expr = "no team players are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.team_players_answered(), &[]);
}

#[then(expr = "{int} team players are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.team_players_answered().len(), count);
}

#[then(expr = "the team player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.team_player_answered(&name);
}

#[then(expr = "the team player {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(
        world
            .team_players_answered()
            .iter()
            .all(|player| player.name != name),
        "{name} was answered."
    );
}

#[then(expr = "the first team player answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .team_players_answered()
            .first()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the last team player answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .team_players_answered()
            .last()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the team player {string} is answered with their id")]
async fn answered_with_their_id(world: &mut Accounts, name: String) {
    let id = world.team_player_called(&name).await.id().to_string();
    assert_eq!(world.team_player_answered(&name).id, id);
}

#[then(expr = "the team player {string} is answered with the world ranking name {string}")]
fn answered_with_the_world_ranking_name(world: &mut Accounts, name: String, ranked_as: String) {
    assert_eq!(
        world.team_player_answered(&name).world_ranking_name,
        Some(ranked_as)
    );
}

#[then(expr = "the team player {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.team_player_answered(&name).archived);
}

#[then(expr = "the team player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.team_player_answered(&name).archived);
}

#[then(expr = "the team player {string} is answered as having played")]
fn answered_having_played(world: &mut Accounts, name: String) {
    assert!(world.team_player_answered(&name).has_played);
}

#[then(expr = "the team player {string} is answered as not having played")]
fn answered_not_having_played(world: &mut Accounts, name: String) {
    assert!(!world.team_player_answered(&name).has_played);
}
