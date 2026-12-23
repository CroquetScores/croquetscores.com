//! The steps of reading a tournament's Notes page, over the world of the application's features
//! about accounts and tournaments: askings sent through the mediator the application's tournaments
//! are stood up in, by the tournament's address, with nobody signed in, and what they answered,
//! each note by its place. What every page says of its tournament is in
//! `reading_tournament_pages.rs`. The steps about the notes answered are worded as
//! `listing_manager_notes.rs` words its own, since they say the same of another answer; no feature
//! includes both. Included by the steps of reading a tournament's Notes page.
use croquetscores_application::operations::tournaments::public_pages::public_manager_notes_of_tournament::{
    PublicManagerNoteListed, PublicManagerNotesOfTournament, TournamentManagerNotesToRead,
};
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the Notes page of the tournament at `address` on `website`, keeping what it
    /// answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_manager_notes(&mut self, website: &str, address: &str) {
        let outcome = self
            .mediator()
            .query(PublicManagerNotesOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The Notes page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a Notes page.
    fn manager_notes_page(&self) -> &TournamentManagerNotesToRead {
        self.page_answered_as::<TournamentManagerNotesToRead>()
    }

    /// The manager note answered at the place `which`.
    ///
    /// # Panics
    ///
    /// Where no manager note is answered at the place `which`, `which` is no place from first to
    /// fifth, or no Notes page was answered.
    fn public_manager_note_answered(&self, which: &str) -> &PublicManagerNoteListed {
        self.manager_notes_page()
            .manager_notes
            .get(place(which))
            .unwrap_or_else(|| panic!("No {which} manager note is answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the Notes page of the tournament at `address`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public manager notes of the tournament at {string} are asked for")]
async fn asked_for(world: &mut Accounts, address: String) {
    world
        .read_the_manager_notes("croquetscores.com", &address)
        .await;
}

/// Asks for the Notes page of the tournament at `address` on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public manager notes of the tournament on {string} at {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, address: String) {
    world.read_the_manager_notes(&website, &address).await;
}

// The notes ---------------------------------------------------------------------------------------

/// Checks no manager notes are answered.
///
/// # Panics
///
/// Where some are, or no Notes page was answered.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "no public manager notes are answered")]
fn none_answered(world: &mut Accounts) {
    assert!(world.manager_notes_page().manager_notes.is_empty());
}

/// Checks the title of the manager note answered at the place `which`.
///
/// # Panics
///
/// Where it has another title, no manager note is answered at the place `which`, `which` is no
/// place from first to fifth, or no Notes page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} public manager note answered is {string}")]
fn in_place(world: &mut Accounts, which: String, title: String) {
    assert_eq!(world.public_manager_note_answered(&which).title, title);
}

// The id the scenario's own adding was answered with, so that it is the note added rather than any
// id at all.
/// Checks the manager note answered at the place `which` has the id the manager note `title` was
/// added with.
///
/// # Panics
///
/// Where it has another id, no manager note was added called `title`, no manager note is answered
/// at the place `which`, `which` is no place from first to fifth, or no Notes page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} manager note answered has the id {string} was added with")]
fn with_its_id(world: &mut Accounts, which: String, title: String) {
    let added = world
        .manager_notes
        .known
        .iter()
        .find(|(added, _)| *added == title)
        .unwrap_or_else(|| panic!("No manager note was added called {title}."))
        .1
        .value()
        .to_owned();
    assert_eq!(world.public_manager_note_answered(&which).id, added);
}

/// Checks where the manager note answered at the place `which` is found.
///
/// # Panics
///
/// Where it is found at another address, no manager note is answered at the place `which`, `which`
/// is no place from first to fifth, or no Notes page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} manager note answered is found at {string}")]
fn found_at(world: &mut Accounts, which: String, address: String) {
    assert_eq!(world.public_manager_note_answered(&which).address, address);
}

/// Checks when the manager note answered at the place `which` was written.
///
/// # Panics
///
/// Where it was written at another moment, `at` cannot be read as a moment, no manager note is
/// answered at the place `which`, `which` is no place from first to fifth, or no Notes page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} public manager note answered was written at {string}")]
fn written_at(world: &mut Accounts, which: String, at: String) {
    assert_eq!(
        world.public_manager_note_answered(&which).written_at,
        moment(&at)
    );
}

/// Checks when the manager note answered at the place `which` last changed.
///
/// # Panics
///
/// Where it last changed at another moment, `at` cannot be read as a moment, no manager note is
/// answered at the place `which`, `which` is no place from first to fifth, or no Notes page was
/// answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} public manager note answered last changed at {string}")]
fn changed_at(world: &mut Accounts, which: String, at: String) {
    assert_eq!(
        world.public_manager_note_answered(&which).changed_at,
        moment(&at)
    );
}

// The tournament ----------------------------------------------------------------------------------

/// Checks the tournament of the manager notes answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no Notes page was answered.
#[then(expr = "the tournament of the manager notes answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.manager_notes_page().played_by_teams);
}

/// Checks the tournament of the manager notes answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no Notes page was answered.
#[then(expr = "the tournament of the manager notes answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.manager_notes_page().played_by_teams);
}
