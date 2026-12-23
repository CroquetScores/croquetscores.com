//! The steps the application's features about manager notes share, over the world of its features
//! about accounts and tournaments, since a note is written by an account on a tournament: what was
//! done before the request the scenario is about, and what a tournament's notes are afterwards,
//! read back from where they are kept through `KeepsManagerNotes`. Each operation's own steps are
//! beside this, in `support/tournaments/its_notes/adding_manager_notes.rs` and the rest. Included
//! by the steps of every feature of the application about manager notes.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::its_notes::add_manager_note::AddManagerNote;
use croquetscores_application::operations::tournaments::its_notes::delete_manager_note::DeleteManagerNote;
use croquetscores_application::operations::tournaments::its_notes::edit_manager_note::EditManagerNote;
use croquetscores_application::operations::tournaments::its_notes::manager_note_operations::ManagerNoteHeading;
use croquetscores_domain::tournaments::manager_note::{ManagerNote, ManagerNoteId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsManagerNotes};

impl Accounts {
    /// What keeps the manager notes.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up.
    pub fn manager_notes_keeping(&self) -> Arc<dyn KeepsManagerNotes> {
        Arc::clone(
            &self
                .manager_notes
                .keeping
                .as_ref()
                .expect(
                    "Nothing keeps manager notes: the application's tournaments are not stood up.",
                )
                .0,
        )
    }

    /// The notes of the tournament named `name`, as its read model lists them.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, the application's tournaments are not stood
    /// up, or reading the notes fails.
    pub async fn manager_notes_named(&self, name: &str) -> Vec<ManagerNoteHeading> {
        let tournament = self.tournament_named(name);
        self.manager_notes_keeping()
            .manager_notes_of(&tournament)
            .await
    }

    /// The id of the note of `tournament` called `title`, as its read model finds it, or else the
    /// one the scenario has had added with that title, which is how a note deleted is found, or one
    /// that names nothing where there is neither.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, or reading the notes fails, or the
    /// read model lists the note by something that is not a note's id.
    pub async fn manager_note_in(&self, tournament: &TournamentId, title: &str) -> ManagerNoteId {
        let listed = self
            .manager_notes_keeping()
            .manager_notes_of(tournament)
            .await
            .into_iter()
            .find(|heading| heading.title == title);
        if let Some(heading) = listed {
            return ManagerNoteId::from_str(&heading.id).expect("a note's id");
        }
        self.manager_notes
            .known
            .iter()
            .find(|(added, _)| added == title)
            .map_or_else(ManagerNoteId::mint, |(_, id)| id.clone())
    }

    /// The note called `title` of the tournament named `name`, as it is kept now.
    ///
    /// # Panics
    ///
    /// Where nothing is kept of the note called `title`, no tournament called `name` was created,
    /// or as `manager_note_in` does: the application's tournaments are not stood up, or reading the
    /// notes fails, or the events read back are not a manager note.
    pub async fn manager_note_called(&self, title: &str, name: &str) -> ManagerNote {
        let id = self
            .manager_note_in(&self.tournament_named(name), title)
            .await;
        self.manager_notes_keeping()
            .manager_note(&id)
            .await
            .unwrap_or_else(|| panic!("{} has no events.", id.value()))
    }

    /// The adding the scenario asks for, as the account written as `account` would ask for it, with
    /// what the scenario has said the note is to say.
    pub fn adding_of(&self, account: &str, tournament: &str, title: &str) -> AddManagerNote {
        AddManagerNote::new(
            account,
            tournament,
            title,
            &self.manager_notes.saying,
            self.moment(),
        )
    }

    /// Notes the id of the note the scenario had added with `title`, in place of any added with it
    /// before.
    pub fn remember_manager_note(&mut self, title: &str, id: ManagerNoteId) {
        let known = &mut self.manager_notes.known;
        known.retain(|(added, _)| added != title);
        known.push((title.to_owned(), id));
    }
}

// What was done before ---------------------------------------------------------------------------

// What the next adding or editing of a note is to say, which a scenario cannot write across more
// than one line, so a line break is written "\n" and sent as the line break it stands for.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the manager note is to say {string}")]
fn is_to_say(world: &mut Accounts, said: String) {
    world.manager_notes.saying = said.replace("\\n", "\n");
}

#[given(expr = "the manager note is to say {int} characters")]
fn is_to_say_so_many(world: &mut Accounts, length: usize) {
    world.manager_notes.saying = "a".repeat(length);
}

// Sent as the scenario's own requests are, and not refused: a scenario that says it was done is not
// about whether it could be. Then the tournament is the one the scenario looks at.
/// Adds the note `title` to the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where adding it is refused, `address` is not an email address or no account was registered at
/// it, no tournament called `name` was created, no part of the application has been stood up, or
/// the mediator panics on the request.
#[given(expr = "{string} has added the manager note {string} to {string}")]
async fn has_added_the_manager_note(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = world.adding_of(account.value(), tournament.value(), &title);
    let id = world.mediator().send(command).await.expect("added");
    world.remember_manager_note(&title, id);
    world.tournaments.looking = Some(tournament);
}

