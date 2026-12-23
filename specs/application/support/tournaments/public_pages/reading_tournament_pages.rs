//! The steps every public page of a tournament shares, over the world of the application's features
//! about accounts and tournaments: what the last page read answered, kept as whichever page it was,
//! and what it said of the tournament above its own section, which every page says alike. Asked
//! with nobody signed in, since the pages are for anybody. Each page's own asking and what it says
//! of its own section are beside this, in
//! `support/tournaments/public_pages/reading_public_players.rs` and the rest. Included by the steps
//! of every feature about a tournament's public pages.
use std::any::Any;

use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::CompetitionOfTournament;
use croquetscores_application::operations::tournaments::public_pages::tournament_of_page::TournamentHeading;
use cucumber::then;

use crate::accounts::{Accounts, moment};

/// A page as it was answered: what every page says of the tournament, where it has the heading of
/// the tournament's pages, and the page itself, as whichever page it was.
pub struct PageRead {
    /// What the page says of the tournament above its own section, where it has a heading.
    pub heading: Option<TournamentHeading>,
    /// The page itself, as whichever page it was.
    pub page: Box<dyn Any + Send + Sync>,
}

impl Accounts {
    /// Keeps what reading a page answered, or the code it was refused with, for the scenario to
    /// look at: the page, with what `heading` says it says of its tournament.
    pub fn page_answered<P: Any + Send + Sync>(
        &mut self,
        outcome: Result<P, Failure>,
        heading: impl FnOnce(&P) -> TournamentHeading,
    ) {
        self.keep_page(outcome, |page| Some(heading(page)));
    }

    /// Keeps what reading a page answered as `page_answered` does, for a page with no heading of
    /// the tournament's pages above it, as the rankings file has none.
    pub fn page_answered_alone<P: Any + Send + Sync>(&mut self, outcome: Result<P, Failure>) {
        self.keep_page(outcome, |_| None);
    }

    /// Keeps what reading a page answered, with the heading `heading` finds on it, if any.
    fn keep_page<P: Any + Send + Sync>(
        &mut self,
        outcome: Result<P, Failure>,
        heading: impl FnOnce(&P) -> Option<TournamentHeading>,
    ) {
        self.tournaments.page_read.0 = None;
        if let Some(page) = self.answered_or_refused(outcome) {
            self.tournaments.page_read.put(PageRead {
                heading: heading(&page),
                page: Box::new(page),
            });
        }
    }

    /// The page last read, with its heading.
    ///
    /// # Panics
    ///
    /// Where no page was answered: nothing has been read yet, or the reading was refused.
    fn page_read(&self) -> &PageRead {
        assert!(
            self.tournaments.page_read.0.is_some(),
            "No page was answered: {:?}",
            self.failure
        );
        self.tournaments.page_read.get::<PageRead>()
    }

    /// The page last read, as the page the scenario says it was.
    ///
    /// # Panics
    ///
    /// Where no page was answered, as `page_answered_if` says, or the page read was another page.
    pub fn page_answered_as<P: Any>(&self) -> &P {
        self.page_answered_if::<P>()
            .expect("The page read was another page.")
    }

    /// The page last read, if it was the page asked about; for steps that more than one page's
    /// scenarios take.
    ///
    /// # Panics
    ///
    /// Where no page was answered: nothing has been read yet, or the reading was refused.
    pub fn page_answered_if<P: Any>(&self) -> Option<&P> {
        self.page_read().page.downcast_ref::<P>()
    }

    /// The competition `name` the tournament answered has in use.
    ///
    /// # Panics
    ///
    /// Where no page with the heading of the tournament's pages was answered, as `heading_answered`
    /// says, or no competition called `name` is answered in it.
    fn competition_in_use_answered(&self, name: &str) -> &CompetitionOfTournament {
        self.heading_answered()
            .competitions
            .iter()
            .find(|competition| competition.name == name)
            .unwrap_or_else(|| panic!("{name} is not answered."))
    }

    /// What the page last read says of the tournament above its own section.
    ///
    /// # Panics
    ///
    /// Where no page was answered, as `page_read` says, or the page read has no heading of the
    /// tournament's pages, as the rankings file has none.
    fn heading_answered(&self) -> &TournamentHeading {
        self.page_read()
            .heading
            .as_ref()
            .expect("The page read has no heading of the tournament's pages.")
    }
}

