//! The steps of reading a note's page, over the world of the application's features about accounts
//! and tournaments: askings sent through the mediator the application's tournaments are stood up
//! in, by the tournament's address and the note's slug, with nobody signed in, and what they
//! answered. What every page says of its tournament is in `reading_tournament_pages.rs`. The steps
//! about the note answered are worded as `asking_for_manager_notes_to_edit.rs` words its own, since
//! they say the same of another answer; no feature includes both. Included by the steps of reading
//! a note.
use croquetscores_application::operations::tournaments::public_pages::public_manager_note_of_tournament::{
    PublicManagerNote, PublicManagerNoteOfTournament, TournamentManagerNoteToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};

impl Accounts {
    /// Asks for the manager note at `slug` of the tournament at `address` on `website`, keeping
    /// what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_manager_note(&mut self, website: &str, address: &str, slug: &str) {
        let outcome = self
            .mediator()
            .query(PublicManagerNoteOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The manager note's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a manager note's.
    fn manager_note_page(&self) -> &TournamentManagerNoteToRead {
        self.page_answered_as::<TournamentManagerNoteToRead>()
    }

    /// The manager note the page last read answered.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a manager note's.
    fn the_public_manager_note(&self) -> &PublicManagerNote {
        &self.manager_note_page().manager_note
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the manager note at `slug` of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public manager note {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_manager_note("croquetscores.com", &address, &slug)
        .await;
}

/// Asks for the manager note at `slug` of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(
    expr = "the public manager note {string} of the tournament on {string} at {string} is asked for"
)]
async fn asked_for_on(world: &mut Accounts, slug: String, website: String, address: String) {
    world.read_the_manager_note(&website, &address, &slug).await;
}

// The note ----------------------------------------------------------------------------------------

/// Checks what the manager note answered is called.
///
/// # Panics
///
/// Where it is called another title, or no manager note's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered is called {string}")]
fn called(world: &mut Accounts, title: String) {
    assert_eq!(world.the_public_manager_note().title, title);
}

// The id the scenario's own adding was answered with, so that it is the note added rather than any
// id at all.
/// Checks the manager note answered has the id the manager note `title` was added with.
///
/// # Panics
///
/// Where it has another id, no manager note was added called `title`, or no manager note's page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered has the id {string} was added with")]
fn with_its_id(world: &mut Accounts, title: String) {
    let added = world
        .manager_notes
        .known
        .iter()
        .find(|(added, _)| *added == title)
        .unwrap_or_else(|| panic!("No manager note was added called {title}."))
        .1
        .value()
        .to_owned();
    assert_eq!(world.the_public_manager_note().id, added);
}

/// Checks what the manager note answered says.
///
/// # Panics
///
/// Where it says something else, or nothing more, or no manager note's page was answered.
#[then(expr = "the manager note answered says {string}")]
fn says(world: &mut Accounts, said: String) {
    assert_eq!(world.the_public_manager_note().description, Some(said));
}

/// Checks the manager note answered says nothing more.
///
/// # Panics
///
/// Where it says something, or no manager note's page was answered.
#[then(expr = "the manager note answered says nothing more")]
fn says_nothing_more(world: &mut Accounts) {
    assert_eq!(world.the_public_manager_note().description, None);
}

/// Checks where the manager note answered is found.
///
/// # Panics
///
/// Where it is found at another address, or no manager note's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered is found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_public_manager_note().address, address);
}

/// Checks when the manager note answered was written.
///
/// # Panics
///
/// Where it was written at another moment, `at` cannot be read as a moment, or no manager note's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered was written at {string}")]
fn written_at(world: &mut Accounts, at: String) {
    assert_eq!(world.the_public_manager_note().written_at, moment(&at));
}

/// Checks the manager note answered has never been edited.
///
/// # Panics
///
/// Where it has been, or no manager note's page was answered.
#[then(expr = "the manager note answered has never been edited")]
fn never_edited(world: &mut Accounts) {
    assert_eq!(world.the_public_manager_note().last_edited_at, None);
}

/// Checks when the manager note answered was last edited.
///
/// # Panics
///
/// Where it was last edited at another moment, or never; `at` cannot be read as a moment; or no
/// manager note's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered was last edited at {string}")]
fn last_edited_at(world: &mut Accounts, at: String) {
    assert_eq!(
        world.the_public_manager_note().last_edited_at,
        Some(moment(&at))
    );
}

/// Checks when the manager note answered last changed.
///
/// # Panics
///
/// Where it last changed at another moment, `at` cannot be read as a moment, or no manager note's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the manager note answered last changed at {string}")]
fn changed_at(world: &mut Accounts, at: String) {
    assert_eq!(world.the_public_manager_note().changed_at, moment(&at));
}

// The tournament ----------------------------------------------------------------------------------

/// Checks the tournament of the manager note answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no manager note's page was answered.
#[then(expr = "the tournament of the manager note answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.manager_note_page().played_by_teams);
}

/// Checks the tournament of the manager note answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no manager note's page was answered.
#[then(expr = "the tournament of the manager note answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.manager_note_page().played_by_teams);
}
