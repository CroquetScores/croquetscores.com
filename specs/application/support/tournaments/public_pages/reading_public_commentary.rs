//! The steps of reading a commentary's page, over the world of the application's features about
//! accounts and tournaments: askings sent through the mediator the application's tournaments are
//! stood up in, by the tournament's address and the commentary's slug, with nobody signed in or as
//! a reader signed in, and what they answered, each comment named by what it says. What every page
//! says of its tournament is in `reading_tournament_pages.rs`. Included by the steps of reading a
//! commentary.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::public_pages::public_commentary_of_tournament::{
    PublicComment, PublicCommentary, PublicCommentaryOfTournament, TournamentCommentaryToRead,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{then, when};

use crate::accounts::{Accounts, moment};
use crate::reading_tournament_pages::place;

impl Accounts {
    /// Asks for the commentary at `slug` of the tournament at `address` on `website`, as `account`
    /// where one is signed in, keeping what it answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the asking panics on its way through
    /// the mediator, as `Mediator::query` says.
    async fn read_the_commentary(
        &mut self,
        website: &str,
        address: &str,
        slug: &str,
        account: Option<String>,
    ) {
        let outcome = self
            .mediator()
            .query(PublicCommentaryOfTournament {
                website: website.to_owned(),
                address: address.to_owned(),
                slug: slug.to_owned(),
                account,
            })
            .await;
        self.page_answered(outcome, |page| page.tournament.clone());
    }

    /// The commentary's page last read.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a commentary's.
    fn commentary_page(&self) -> &TournamentCommentaryToRead {
        self.page_answered_as::<TournamentCommentaryToRead>()
    }

    /// The commentary the page last read answered.
    ///
    /// # Panics
    ///
    /// Where no page was answered, or the page last read was not a commentary's.
    fn the_commentary_answered(&self) -> &PublicCommentary {
        &self.commentary_page().commentary
    }

    /// The comment answered saying `text`.
    ///
    /// # Panics
    ///
    /// Where no comment saying `text` is answered, or no commentary's page was answered.
    fn comment_answered(&self, text: &str) -> &PublicComment {
        self.the_commentary_answered()
            .comments
            .iter()
            .find(|comment| comment.text == text)
            .unwrap_or_else(|| panic!("{text} is not answered."))
    }
}

// Asking ------------------------------------------------------------------------------------------

/// Asks for the commentary at `slug` of the tournament at `address`, with nobody signed in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(expr = "the public commentary {string} of the tournament at {string} is asked for")]
async fn asked_for(world: &mut Accounts, slug: String, address: String) {
    world
        .read_the_commentary("croquetscores.com", &address, &slug, None)
        .await;
}

/// Asks for the commentary at `slug` of the tournament at `address` on `website`, with nobody
/// signed in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the asking panics on its way through the
/// mediator, as `Mediator::query` says.
#[when(
    expr = "the public commentary {string} of the tournament on {string} at {string} is asked for"
)]
async fn asked_for_on(world: &mut Accounts, slug: String, website: String, address: String) {
    world
        .read_the_commentary(&website, &address, &slug, None)
        .await;
}

/// Asks for the commentary at `slug` of the tournament at `address`, as the reader signed in to the
/// account registered at `signed_in`.
///
/// # Panics
///
/// Where `signed_in` is not an email address, no account was registered at it, no part of the
/// application has been stood up, or the asking panics on its way through the mediator, as
/// `Mediator::query` says.
#[when(
    expr = "the reader signed in to the account for {string} asks for the public commentary {string} of the tournament at {string}"
)]
async fn asked_for_by(world: &mut Accounts, signed_in: String, slug: String, address: String) {
    let account = world.account_id_for(&signed_in).value().to_owned();
    world
        .read_the_commentary("croquetscores.com", &address, &slug, Some(account))
        .await;
}

// The commentary ----------------------------------------------------------------------------------

/// Checks the title of the commentary answered.
///
/// # Panics
///
/// Where it is titled otherwise, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary answered is titled {string}")]
fn titled(world: &mut Accounts, title: String) {
    assert_eq!(world.the_commentary_answered().title, title);
}

/// Checks who the commentary answered is written by.
///
/// # Panics
///
/// Where it is written by somebody else, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary answered is written by {string}")]
fn written_by(world: &mut Accounts, writer: String) {
    assert_eq!(world.the_commentary_answered().writer, writer);
}

/// Checks where the commentary answered is found.
///
/// # Panics
///
/// Where it is found at another address, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary answered is found at {string}")]
fn found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_commentary_answered().address, address);
}

