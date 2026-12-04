// The steps of entering several of a tournament's players in one of its competitions at once, over
// the world of the application's features about accounts and tournaments: the list the scenario
// writes, one player at a time, each as their id is written; enterings of it sent through the
// mediator the application's tournaments are stood up in, in the competition it names, in the
// tournament it asks about; and what the answer said of who was entered and who was not. Who the
// competition has is read back as entering one player reads it, in support/entering_players.rs.
// Included by the steps of entering a list of players.
use croquetscores_application::operations::competitions::enter_players::{
    EnterPlayers, EnterPlayersAnswer,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::about;

impl Accounts {
    async fn enter_the_list(&mut self, account: &str, competition: &str, enter_what_can: bool) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(competition).await;
        let players = self.tournaments.players_to_be_entered.clone();
        let command = EnterPlayers::new(
            account,
            &tournament,
            &competition,
            players,
            enter_what_can,
            Some(self.moment()),
        )
        .expect("an entering");
        let outcome = self.mediator().send(command).await;
        self.tournaments.players_entered = self.answered_or_refused(outcome);
    }

    fn entered_answer(&self) -> &EnterPlayersAnswer {
        self.tournaments
            .players_entered
            .as_ref()
            .unwrap_or_else(|| panic!("It was refused with {:?}.", self.failure))
    }
}

// Where a list is named in a rule broken: the player at a place, counted from 1 as a reader counts
// them, or the list as a whole.
fn place_field(place: usize) -> String {
    format!(
        "players.{}",
        place.checked_sub(1).expect("Places are counted from 1.")
    )
}

// What is to be entered --------------------------------------------------------------------------

// Each written as the list will be sent, the tournament's players by their ids there.
#[given(expr = "the player {string} is to be entered")]
async fn named_to_be_entered(world: &mut Accounts, name: String) {
    let id = world.tournament_player_called(&name).await.to_string();
    world.tournaments.players_to_be_entered.push(id);
}

#[given(expr = "a player the tournament does not have is to be entered")]
fn not_had_to_be_entered(world: &mut Accounts) {
    world
        .tournaments
        .players_to_be_entered
        .push(TournamentPlayerId::mint().to_string());
}

// The id every bye has.
#[given(expr = "a bye is to be entered")]
fn bye_to_be_entered(world: &mut Accounts) {
    world
        .tournaments
        .players_to_be_entered
        .push(TournamentPlayerId::bye().to_string());
}

#[given(expr = "a player written as no id is to be entered")]
fn malformed_to_be_entered(world: &mut Accounts) {
    world
        .tournaments
        .players_to_be_entered
        .push("tournament-player/nothing".to_owned());
}

// Players the tournament has never had, since what is asked is only how many there are.
#[given(expr = "{int} players are to be entered")]
fn many_to_be_entered(world: &mut Accounts, count: usize) {
    world
        .tournaments
        .players_to_be_entered
        .extend((0..count).map(|_| TournamentPlayerId::mint().to_string()));
}

// Entering them ----------------------------------------------------------------------------------

#[when(
    expr = "the reader signed in to the account for {string} enters the players to be entered in {string}"
)]
async fn enters_the_list(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_the_list(account.value(), &competition, false)
        .await;
}

#[when(
    expr = "the reader signed in to the account for {string} enters what can be entered of the players to be entered in {string}"
)]
async fn enters_what_can_be(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_the_list(account.value(), &competition, true)
        .await;
}

// What came of it --------------------------------------------------------------------------------

#[then(expr = "that rule is about the player to be entered {int}")]
fn about_the_player(world: &mut Accounts, place: usize) {
    about(world, &place_field(place));
}

#[then(expr = "that rule is about the list of players to be entered")]
fn about_the_list(world: &mut Accounts) {
    about(world, "players");
}

#[then(expr = "the answer names {int} entered players")]
fn names_entered(world: &mut Accounts, count: usize) {
    assert_eq!(world.entered_answer().entered.len(), count);
}

#[then(expr = "the answer names {int} refused players")]
fn names_refused(world: &mut Accounts, count: usize) {
    assert_eq!(world.entered_answer().refused.len(), count);
}

#[then(expr = "the answer's entered player {int} is the id of the player {string} in {string}")]
async fn entered_id(world: &mut Accounts, place: usize, name: String, competition: String) {
    let id = world.competition_player_called(&competition, &name).await;
    let index = place.checked_sub(1).expect("Places are counted from 1.");
    assert_eq!(world.entered_answer().entered.get(index), Some(&id));
}

#[then(expr = "the answer says the player to be entered {int} was refused with {string}")]
fn refused_with(world: &mut Accounts, place: usize, code: String) {
    let field = place_field(place);
    let refused = world
        .entered_answer()
        .refused
        .iter()
        .find(|rule| rule.fields.first().is_some_and(|first| first == &field))
        .map(|rule| rule.code);
    assert_eq!(refused, Some(code.as_str()));
}
