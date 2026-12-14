//! The steps of adding a list of players to a tournament, over the world of the application's
//! features about accounts and tournaments: the list as the scenario writes it, sent through the
//! mediator the application's tournaments are stood up in, to the tournament it looks at, and the
//! players added, read back from where the tournament is kept. Included by the steps of adding a
//! list of players.
use croquetscores_application::operations::tournaments::add_players::AddPlayers;
use croquetscores_domain::tournaments::tournament_player::TournamentPlayer;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

/// A row as a reader would paste it: values between commas, each as it was typed, spaces and all,
/// so that what the command makes of them is what is being looked at.
fn written(row: &str) -> Vec<String> {
    row.split(',').map(ToOwned::to_owned).collect()
}

impl Accounts {
    /// The player of the tournament looked at called `name`.
    ///
    /// # Panics
    ///
    /// Where the scenario looks at no tournament, the application's tournaments are not stood up,
    /// nothing is kept of the tournament, or it has no player called `name`.
    async fn the_tournaments_player(&self, name: &str) -> TournamentPlayer {
        self.the_tournament()
            .await
            .players()
            .into_iter()
            .find(|player| player.name().as_str() == name)
            .cloned()
            .unwrap_or_else(|| panic!("The tournament has no player called {name}."))
    }

    /// The rule the scenario last named.
    ///
    /// # Panics
    ///
    /// Where no rule has been named yet.
    fn rule_looked_at(&self) -> &croquetscores_application::broken_rule::BrokenRule {
        assert!(self.rules_checked > 0, "No rule has been named yet.");
        &self.broken[self.rules_checked - 1]
    }
}