// Checked against the tournament the answer names, which its own scenario checks.
/// Checks the commentary answered has the id the commentary `title` was started with.
///
/// # Panics
///
/// Where it has another id; the id of the tournament answered cannot be read; the commentaries are
/// not kept by anything stood up, or one of them has an id that cannot be read; or no commentary's
/// page was answered.
#[then(expr = "the commentary answered has the id {string} was started with")]
async fn with_its_id(world: &mut Accounts, title: String) {
    let tournament =
        TournamentId::from_str(&world.commentary_page().id).expect("a tournament's id");
    let kept = world.commentary_in(&tournament, &title).await;
    assert_eq!(world.the_commentary_answered().id, kept.value());
}

/// Checks the commentary answered is of the tournament the scenario created as `name`.
///
/// # Panics
///
/// Where it is of another tournament, no tournament called `name` was created, or no commentary's
/// page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the commentary answered is of the tournament {string}")]
fn of_the_tournament(world: &mut Accounts, name: String) {
    assert_eq!(
        world.commentary_page().id,
        world.tournament_named(&name).value()
    );
}

/// Checks the commentary answered is written by the reader asking.
///
/// # Panics
///
/// Where it is not, or no commentary's page was answered.
#[then(expr = "the commentary answered is written by the reader asking")]
fn written_by_reader(world: &mut Accounts) {
    assert!(world.the_commentary_answered().written_by_reader);
}

/// Checks the commentary answered is not written by the reader asking.
///
/// # Panics
///
/// Where it is, or no commentary's page was answered.
#[then(expr = "the commentary answered is not written by the reader asking")]
fn not_written_by_reader(world: &mut Accounts) {
    assert!(!world.the_commentary_answered().written_by_reader);
}

// Its comments ------------------------------------------------------------------------------------

/// Checks how many comments are answered.
///
/// # Panics
///
/// Where another number are, or no commentary's page was answered.
#[then(expr = "{int} comment(s) is/are answered")]
fn so_many_comments(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_commentary_answered().comments.len(), count);
}

/// Checks the comment answered at the place `which`.
///
/// # Panics
///
/// Where another comment is answered there, or none; `which` is no place from first to fifth; or no
/// commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the {word} comment answered is {string}")]
fn comment_in_place(world: &mut Accounts, which: String, text: String) {
    assert_eq!(
        world
            .the_commentary_answered()
            .comments
            .get(place(&which))
            .map(|comment| comment.text.as_str()),
        Some(text.as_str())
    );
}

/// Checks the comment saying `text` is answered with the id it was added with.
///
/// # Panics
///
/// Where it is answered with another id, or the scenario added no comment saying `text`; or where
/// no comment saying `text` is answered, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the comment {string} is answered with the id it was added with")]
fn comment_with_its_id(world: &mut Accounts, text: String) {
    assert_eq!(
        world.comment_answered(&text).id,
        world.comment_saying(&text).value()
    );
}

/// Checks when the comment saying `text` is answered as written.
///
/// # Panics
///
/// Where it is answered as written at another moment, `at` cannot be read as a moment, no comment
/// saying `text` is answered, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the comment {string} is answered as written at {string}")]
fn comment_written_at(world: &mut Accounts, text: String, at: String) {
    assert_eq!(world.comment_answered(&text).written_at, moment(&at));
}

/// Checks the comment saying `text` is answered as not edited.
///
/// # Panics
///
/// Where it is answered as edited, no comment saying `text` is answered, or no commentary's page
/// was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the comment {string} is answered as not edited")]
fn comment_not_edited(world: &mut Accounts, text: String) {
    assert_eq!(world.comment_answered(&text).last_edited_at, None);
}

/// Checks when the comment saying `text` is answered as last edited.
///
/// # Panics
///
/// Where it is answered as last edited at another moment, or never; `at` cannot be read as a
/// moment; no comment saying `text` is answered, or no commentary's page was answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the comment {string} is answered as last edited at {string}")]
fn comment_edited_at(world: &mut Accounts, text: String, at: String) {
    assert_eq!(
        world.comment_answered(&text).last_edited_at,
        Some(moment(&at))
    );
}

// The tournament ----------------------------------------------------------------------------------

/// Checks the tournament of the commentary answered is played by teams.
///
/// # Panics
///
/// Where it is not, or no commentary's page was answered.
#[then(expr = "the tournament of the commentary answered is played by teams")]
fn played_by_teams(world: &mut Accounts) {
    assert!(world.commentary_page().played_by_teams);
}

/// Checks the tournament of the commentary answered is not played by teams.
///
/// # Panics
///
/// Where it is, or no commentary's page was answered.
#[then(expr = "the tournament of the commentary answered is not played by teams")]
fn not_played_by_teams(world: &mut Accounts) {
    assert!(!world.commentary_page().played_by_teams);
}
