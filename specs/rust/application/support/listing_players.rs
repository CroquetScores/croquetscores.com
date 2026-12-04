// The steps of listing a tournament's players, over the world of the application's features about
// accounts and tournaments: listings sent through the mediator the application's tournaments are
// stood up in, of the tournament the scenario asks about, and what they answered, each player
// named by what they are called. Included by the steps of listing a tournament's players.
use croquetscores_application::operations::tournaments::players_of_tournament::{
    ListedPlayer, PlayersOfTournament,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn list_the_players(&mut self, account: &str) {
        let tournament = self.tournament_asked_about().await;
        let outcome = self
            .mediator()
            .query(PlayersOfTournament {
                account: account.to_owned(),
                tournament,
            })
            .await;
        self.tournaments.players_listed = self.answered_or_refused(outcome);
    }

    fn players_answered(&self) -> &[ListedPlayer] {
        self.tournaments
            .players_listed
            .as_deref()
            .unwrap_or_else(|| panic!("Listing the players was refused: {:?}", self.failure))
    }

    fn player_answered(&self, name: &str) -> &ListedPlayer {
        self.players_answered()
            .iter()
            .find(|player| player.name == name)
            .unwrap_or_else(|| panic!("{name} was not answered."))
    }

    // The name of the player answered in `place`, counted from 1 as a reader counts them.
    fn player_answered_in_place(&self, place: usize) -> &str {
        self.players_answered().get(place - 1).map_or_else(
            || panic!("No player was answered in place {place}."),
            |player| player.name.as_str(),
        )
    }
}

// Listing ---------------------------------------------------------------------------------------

#[when(expr = "the reader signed in to the account for {string} lists the tournament's players")]
async fn lists(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world.list_the_players(account.value()).await;
}

#[when(expr = "the reader signed in to that account lists the tournament's players")]
async fn that_account_lists(world: &mut Accounts) {
    let account = world.account_held();
    world.list_the_players(&account).await;
}

#[when(
    expr = "the reader signed in to the account written as {string} lists the tournament's players"
)]
async fn the_account_written_as_lists(world: &mut Accounts, written: String) {
    world.list_the_players(&written).await;
}

// What was answered ------------------------------------------------------------------------------

#[then(expr = "no players are answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.players_answered(), &[]);
}

#[then(expr = "{int} players are answered")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.players_answered().len(), count);
}

#[then(expr = "the player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.player_answered(&name);
}

#[then(expr = "the first player answered is {string}")]
fn first_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered_in_place(1), name);
}

#[then(expr = "the second player answered is {string}")]
fn second_answered(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered_in_place(2), name);
}

#[then(expr = "the last player answered is {string}")]
fn last_answered(world: &mut Accounts, name: String) {
    assert_eq!(
        world
            .players_answered()
            .last()
            .map(|player| player.name.as_str()),
        Some(name.as_str())
    );
}

#[then(expr = "the player {string} is answered with their id")]
async fn answered_with_their_id(world: &mut Accounts, name: String) {
    let id = world.tournament_player_called(&name).await.to_string();
    assert_eq!(world.player_answered(&name).id, id);
}

#[then(expr = "the player {string} is answered representing {string}")]
fn answered_representing(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.player_answered(&name).representing,
        Some(representing)
    );
}

#[then(expr = "the player {string} is answered representing nothing")]
fn answered_representing_nothing(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).representing, None);
}

#[then(expr = "the player {string} is answered with the handicap {string}")]
fn answered_with_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(world.player_answered(&name).handicap, Some(handicap));
}

#[then(expr = "the player {string} is answered with no handicap")]
fn answered_with_no_handicap(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).handicap, None);
}

#[then(expr = "the player {string} is answered flying the flag {string}")]
fn answered_flying(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(world.player_answered(&name).flag, Some(flag));
}

#[then(expr = "the player {string} is answered flying no flag")]
fn answered_flying_no_flag(world: &mut Accounts, name: String) {
    assert_eq!(world.player_answered(&name).flag, None);
}

#[then(expr = "the player {string} is answered with the world ranking name {string}")]
fn answered_with_the_world_ranking_name(world: &mut Accounts, name: String, ranked_as: String) {
    assert_eq!(
        world.player_answered(&name).world_ranking_name,
        Some(ranked_as)
    );
}

#[then(expr = "the player {string} is answered as archived")]
fn answered_archived(world: &mut Accounts, name: String) {
    assert!(world.player_answered(&name).archived);
}

#[then(expr = "the player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert!(!world.player_answered(&name).archived);
}

#[then(expr = "the player {string} is answered as having played")]
fn answered_having_played(world: &mut Accounts, name: String) {
    assert!(world.player_answered(&name).has_played);
}

#[then(expr = "the player {string} is answered as not having played")]
fn answered_not_having_played(world: &mut Accounts, name: String) {
    assert!(!world.player_answered(&name).has_played);
}

#[then(expr = "the player {string} is answered in no competitions")]
fn answered_in_no_competitions(world: &mut Accounts, name: String) {
    assert_eq!(
        world.player_answered(&name).competitions,
        Vec::<String>::new()
    );
}

#[then(expr = "the player {string} is answered in the competition {string}")]
fn answered_in_the_competition(world: &mut Accounts, name: String, competition: String) {
    assert!(
        world
            .player_answered(&name)
            .competitions
            .contains(&competition),
        "{name} was not answered in {competition}."
    );
}

#[then(expr = "the player {string} is not answered in the competition {string}")]
fn not_answered_in_the_competition(world: &mut Accounts, name: String, competition: String) {
    assert!(
        !world
            .player_answered(&name)
            .competitions
            .contains(&competition),
        "{name} was answered in {competition}."
    );
}

#[then(expr = "the first competition the player {string} is answered in is {string}")]
fn first_competition_answered_in(world: &mut Accounts, name: String, competition: String) {
    assert_eq!(
        world.player_answered(&name).competitions.first(),
        Some(&competition)
    );
}

#[then(expr = "the second competition the player {string} is answered in is {string}")]
fn second_competition_answered_in(world: &mut Accounts, name: String, competition: String) {
    assert_eq!(
        world.player_answered(&name).competitions.get(1),
        Some(&competition)
    );
}