// The list ---------------------------------------------------------------------------------------

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the list's fields are written as {string}")]
fn fields_written_as(world: &mut Accounts, row: String) {
    world.tournaments.list_fields = written(&row);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the list has the row {string}")]
fn has_the_row(world: &mut Accounts, row: String) {
    world.tournaments.list_rows.push(written(&row));
}

/// Each with a name of their own, so that a list too long is the only fault it has.
#[given(expr = "the list has {int} players written")]
fn has_players_written(world: &mut Accounts, count: usize) {
    for place in 1..=count {
        world
            .tournaments
            .list_rows
            .push(vec![format!("Player Number {place}")]);
    }
}

// Adding -----------------------------------------------------------------------------------------

/// Adds the players listed to the tournament asked about, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario looks
/// at no tournament and has written none, the application's tournaments are not stood up, or the
/// mediator panics in sending the adding, as `Mediator::send` says.
#[when(expr = "the reader signed in to the account for {string} adds the listed players")]
async fn adds_the_listed_players(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let tournament = world
        .tournaments
        .written_as
        .clone()
        .unwrap_or_else(|| world.tournament_looked_at().value().to_owned());
    // Counted where there is a tournament to count, so that what the request leaves recorded can
    // be told from what was there before.
    if let Some(looked_at) = world.tournaments.looking.clone() {
        world.tournaments.events_before = world
            .tournaments_keeping()
            .tournament_events(&looked_at)
            .await
            .len();
    }
    let command = AddPlayers::new(
        account.value(),
        &tournament,
        world.tournaments.list_fields.clone(),
        world.tournaments.list_rows.clone(),
        world.moment(),
    );
    let outcome = world.mediator().send(command).await;
    world.tournaments.players_added = world.answered_or_refused(outcome);
}

// What came of it --------------------------------------------------------------------------------

/// Checks the last adding was answered with `count` ids.
///
/// # Panics
///
/// Where it was refused, or answered with another number.
#[then(expr = "the answer is {int} ids")]
fn the_answer_is_ids(world: &mut Accounts, count: usize) {
    let ids = world
        .tournaments
        .players_added
        .as_ref()
        .unwrap_or_else(|| panic!("Nobody was added: {:?}", world.failure));
    assert_eq!(ids.len(), count);
}

/// Checks id `place` of the last answer, counted from 1, is the tournament's player `name`.
///
/// # Panics
///
/// Where it was refused, `place` is 0, or the id there is another or none, or the scenario looks at
/// no tournament, nothing is kept of it, or it has no player called `name`, as
/// `Accounts::the_tournaments_player` says.
#[then(expr = "id {int} of the answer is the tournament's player {string}")]
async fn id_of_the_answer_is(world: &mut Accounts, place: usize, name: String) {
    let player = world.the_tournaments_player(&name).await;
    let ids = world
        .tournaments
        .players_added
        .as_ref()
        .unwrap_or_else(|| panic!("Nobody was added: {:?}", world.failure));
    let index = place.checked_sub(1).expect("Ids are counted from 1.");
    assert_eq!(ids.get(index), Some(player.id()));
}

/// Checks the tournament's player `name` represents `representing`.
///
/// # Panics
///
/// Where they represent another or nothing, or the scenario looks at no tournament, nothing is kept
/// of it, or it has no player called `name`, as `Accounts::the_tournaments_player` says.
#[then(expr = "the tournament's player {string} represents {string}")]
async fn player_represents(world: &mut Accounts, name: String, representing: String) {
    assert_eq!(
        world.the_tournaments_player(&name).await.representing(),
        Some(representing.as_str())
    );
}

/// Checks the tournament's player `name` flies the flag `flag`.
///
/// # Panics
///
/// Where they fly another or none, or the scenario looks at no tournament, nothing is kept of it,
/// or it has no player called `name`, as `Accounts::the_tournaments_player` says.
#[then(expr = "the tournament's player {string} flies the flag {string}")]
async fn player_flies_the_flag(world: &mut Accounts, name: String, flag: String) {
    assert_eq!(
        world
            .the_tournaments_player(&name)
            .await
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the tournament's player `name` flies no flag.
///
/// # Panics
///
/// Where they fly one, or the scenario looks at no tournament, nothing is kept of it, or it has no
/// player called `name`, as `Accounts::the_tournaments_player` says.
#[then(expr = "the tournament's player {string} flies no flag")]
async fn player_flies_no_flag(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournaments_player(&name).await.flag(), None);
}

/// Checks the tournament's player `name` has the handicap `handicap`.
///
/// # Panics
///
/// Where they have another or none, or the scenario looks at no tournament, nothing is kept of it,
/// or it has no player called `name`, as `Accounts::the_tournaments_player` says.
#[then(expr = "the tournament's player {string} has the handicap {string}")]
async fn player_has_the_handicap(world: &mut Accounts, name: String, handicap: String) {
    assert_eq!(
        world.the_tournaments_player(&name).await.handicap(),
        Some(handicap.as_str())
    );
}

/// Checks the tournament's player `name` has the world ranking name `ranked`.
///
/// # Panics
///
/// Where they have another or none, or the scenario looks at no tournament, nothing is kept of it,
/// or it has no player called `name`, as `Accounts::the_tournaments_player` says.
#[then(expr = "the tournament's player {string} has the world ranking name {string}")]
async fn player_has_the_world_ranking_name(world: &mut Accounts, name: String, ranked: String) {
    assert_eq!(
        world
            .the_tournaments_player(&name)
            .await
            .world_ranking_name()
            .map(ToString::to_string),
        Some(ranked)
    );
}

// Where a page shows the rule last named: beside the row of fields, beside the list as a whole, or
// beside the row a player was written on, counted from 1 as a reader counts them.
/// Checks the rule last named is about the row of fields.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the fields")]
fn about_the_fields(world: &mut Accounts) {
    assert_eq!(world.rule_looked_at().fields, vec!["fields"]);
}

/// Checks the rule last named is about the list as a whole.
///
/// # Panics
///
/// Where it is about something else, or no rule has been named yet.
#[then(expr = "that rule is about the list of players")]
fn about_the_list(world: &mut Accounts) {
    assert_eq!(world.rule_looked_at().fields, vec!["rows"]);
}

/// Checks the rule last named is about the player on row `row`, counted from 1.
///
/// # Panics
///
/// Where it is about something else, `row` is 0, or no rule has been named yet.
#[then(expr = "that rule is about the player on row {int}")]
fn about_the_player_on_row(world: &mut Accounts, row: usize) {
    assert_eq!(
        world.rule_looked_at().fields,
        vec![format!(
            "rows.{}",
            row.checked_sub(1).expect("Rows are counted from 1.")
        )]
    );
}
