//! The steps of listing a tournament's manager notes, over the world of the application's features
//! about manager notes: listings sent through the mediator the application's tournaments are stood
//! up in, about the tournament the scenario names, and what they answered. Included by the steps of
//! listing the manager notes of a tournament.
use croquetscores_application::operations::tournaments::its_notes::manager_note_operations::ManagerNoteHeading;
use croquetscores_application::operations::tournaments::its_notes::manager_notes_of_tournament::ManagerNotesOfTournament;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Lists the manager notes of `tournament` as `account`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the listing.
    async fn list_the_manager_notes(&mut self, account: &str, tournament: &TournamentId) {
        self.list_the_manager_notes_of(account, tournament.value())
            .await;
    }

    // `tournament` as it is written, which need not be a tournament's id.
    /// Lists the manager notes of the tournament written as `tournament`, as `account`, and keeps
    /// what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the listing.
    async fn list_the_manager_notes_of(&mut self, account: &str, tournament: &str) {
        let outcome = self
            .mediator()
            .query(ManagerNotesOfTournament {
                account: account.to_owned(),
                tournament: tournament.to_owned(),
            })
            .await;
        self.manager_notes.listed = self.answered_or_refused(outcome);
    }

    /// The manager notes answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, or listing was refused.
    fn the_manager_notes_listed(&self) -> &[ManagerNoteHeading] {
        self.manager_notes
            .listed
            .as_deref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }

    /// The note answered `place`th, counting from the first, which is 0.
    ///
    /// # Panics
    ///
    /// Where nothing has been listed yet, listing was refused, or no note was answered in that
    /// place.
    fn the_manager_note_answered_at(&self, place: usize) -> &ManagerNoteHeading {
        self.the_manager_notes_listed()
            .get(place)
            .unwrap_or_else(|| panic!("No manager note was answered {}th.", place + 1))
    }
}

/// Lists the manager notes of the tournament called `name` as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, no tournament called `name` was created, no part
/// of the application has been stood up, or the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the manager notes of {string}"
)]
async fn lists(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .list_the_manager_notes(account.value(), &tournament)
        .await;
}

/// Lists the manager notes of the tournament called `name` as the account taken hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, no part of the
/// application has been stood up, or the mediator panics on the listing.
#[when(expr = "the reader signed in to that account lists the manager notes of {string}")]
async fn that_account_lists(world: &mut Accounts, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    world.list_the_manager_notes(&account, &tournament).await;
}

/// Lists the manager notes of a tournament there is not, as the account registered for `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, no part of the application has been stood up, or
/// the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the manager notes of a tournament there is not"
)]
async fn lists_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .list_the_manager_notes(account.value(), &TournamentId::mint())
        .await;
}

/// Lists the manager notes of the tournament written as `written`, as the account registered for
/// `address`.
///
/// # Panics
///
/// Where no account was registered for `address`, no part of the application has been stood up, or
/// the mediator panics on the listing.
#[when(
    expr = "the reader signed in to the account for {string} lists the manager notes of a tournament written as {string}"
)]
async fn lists_a_tournament_written_as(world: &mut Accounts, address: String, written: String) {
    let account = world.account_id_for(&address);
    world
        .list_the_manager_notes_of(account.value(), &written)
        .await;
}

/// Checks no manager notes are answered.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, or any note is answered.
#[then(expr = "no manager notes are answered")]
fn none_answered(world: &mut Accounts) {
    assert!(world.the_manager_notes_listed().is_empty());
}

/// Checks the first manager note answered has the title `title`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, no note was answered, or the first has
/// another title.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note answered is {string}")]
fn first_answered(world: &mut Accounts, title: String) {
    assert_eq!(world.the_manager_note_answered_at(0).title, title);
}

/// Checks the second manager note answered has the title `title`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, fewer than two notes were answered, or
/// the second has another title.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the second manager note answered is {string}")]
fn second_answered(world: &mut Accounts, title: String) {
    assert_eq!(world.the_manager_note_answered_at(1).title, title);
}

/// Checks the first manager note answered was written at the moment `written`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, no note was answered, `written` cannot
/// be read as a moment, or the first was written at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note answered was written at {string}")]
fn first_answered_written_at(world: &mut Accounts, written: String) {
    assert_eq!(
        world.the_manager_note_answered_at(0).written_at,
        moment(&written)
    );
}

/// Checks the first manager note answered last changed at the moment `written`.
///
/// # Panics
///
/// Where nothing has been listed yet, listing was refused, no note was answered, `written` cannot
/// be read as a moment, or the first last changed at another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first manager note answered last changed at {string}")]
fn first_answered_changed_at(world: &mut Accounts, written: String) {
    assert_eq!(
        world.the_manager_note_answered_at(0).changed_at,
        moment(&written)
    );
}
