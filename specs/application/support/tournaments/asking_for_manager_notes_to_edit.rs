//! The steps of asking for a manager note to edit, over the world of the application's features
//! about manager notes: askings sent through the mediator the application's tournaments are stood
//! up in, about the note the scenario names by its title, and what they answered. Included by the
//! steps of asking for a manager note to edit.
use croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteToEdit;
use croquetscores_domain::tournaments::manager_note::ManagerNoteId;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the note `note` of the tournament `tournament` to edit, as the account written as
    /// `account`, and keeps what it was answered with.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up or the asking panics in the mediator, as
    /// `Mediator::query` says.
    async fn ask_for_a_manager_note_to_edit(
        &mut self,
        account: &str,
        tournament: &TournamentId,
        note: &ManagerNoteId,
    ) {
        let outcome = self
            .mediator()
            .query(ManagerNoteToEdit {
                account: account.to_owned(),
                tournament: tournament.value().to_owned(),
                note: note.value().to_owned(),
            })
            .await;
        self.manager_notes.to_edit = self.answered_or_refused(outcome);
    }

    /// The note answered to edit.
    ///
    /// # Panics
    ///
    /// Where nothing was answered, the note not having been asked for or the asking having been
    /// refused.
    fn the_manager_note_answered(
        &self,
    ) -> &croquetscores_application::operations::tournaments::its_notes::manager_note_to_edit::ManagerNoteAsItIs
{
        self.manager_notes
            .to_edit
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }
}

/// Asks for the note `title` of the tournament `name` to edit, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, the application's tournaments are not stood up or their notes cannot be
/// read, or the asking could not be sent, as `Accounts::ask_for_a_manager_note_to_edit` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the manager note {string} of {string} to edit"
)]
async fn asks(world: &mut Accounts, address: String, title: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &note)
        .await;
}

/// Asks for the note `title` of the tournament `name` to edit, as the account the scenario took
/// hold of.
///
/// # Panics
///
/// Where no account has been taken hold of, no tournament called `name` was created, the
/// application's tournaments are not stood up or their notes cannot be read, or the asking could
/// not be sent, as `Accounts::ask_for_a_manager_note_to_edit` says.
#[when(
    expr = "the reader signed in to that account asks for the manager note {string} of {string} to edit"
)]
async fn that_account_asks(world: &mut Accounts, title: String, name: String) {
    let account = world.account_held();
    let tournament = world.tournament_named(&name);
    let note = world.manager_note_in(&tournament, &title).await;
    world
        .ask_for_a_manager_note_to_edit(&account, &tournament, &note)
        .await;
}

/// Asks for a note the tournament `name` does not have, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or the asking could not be sent, as
/// `Accounts::ask_for_a_manager_note_to_edit` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note {string} does not have to edit"
)]
async fn asks_for_one_there_is_not(world: &mut Accounts, address: String, name: String) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    world
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &ManagerNoteId::mint())
        .await;
}

/// What was written where a note's id is, which is no note's id.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, or no part of the application has been stood up or the asking panics in the
/// mediator, as `Mediator::query` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note of {string} written as {string} to edit"
)]
async fn asks_for_one_written_as(
    world: &mut Accounts,
    address: String,
    name: String,
    written: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let outcome = world
        .mediator()
        .query(ManagerNoteToEdit {
            account: account.value().to_owned(),
            tournament: tournament.value().to_owned(),
            note: written,
        })
        .await;
    world.manager_notes.to_edit = world.answered_or_refused(outcome);
}

/// Another tournament's note, by its id, asked for as one of the tournament named.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `of` or `asked_as` was created, the application's tournaments are not stood up or their notes
/// cannot be read, or the asking could not be sent, as `Accounts::ask_for_a_manager_note_to_edit`
/// says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the manager note {string} of {string} as a note of {string} to edit"
)]
async fn asks_as_a_note_of(
    world: &mut Accounts,
    address: String,
    title: String,
    of: String,
    asked_as: String,
) {
    let account = world.account_id_for(&address);
    let note = world
        .manager_note_in(&world.tournament_named(&of), &title)
        .await;
    let tournament = world.tournament_named(&asked_as);
    world
        .ask_for_a_manager_note_to_edit(account.value(), &tournament, &note)
        .await;
}

/// Asks for a note of a tournament there is not, as the account registered at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, or the asking could
/// not be sent, as `Accounts::ask_for_a_manager_note_to_edit` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for a manager note of a tournament there is not to edit"
)]
async fn asks_in_a_tournament_there_is_not(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    world
        .ask_for_a_manager_note_to_edit(
            account.value(),
            &TournamentId::mint(),
            &ManagerNoteId::mint(),
        )
        .await;
}

/// Checks the note answered is called `title`.
///
/// # Panics
///
/// Where it is called something else, or where nothing was answered, the note not having been asked
/// for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note to edit is called {string}")]
fn answered_is_called(world: &mut Accounts, title: String) {
    assert_eq!(world.the_manager_note_answered().title, title);
}

/// Checks the note answered says `said`, each `\n` in it a line's end.
///
/// # Panics
///
/// Where it says something else or nothing, or where nothing was answered, the note not having been
/// asked for or the asking having been refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note to edit says {string}")]
fn answered_says(world: &mut Accounts, said: String) {
    assert_eq!(
        world.the_manager_note_answered().description.as_deref(),
        Some(said.replace("\\n", "\n").as_str())
    );
}

/// Checks the note answered says nothing besides its title.
///
/// # Panics
///
/// Where it says something, or where nothing was answered, the note not having been asked for or
/// the asking having been refused.
#[then(expr = "the manager note to edit says nothing more")]
fn answered_says_nothing_more(world: &mut Accounts) {
    assert_eq!(world.the_manager_note_answered().description, None);
}