/// Where in a list "first", "second" and the rest are.
///
/// # Panics
///
/// Where `ordinal` is none of "first" to "fifth".
pub fn place(ordinal: &str) -> usize {
    ["first", "second", "third", "fourth", "fifth"]
        .iter()
        .position(|each| *each == ordinal)
        .unwrap_or_else(|| panic!("{ordinal} is no place in a list."))
}

/// Checks the name the tournament answered is called by.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, or the tournament
/// answered is called something else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is called {string}")]
fn tournament_called(world: &mut Accounts, name: String) {
    assert_eq!(world.heading_answered().name, name);
}

/// Checks the subtitle the tournament answered has.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, or the tournament
/// answered has another subtitle, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered has the subtitle {string}")]
fn has_the_subtitle(world: &mut Accounts, subtitle: String) {
    assert_eq!(
        world.heading_answered().subtitle.as_deref(),
        Some(subtitle.as_str())
    );
}

/// Checks the tournament answered has no subtitle.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, or the tournament
/// answered has a subtitle.
#[then(expr = "the tournament answered has no subtitle")]
fn has_no_subtitle(world: &mut Accounts) {
    assert_eq!(world.heading_answered().subtitle, None);
}

/// Checks the address the tournament answered is found at.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, or the tournament
/// answered is found at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament answered is found at {string}")]
fn tournament_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.heading_answered().address, address);
}

/// Checks when a manager note of the tournament answered last changed.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, `ordinal` is
/// no place in a list, no manager note is answered at that place, `at` cannot be read as a
/// moment, or the note last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} manager note of the tournament answered last changed at {string}")]
fn manager_note_changed_at(world: &mut Accounts, ordinal: String, at: String) {
    let note = world
        .heading_answered()
        .manager_notes
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} manager note is answered."));
    assert_eq!(note.changed_at, moment(&at));
}

/// Checks when a commentary of the tournament answered last changed.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, `ordinal` is
/// no place in a list, no commentary is answered at that place, `at` cannot be read as a moment,
/// or the commentary last changed at another moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} commentary of the tournament answered last changed at {string}")]
fn commentary_changed_at(world: &mut Accounts, ordinal: String, at: String) {
    let commentary = world
        .heading_answered()
        .commentaries_changed
        .get(place(&ordinal))
        .unwrap_or_else(|| panic!("No {ordinal} commentary is answered."));
    assert_eq!(commentary.changed_at, moment(&at));
}

/// Checks the address a competition of the tournament answered is found at.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, no competition called
/// `name` is answered in it, or it is found at another address.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered as found at {string}")]
fn competition_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.competition_in_use_answered(&name).address, address);
}

/// Checks the group a competition of the tournament answered is in.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, no competition called
/// `name` is answered in it, or it is in another group, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered in the group {string}")]
fn competition_in_group(world: &mut Accounts, name: String, group: String) {
    let answered = world.competition_in_use_answered(&name).group.as_ref();
    assert_eq!(
        answered.map(|group| group.name.as_str()),
        Some(group.as_str())
    );
}

/// Checks the address of the group a competition of the tournament answered is in.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, no competition called
/// `name` is answered in it, or it is in a group found at another
/// address, or in none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered in the group found at {string}")]
fn competition_in_group_at(world: &mut Accounts, name: String, slug: String) {
    let answered = world.competition_in_use_answered(&name).group.as_ref();
    assert_eq!(
        answered.map(|group| group.slug.as_str()),
        Some(slug.as_str())
    );
}

/// Checks a competition of the tournament answered is in no group.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, no competition called
/// `name` is answered in it, or it is in a group.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is answered in no group")]
fn competition_in_no_group(world: &mut Accounts, name: String) {
    assert_eq!(world.competition_in_use_answered(&name).group, None);
}

/// Checks how many competitions of the tournament are answered.
///
/// # Panics
///
/// Where no page with the heading of the tournament's pages was answered, or another number
/// of competitions are answered.
#[then(expr = "{int} competition(s) of the tournament is/are answered")]
fn so_many_competitions(world: &mut Accounts, count: usize) {
    assert_eq!(world.heading_answered().competitions.len(), count);
}
