//! The steps of moving a tournament's competition up or down, over the world of the application's
//! features about accounts and tournaments: movings sent through the mediator the application's
//! tournaments are stood up in, of the competition the scenario names, in the tournament it asks
//! about, and the tournament's competitions in their order, read back from where the tournament is
//! kept. The way to move, where the scenario writes it, is moving a team's step, in
//! `support/tournaments/its_teams/moving_teams.rs`, and the competition a request asks about is
//! found as correcting one finds it, in `support/competitions/updating_competitions.rs`. Included
//! by the steps of moving a competition, and of listing competitions, which puts them in order
//! first.
use croquetscores_application::operations::tournaments::its_competitions::move_competition::MoveCompetition;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

/// The place `word` names, counted from 1 as a reader counts them. Counted here rather than with
/// entering a player's, since not every target this is included in enters players.
///
/// # Panics
///
/// Where `word` is not first to fifth.
fn place_counted(word: &str) -> i64 {
    ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == word)
        .and_then(|index| i64::try_from(index + 1).ok())
        .unwrap_or_else(|| panic!("no such place as {word}"))
}

impl Accounts {
    /// Asks as `account` to move the competition `name` the way `way`, and keeps what was answered
    /// or why it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, it wrote no competition's id
    /// and the tournament has no competition called `name`, the application's tournaments are not
    /// stood up or cannot be read, or the mediator panics on
    /// the request.
    async fn move_the_competition(&mut self, account: &str, name: &str, way: &str) {
        self.move_the_competition_to(account, name, way, None).await;
    }

    /// Asks as `account` to move the competition `name` the way `way`, to the place `place` where
    /// it says one, and keeps what was answered or why it was refused.
    ///
    /// # Panics
    ///
    /// As `move_the_competition` does.
    async fn move_the_competition_to(
        &mut self,
        account: &str,
        name: &str,
        way: &str,
        place: Option<i64>,
    ) {
        let tournament = self.tournament_asked_about().await;
        let (competition, _, _) = self.competition_to_update(name).await;
        let command = MoveCompetition::new(account, &tournament, &competition, way, self.moment())
            .to_place(place);
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// The name of the competition in `place` among the tournament's, in the order the tournament
    /// puts them, counted from 1 as a reader counts them.
    ///
    /// # Panics
    ///
    /// Where the tournament has no competition in `place`, the scenario looks at no tournament,
    /// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
    async fn competition_in_place(&self, place: usize) -> String {
        self.the_tournament()
            .await
            .competitions()
            .get(place - 1)
            .unwrap_or_else(|| panic!("The tournament has no competition in place {place}."))
            .reference
            .name()
            .to_string()
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Moves the competition `name` the way `way` as the account registered at `address`, and expects
/// it moved.
///
/// # Panics
///
/// Where moving the competition is refused, `address` is not an email address or no account was
/// registered at it, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// competition's id and the tournament has no competition called `name`, the application's
/// tournaments are not stood up or cannot be read, or the
/// mediator panics on the request.
#[given(regex = r#"^"([^"]*)" has moved the competition "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
    assert_eq!(world.failure, None, "Moving the competition was refused.");
}

/// Moves the competition `name` the way `way` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no competition's id and the tournament has
/// no competition called `name`, the application's tournaments are not stood up or cannot be read,
/// or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the competition "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
}

/// Moves the competition `name` the way `way` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the scenario neither wrote a tournament nor looks at
/// one, it wrote no competition's id and the tournament has no competition called `name`, the
/// application's tournaments are not stood up or cannot be read, or the mediator panics on the
/// request.
#[when(
    regex = r#"^the reader signed in to that account moves the competition "([^"]*)" (up|down)$"#
)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_competition(&account, &name, &way).await;
}

/// Moves the competition `name` the way `way` as the account written as `written`.
///
/// # Panics
///
/// Where the scenario neither wrote a tournament nor looks at one, it wrote no competition's id and
/// the tournament has no competition called `name`, the application's tournaments are not stood up
/// or cannot be read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account written as "([^"]*)" moves the competition "([^"]*)" (up|down)$"#
)]
async fn the_account_written_as_moves(
    world: &mut Accounts,
    written: String,
    name: String,
    way: String,
) {
    world.move_the_competition(&written, &name, &way).await;
}

/// Moves the competition `name` the way written as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has
/// written no way to move, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// competition's id and the tournament has no competition called `name`, the application's
/// tournaments are not stood up or cannot be read, or the
/// mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the competition {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world
        .move_the_competition(account.value(), &name, &way)
        .await;
}

/// Checks the tournament's first competition.
///
/// # Panics
///
/// Where it is another competition, the tournament has none, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's first competition is {string}")]
async fn first_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_place(1).await, name);
}

/// Checks the tournament's second competition.
///
/// # Panics
///
/// Where it is another competition, the tournament has fewer than two, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the tournament's second competition is {string}")]
async fn second_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_place(2).await, name);
}

/// Moves the competition `name` to the place `place`, as the account registered at `address`.
///
/// # Panics
///
/// Where `place` is not first to fifth, and as moving the competition up or down does.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the competition "([^"]*)" to the (first|second|third|fourth|fifth) place$"#
)]
async fn moves_to_the_place(world: &mut Accounts, address: String, name: String, place: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition_to(account.value(), &name, "to", Some(place_counted(&place)))
        .await;
}

/// Moves the competition `name` to a place without saying which, as the account registered at
/// `address`.
///
/// # Panics
///
/// As moving the competition up or down does.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the competition "([^"]*)" to no place$"#
)]
async fn moves_to_no_place(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    world
        .move_the_competition_to(account.value(), &name, "to", None)
        .await;
}

/// Checks the tournament's third competition.
///
/// # Panics
///
/// Where it is another competition, the tournament has fewer than three, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the tournament's third competition is {string}")]
async fn third_competition(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_place(3).await, name);
}
