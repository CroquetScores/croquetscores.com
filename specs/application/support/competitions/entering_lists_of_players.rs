//! The steps of entering several of a tournament's players in one of its competitions at once, over
//! the world of the application's features about accounts and tournaments: the list the scenario
//! writes, one player at a time, each as their id is written; enterings of it sent through the
//! mediator the application's tournaments are stood up in, in the competition it names, in the
//! tournament it asks about; and what the answer said of who was entered and who was not. Who the
//! competition has is read back as entering one player reads it, in
//! `support/competitions/entering_players.rs`. Included by the steps of entering a list of players.
use croquetscores_application::operations::competitions::enter_players::{
    EnterPlayers, EnterPlayersAnswer,
};
use croquetscores_domain::tournaments::tournament_player::TournamentPlayerId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::adding_competitions::about;

impl Accounts {
    /// Sends an entering of the players to be entered in `competition`, as `account`, at the
    /// scenario's moment, entering what can be where `enter_what_can`, and keeps what it was
    /// answered with.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the tournament it looks at has no competition
    /// called `competition`, the application's tournaments are not stood up, reading the
    /// tournament's events fails, or the mediator panics on the entering.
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
            self.moment(),
        );
        let outcome = self.mediator().send(command).await;
        self.tournaments.players_entered = self.answered_or_refused(outcome);
    }

    /// What the last entering of a list was answered with.
    ///
    /// # Panics
    ///
    /// Where the last entering was refused, or no list has been entered.
    fn entered_answer(&self) -> &EnterPlayersAnswer {
        self.tournaments
            .players_entered
            .as_ref()
            .unwrap_or_else(|| panic!("It was refused with {:?}.", self.failure))
    }
}

/// Where a list is named in a rule broken: the player at a place, counted from 1 as a reader counts
/// them, or the list as a whole.
///
/// # Panics
///
/// Where `place` is 0, since places are counted from 1.
fn place_field(place: usize) -> String {
    format!(
        "players.{}",
        place.checked_sub(1).expect("Places are counted from 1.")
    )
}

// What is to be entered --------------------------------------------------------------------------

/// Each written as the list will be sent, the tournament's players by their ids there.
///
/// # Panics
///
/// Where the scenario looks at no tournament, nothing is kept of it, or it has no player called
/// `name`.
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

/// The id every bye has.
///
/// # Panics
///
/// Where the bye's tournament player, written once in the domain, is not written as an id.
/// Otherwise never in practice: only where `TournamentPlayerId::bye` does, and it says why it does
/// not.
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

/// Players the tournament has never had, since what is asked is only how many there are.
#[given(expr = "{int} players are to be entered")]
fn many_to_be_entered(world: &mut Accounts, count: usize) {
    world
        .tournaments
        .players_to_be_entered
        .extend((0..count).map(|_| TournamentPlayerId::mint().to_string()));
}

// Entering them ----------------------------------------------------------------------------------

/// Enters the players to be entered in `competition`, all of them or none.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament, the tournament it looks at has no competition called `competition`, the
/// application's tournaments are not stood up, reading the tournament's events fails, or the
/// mediator panics on the entering.
#[when(
    expr = "the reader signed in to the account for {string} enters the players to be entered in {string}"
)]
async fn enters_the_list(world: &mut Accounts, address: String, competition: String) {
    let account = world.account_id_for(&address);
    world
        .enter_the_list(account.value(), &competition, false)
        .await;
}

/// Enters what can be entered of the players to be entered in `competition`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament, the tournament it looks at has no competition called `competition`, the
/// application's tournaments are not stood up, reading the tournament's events fails, or the
/// mediator panics on the entering.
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

/// Checks the rule last named is about the player to be entered at `place`.
///
/// # Panics
///
/// Where `place` is 0, no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the player to be entered {int}")]
fn about_the_player(world: &mut Accounts, place: usize) {
    about(world, &place_field(place));
}

/// Checks the rule last named is about the list as a whole.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the list of players to be entered")]
fn about_the_list(world: &mut Accounts) {
    about(world, "players");
}

/// Checks how many players the answer says were entered.
///
/// # Panics
///
/// Where another number were entered, or the entering was refused.
#[then(expr = "the answer names {int} entered players")]
fn names_entered(world: &mut Accounts, count: usize) {
    assert_eq!(world.entered_answer().entered.len(), count);
}

/// Checks how many players the answer says were refused.
///
/// # Panics
///
/// Where another number were refused, or the entering was refused as a whole.
#[then(expr = "the answer names {int} refused players")]
fn names_refused(world: &mut Accounts, count: usize) {
    assert_eq!(world.entered_answer().refused.len(), count);
}

/// Checks the answer's entered player at `place` is the player `name` in `competition`.
///
/// # Panics
///
/// Where it is another player or none, `place` is 0, the entering was refused, or `name` is not in
/// `competition` of the tournament the scenario looks at.
#[then(expr = "the answer's entered player {int} is the id of the player {string} in {string}")]
async fn entered_id(world: &mut Accounts, place: usize, name: String, competition: String) {
    let id = world.competition_player_called(&competition, &name).await;
    let index = place.checked_sub(1).expect("Places are counted from 1.");
    assert_eq!(world.entered_answer().entered.get(index), Some(&id));
}

/// Checks the answer says the player to be entered at `place` was refused with `code`.
///
/// # Panics
///
/// Where they were refused with another code or not at all, `place` is 0, or the entering was
/// refused as a whole.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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