// Sent as the scenario's own requests are, and not refused.
/// Deletes the note `title` of the tournament `name` as the account registered at `address`.
///
/// # Panics
///
/// Where deleting it is refused, `address` is not an email address or no account was registered at
/// it, no tournament called `name` was created, reading the notes fails, no part of the application
/// has been stood up, or the mediator panics on the request.
#[given(expr = "{string} has deleted the manager note {string} of {string}")]
async fn has_deleted_the_manager_note(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let id = world.manager_note_in(&tournament, &title).await;
    let command = DeleteManagerNote::new(
        account.value(),
        tournament.value(),
        id.value(),
        world.moment(),
    );
    world.mediator().send(command).await.expect("deleted");
}

// Sent as the scenario's own requests are, and not refused, saying what the scenario said the next
// note is to say.
/// Edits the note `title` of the tournament `name` to be called `to`, as the account registered at
/// `address`.
///
/// # Panics
///
/// Where editing it is refused, `address` is not an email address or no account was registered at
/// it, no tournament called `name` was created, reading the notes fails, no part of the application
/// has been stood up, or the mediator panics on the request.
#[given(expr = "{string} has edited the manager note {string} of {string} to {string}")]
async fn has_edited_the_manager_note(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let id = world.manager_note_in(&tournament, &title).await;
    let command = EditManagerNote::new(
        account.value(),
        tournament.value(),
        id.value(),
        &to,
        &world.manager_notes.saying,
        world.moment(),
    );
    world.mediator().send(command).await.expect("edited");
}

// What the tournament's notes are afterwards -----------------------------------------------------

/// Checks the tournament `name` has a note called `title`.
///
/// # Panics
///
/// Where it has none, no tournament called `name` was created, the application's tournaments are
/// not stood up, or reading the notes fails.
#[then(expr = "{string} has the manager note {string}")]
async fn has_the_manager_note(world: &mut Accounts, name: String, title: String) {
    let titles: Vec<String> = world
        .manager_notes_named(&name)
        .await
        .into_iter()
        .map(|heading| heading.title)
        .collect();
    assert!(titles.contains(&title), "It has {titles:?}.");
}

/// Checks the tournament `name` has no notes.
///
/// # Panics
///
/// Where it has any, no tournament called `name` was created, the application's tournaments are not
/// stood up, or reading the notes fails.
#[then(expr = "{string} has no manager notes")]
async fn has_no_manager_notes(world: &mut Accounts, name: String) {
    let kept = world.manager_notes_named(&name).await;
    assert!(kept.is_empty(), "It has {kept:?}.");
}

// What one note is afterwards ---------------------------------------------------------------------

/// Checks what the note `title` of the tournament `name` says.
///
/// # Panics
///
/// Where it says something else or nothing, nothing is kept of it, no tournament called `name` was
/// created, the application's tournaments are not stood up, or reading the notes fails.
#[then(expr = "the manager note {string} of {string} says {string}")]
async fn says(world: &mut Accounts, title: String, name: String, said: String) {
    let note = world.manager_note_called(&title, &name).await;
    assert_eq!(
        note.description().map(ToString::to_string),
        Some(said.replace("\\n", "\n"))
    );
}

/// Checks the note `title` of the tournament `name` says nothing besides its title.
///
/// # Panics
///
/// Where it says something, nothing is kept of it, no tournament called `name` was created, the
/// application's tournaments are not stood up, or reading the notes fails.
#[then(expr = "the manager note {string} of {string} says nothing more")]
async fn says_nothing_more(world: &mut Accounts, title: String, name: String) {
    let note = world.manager_note_called(&title, &name).await;
    assert_eq!(note.description().map(ToString::to_string), None);
}

/// Checks the note `title` of the tournament `name` was added by the account registered at
/// `address`.
///
/// # Panics
///
/// Where another account added it, it recorded nothing, no tournament called `name` was created, no
/// account was registered at `address`, the application's tournaments are not stood up, or reading
/// the notes fails or their events. Otherwise never in practice: only where `Event::data` does, and
/// it says why it does not.
#[then(expr = "the manager note {string} of {string} was added by the account for {string}")]
async fn was_added_by(world: &mut Accounts, title: String, name: String, address: String) {
    let id = world
        .manager_note_in(&world.tournament_named(&name), &title)
        .await;
    let events = world.manager_notes_keeping().manager_note_events(&id).await;
    let first = events.first().expect("The note recorded nothing.");
    assert_eq!(
        first.data()["createdBy"],
        world.account_id_for(&address).value()
    );
}

/// Checks where the note `title` of the tournament `name` is found.
///
/// # Panics
///
/// Where it is found elsewhere, nothing is kept of it, no tournament called `name` was created, the
/// application's tournaments are not stood up, or reading the notes fails. Otherwise never in
/// practice: only where `ManagerNote::slug` does, and it says why it does not.
#[then(expr = "the manager note {string} of {string} is found at {string}")]
async fn found_at(world: &mut Accounts, title: String, name: String, slug: String) {
    let note = world.manager_note_called(&title, &name).await;
    assert_eq!(note.slug().to_string(), slug);
}

/// Checks a note of the tournament `name` is found at `slug`.
///
/// # Panics
///
/// Where none is, no tournament called `name` was created, the application's tournaments are not
/// stood up, or reading the notes fails.
#[then(expr = "a manager note of {string} is found at {string}")]
async fn a_note_is_found_at(world: &mut Accounts, name: String, slug: String) {
    let slugs: Vec<String> = world
        .manager_notes_named(&name)
        .await
        .into_iter()
        .map(|heading| heading.slug)
        .collect();
    assert!(slugs.contains(&slug), "They are found at {slugs:?}.");
}
