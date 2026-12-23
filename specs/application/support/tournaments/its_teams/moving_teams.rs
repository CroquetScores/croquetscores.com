//! The steps of moving a tournament's team up or down, over the world of the application's features
//! about accounts and tournaments: movings sent through the mediator the application's tournaments
//! are stood up in, of the team the scenario names, in the tournament it asks about, and the
//! tournament's teams in their order, read back from where the tournament is kept. Included by the
//! steps of moving a team, and of each feature that writes the way to move as moving a team does.
use croquetscores_application::operations::tournaments::its_teams::move_team::MoveTeam;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks as `account` to move the team `name` the way `way`, and keeps what was answered or why
    /// it was refused.
    ///
    /// # Panics
    ///
    /// Where the scenario neither wrote a tournament nor looks at one, it wrote no team and none of
    /// the tournaments it created has a team called `name`, the application's tournaments are not
    /// stood up or cannot be read, or the mediator panics on
    /// the request.
    async fn move_the_team(&mut self, account: &str, name: &str, way: &str) {
        let tournament = self.tournament_asked_about().await;
        let team = self.team_asked_about(name).await;
        let command = MoveTeam::new(account, &tournament, &team, way, self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    /// The way to move as the scenario wrote it.
    ///
    /// # Panics
    ///
    /// Where the scenario has written no way to move.
    pub(crate) fn way_written(&self) -> String {
        self.tournaments
            .direction_written_as
            .clone()
            .expect("The scenario has written no way to move.")
    }

    /// The name of the team in `place` among the tournament's, counted from 1 as a reader counts
    /// them.
    ///
    /// # Panics
    ///
    /// Where the tournament has no team in `place`, the scenario looks at no tournament, nothing is
    /// kept of it, or the application's tournaments are not stood up or cannot be read.
    async fn team_in_place(&self, place: usize) -> String {
        self.the_tournament()
            .await
            .teams()
            .get(place - 1)
            .unwrap_or_else(|| panic!("The tournament has no team in place {place}."))
            .name()
            .to_string()
    }
}

// Sent as the account asks, and not refused: a scenario that says it was done is not about whether
// it could be.
/// Moves the team `name` the way `way` as the account registered at `address`, and expects it
/// moved.
///
/// # Panics
///
/// Where moving the team is refused, `address` is not an email address or no account was registered
/// at it, or the scenario neither wrote a tournament nor looks at one, it wrote no team and none of
/// the tournaments it created has a team called `name`, the application's tournaments are not stood
/// up or cannot be read, or the mediator panics on the request.
#[given(regex = r#"^"([^"]*)" has moved the team "([^"]*)" (up|down)$"#)]
async fn has_moved(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_team(account.value(), &name, &way).await;
    assert_eq!(world.failure, None, "Moving the team was refused.");
}

#[given(expr = "the way to move is written as {string}")]
fn way_written_as(world: &mut Accounts, written: String) {
    world.tournaments.direction_written_as = Some(written);
}

/// Moves the team `name` the way `way` as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the scenario
/// neither wrote a tournament nor looks at one, it wrote no team and none of the tournaments it
/// created has a team called `name`, the application's tournaments are not stood up or cannot be
/// read, or the mediator panics on the request.
#[when(
    regex = r#"^the reader signed in to the account for "([^"]*)" moves the team "([^"]*)" (up|down)$"#
)]
async fn moves(world: &mut Accounts, address: String, name: String, way: String) {
    let account = world.account_id_for(&address);
    world.move_the_team(account.value(), &name, &way).await;
}

/// Moves the team `name` the way `way` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, or the scenario neither wrote a tournament nor looks at
/// one, it wrote no team and none of the tournaments it created has a team called `name`, the
/// application's tournaments are not stood up or cannot be read, or the mediator panics on the
/// request.
#[when(regex = r#"^the reader signed in to that account moves the team "([^"]*)" (up|down)$"#)]
async fn that_account_moves(world: &mut Accounts, name: String, way: String) {
    let account = world.account_held();
    world.move_the_team(&account, &name, &way).await;
}

/// Moves the team `name` the way written as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, the scenario has
/// written no way to move, or the scenario neither wrote a tournament nor looks at one, it wrote no
/// team and none of the tournaments it created has a team called `name`, the application's
/// tournaments are not stood up or cannot be read, or the
/// mediator panics on the request.
#[when(
    expr = "the reader signed in to the account for {string} moves the team {string} the way written"
)]
async fn moves_the_way_written(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let way = world.way_written();
    world.move_the_team(account.value(), &name, &way).await;
}

// Where a page shows the rule last named: beside the way to move.
/// Checks the rule last named is about the way to move.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the way to move")]
fn about_the_way(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(
        world.broken[world.rules_checked - 1].fields,
        vec!["direction"]
    );
}

// Where a page shows the rule last named: beside the place.
/// Checks the rule last named is about the place to move to.
///
/// # Panics
///
/// Where no rule has been named yet, or the rule last named is about something else.
#[then(expr = "that rule is about the place")]
fn about_the_place(world: &mut Accounts) {
    assert!(world.rules_checked > 0, "No rule has been named yet.");
    assert_eq!(world.broken[world.rules_checked - 1].fields, vec!["place"]);
}

/// Checks the tournament's first team.
///
/// # Panics
///
/// Where it is another team, the tournament has no teams, the scenario looks at no tournament,
/// nothing is kept of it, or the application's tournaments are not stood up or cannot be read.
#[then(expr = "the tournament's first team is {string}")]
async fn first_team(world: &mut Accounts, name: String) {
    assert_eq!(world.team_in_place(1).await, name);
}

/// Checks the tournament's second team.
///
/// # Panics
///
/// Where it is another team, the tournament has fewer than two teams, the scenario looks at no
/// tournament, nothing is kept of it, or the application's tournaments are not stood up or cannot
/// be read.
#[then(expr = "the tournament's second team is {string}")]
async fn second_team(world: &mut Accounts, name: String) {
    assert_eq!(world.team_in_place(2).await, name);
}
