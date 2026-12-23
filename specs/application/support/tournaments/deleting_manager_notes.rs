//! The steps of deleting a manager note, over the world of the application's features about manager
//! notes: deletings sent through the mediator the application's tournaments are stood up in, about
//! the note the scenario names by its title. Included by the steps of deleting a manager note.
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNote;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Sends a deleting of `note` of `tournament`, as `account`, at the scenario's moment, and
    /// keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics, as
    /// `Mediator::send` says.
    async fn delete_a_manager_note(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        note: &ManagerNoteId,
    ) {
        let command =
            DeleteManagerNote::new(account, tournament.value(), note.value(), self.moment());
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }
}

/// Deletes the manager note `title` of the tournament `name`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, the application's tournaments are not stood up, or the mediator panics on
/// the deleting.
#[when(
    expr = "the reader signed in to the account for {string} deletes the manager note {string} of {string}"
)]
async fn deletes(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .delete_a_manager_note(account.value(), &tournament, &note)
        .await;
}

/// Deletes the manager note `title` of the tournament `name`, as the account the scenario took
/// hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, the
/// application's tournaments are not stood up, or the mediator panics on the deleting.
#[when(expr = "the reader signed in to that account deletes the manager note {string} of {string}")]
async fn that_account_deletes(world: &mut Accounts, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .delete_a_manager_note(&account, &tournament, &note)
        .await;
}

/// Deletes a manager note the tournament `name` does not have.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or the mediator panics on the deleting.
#[when(
    expr = "the reader signed in to the account for {string} deletes a manager note {string} does not have"
)]
async fn deletes_one_there_is_not(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .delete_a_manager_note(account.value(), &tournament, &ManagerNoteId::mint())
        .await;
}

/// What was written where a note's id is, which is no note's id.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, no part of the application has been stood up, or the mediator panics on the
/// deleting.
#[when(
    expr = "the reader signed in to the account for {string} deletes a manager note of {string} written as {string}"
)]
async fn deletes_one_written_as(
    world: &mut Accounts,
    address: String,
    name: String,
    written: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = DeleteManagerNote::new(
        account.value(),
        tournament.value(),
        &written,
        world.moment(),
    );
    let outcome = world.mediator().send(command).await;
    world.answered_or_refused(outcome);
}

/// Deletes a manager note of a tournament never created.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the mediator
/// panics on the deleting.
#[when(
    expr = "the reader signed in to the account for {string} deletes a manager note of a tournament there is not"
)]
async fn deletes_in_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .delete_a_manager_note(
            account.value(),
            &TournamentId::mint(),
            &ManagerNoteId::mint(),
        )
        .await;
}

/// Checks the note `title` of the tournament `name` last recorded its deleting by `address`.
///
/// # Panics
///
/// Where the note recorded nothing, or last recorded something other than its deleting by the
/// account registered at `address`; or where no tournament called `name` was created, no account
/// was registered at `address`, or the application's tournaments are not stood up. Otherwise never
/// in practice: only where `Event::data` does, and it says why it does not.
#[then(expr = "the manager note {string} of {string} was deleted by the account for {string}")]
async fn was_deleted_by(world: &mut Accounts, title: String, name: String, address: String) {
    let id = world
        .manager_note_in(&world.tournament_named(&name), &title)
        .await;
    let events = world.manager_notes_keeping().manager_note_events(&id).await;
    let last = events.last().expect("The note recorded nothing.");
    assert_eq!(last.name(), "manager-note-deleted");
    assert_eq!(
        last.data()["createdBy"],
        world.account_id_for(&address).value()
    );
}
