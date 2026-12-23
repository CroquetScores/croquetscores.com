//! The steps the application's features about commentaries share, over the world of its features
//! about accounts and tournaments, since a commentary is written by an account on a tournament:
//! what was done before the request the scenario is about, and what a tournament's commentaries are
//! afterwards, read back from where they are kept through `KeepsCommentaries`. Each operation's own
//! steps are beside this, in `support/tournaments/its_commentaries/starting_commentaries.rs` and
//! the rest. Included by the steps of every feature of the application about commentaries.
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::commentaries::add_comment::AddComment;
use croquetscores_application::operations::commentaries::delete_comment::DeleteComment;
use croquetscores_application::operations::commentaries::edit_comment::EditComment;
use croquetscores_application::operations::tournaments::its_commentaries::start_commentary::StartCommentary;
use croquetscores_application::operations::tournaments::public_pages::tournament_for_readers::CommentaryListed;
use croquetscores_domain::tournaments::commentary::{CommentId, Commentary, CommentaryId};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then};

use crate::accounts::{Accounts, KeepsCommentaries};

impl Accounts {
    /// What keeps the commentaries, as the scenarios ask it.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up.
    pub fn commentaries_keeping(&self) -> Arc<dyn KeepsCommentaries> {
        Arc::clone(
            &self
                .commentaries
                .keeping
                .as_ref()
                .expect(
                    "Nothing keeps commentaries: the application's tournaments are not stood up.",
                )
                .0,
        )
    }

    /// The commentaries of the tournament named `name`, as its read model lists them.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, the application's tournaments are not stood
    /// up, or reading the commentaries fails.
    pub async fn commentaries_named(&self, name: &str) -> Vec<CommentaryListed> {
        let tournament = self.tournament_named(name);
        self.commentaries_keeping()
            .commentaries_of(&tournament)
            .await
    }

    /// The id of the commentary of the tournament `tournament` called `title`, as the read model of
    /// its commentaries finds it, or one that names nothing where it has none.
    ///
    /// # Panics
    ///
    /// Where the application's tournaments are not stood up, reading the commentaries fails, or the
    /// read model lists the commentary by an id that is not a commentary's.
    pub async fn commentary_in(&self, tournament: &TournamentId, title: &str) -> CommentaryId {
        self.commentaries_keeping()
            .commentaries_of(tournament)
            .await
            .into_iter()
            .find(|listed| listed.title == title)
            .map_or_else(CommentaryId::mint, |listed| {
                CommentaryId::from_str(&listed.id).expect("a commentary's id")
            })
    }

    /// The commentary called `title` of the tournament named `name`, as it is kept now.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was created, it has no commentary called `title`, the
    /// application's tournaments are not stood up, or the commentary cannot be read.
    pub async fn commentary_called(&self, title: &str, name: &str) -> Commentary {
        let id = self
            .commentary_in(&self.tournament_named(name), title)
            .await;
        self.commentaries_keeping()
            .commentary(&id)
            .await
            .unwrap_or_else(|| panic!("{} has no events.", id.value()))
    }

    /// The start the scenario asks for, as the account written as `account` would ask for it.
    pub fn start_of(&self, account: &str, tournament: &str, title: &str) -> StartCommentary {
        StartCommentary::new(account, tournament, title, self.moment())
    }
}

impl Accounts {
    /// That the comment `id` says `text`, which finds it until another comment says the same or an
    /// edit finds it by what it says instead.
    pub fn remember_comment(&mut self, text: &str, id: CommentId) {
        let comments = &mut self.commentaries.comments;
        comments.retain(|(said, _)| said != text);
        comments.push((text.to_owned(), id));
    }

    /// The comment the scenario has had added or edited to say `text`, or one that names nothing
    /// where it has had none.
    pub fn comment_saying(&self, text: &str) -> CommentId {
        self.commentaries
            .comments
            .iter()
            .find(|(said, _)| said == text)
            .map_or_else(CommentId::mint, |(_, id)| id.clone())
    }

    /// What the commentary called `title` of the tournament named `name` says, each comment by what
    /// it says, the first written first.
    ///
    /// # Panics
    ///
    /// As `Accounts::commentary_called` does: where no tournament called `name` was created, it has
    /// no commentary called `title`, or the commentary cannot be read.
    pub async fn texts_in(&self, title: &str, name: &str) -> Vec<String> {
        self.commentary_called(title, name)
            .await
            .comments()
            .iter()
            .map(|comment| comment.text.to_string())
            .collect()
    }
}

// What was done before ---------------------------------------------------------------------------

// Sent as the scenario's own requests are, and not refused: a scenario that says it was done is not
// about whether it could be. Then the tournament is the one the scenario looks at.
/// Starts the commentary `title` on the tournament `name`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, no part of the application has been stood up, or starting it fails or
/// panics, as `Mediator::send` says.
#[given(expr = "{string} has started the commentary {string} on {string}")]
async fn has_started_the_commentary(
    world: &mut Accounts,
    address: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let command = world.start_of(account.value(), tournament.value(), &title);
    world.mediator().send(command).await.expect("started");
    world.tournaments.looking = Some(tournament);
}

// Sent as the scenario's own requests are, and not refused. A scenario cannot write a line break
// inside a step's quotes, so it writes "\n", which is sent as the line break it stands for.
/// Adds the comment `text` to the commentary `title` of `name`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or adding the comment fails or panics, as
/// `Mediator::send` says.
#[given(expr = "{string} has added the comment {string} to {string} of {string}")]
async fn has_added_the_comment(
    world: &mut Accounts,
    address: String,
    text: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let command = AddComment::new(
        account.value(),
        tournament.value(),
        commentary.value(),
        text.replace("\\n", "\n"),
        world.moment(),
    );
    let id = world.mediator().send(command).await.expect("added");
    world.remember_comment(&text, id);
}

// Sent as the scenario's own requests are, and not refused, and found afterwards by what it says
// now. A scenario cannot write a line break inside a step's quotes, so it writes "\n", which is
// sent as the line break it stands for.
/// Edits the comment `text` in the commentary `title` of `name` to say `to`, as the account at
/// `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or editing the comment fails or panics, as
/// `Mediator::send` says.
#[given(expr = "{string} has edited the comment {string} in {string} of {string} to {string}")]
async fn has_edited_the_comment(
    world: &mut Accounts,
    address: String,
    text: String,
    title: String,
    name: String,
    to: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    let command = EditComment::new(
        account.value(),
        tournament.value(),
        commentary.value(),
        comment.value(),
        to.replace("\\n", "\n"),
        world.moment(),
    );
    world.mediator().send(command).await.expect("edited");
    world.commentaries.comments.retain(|(_, id)| *id != comment);
    world.remember_comment(&to, comment);
}

// Sent as the scenario's own requests are, and not refused.
/// Deletes the comment `text` in the commentary `title` of `name`, as the account at `address`.
///
/// # Panics
///
/// Where `address` is not an email address or no account was registered at it, no tournament called
/// `name` was created, its commentaries cannot be read, or deleting the comment fails or panics, as
/// `Mediator::send` says.
#[given(expr = "{string} has deleted the comment {string} in {string} of {string}")]
async fn has_deleted_the_comment(
    world: &mut Accounts,
    address: String,
    text: String,
    title: String,
    name: String,
) {
    let account = world.account_id_for(&address);
    let tournament = world.tournament_named(&name);
    let commentary = world.commentary_in(&tournament, &title).await;
    let comment = world.comment_saying(&text);
    let command = DeleteComment::new(
        account.value(),
        tournament.value(),
        commentary.value(),
        comment.value(),
        world.moment(),
    );
    world.mediator().send(command).await.expect("deleted");
}

// What the commentary is afterwards ---------------------------------------------------------------

/// Checks the commentary `title` of `name` was written by the account at `address`.
///
/// # Panics
///
/// Where another account wrote it, `address` is not an email address or no account was registered
/// at it, or the commentary cannot be found, as `Accounts::commentary_called` says. Otherwise never
/// in practice: only where `Commentary::writer` does, and it says why it does not.
#[then(expr = "the writer of the commentary {string} of {string} is the account for {string}")]
async fn the_writer_is(world: &mut Accounts, title: String, name: String, address: String) {
    let commentary = world.commentary_called(&title, &name).await;
    assert_eq!(commentary.writer(), &world.account_id_for(&address));
}

/// Checks the last event the commentary `title` of `name` recorded was caused by the account at
/// `address`.
///
/// # Panics
///
/// Where another account caused it, the commentary recorded nothing, no account was registered at
/// `address`, no tournament called `name` was created, or its commentaries cannot be read.
/// Otherwise never in practice: only where `Event::data` does, and it says why it does not.
#[then(
    expr = "the last thing the commentary {string} of {string} recorded was caused by the account for {string}"
)]
async fn last_caused_by(world: &mut Accounts, title: String, name: String, address: String) {
    let id = world
        .commentary_in(&world.tournament_named(&name), &title)
        .await;
    let events = world.commentaries_keeping().commentary_events(&id).await;
    let last = events.last().expect("The commentary recorded nothing.");
    assert_eq!(
        last.data()["createdBy"],
        world.account_id_for(&address).value()
    );
}

/// Checks the commentary `title` of `name` is found at `slug`.
///
/// # Panics
///
/// Where it is found at another slug, or the commentary cannot be found, as
/// `Accounts::commentary_called` says. Otherwise never in practice: only where `Commentary::slug`
/// does, and it says why it does not.
#[then(expr = "the commentary {string} of {string} is found at {string}")]
async fn found_at(world: &mut Accounts, title: String, name: String, slug: String) {
    let commentary = world.commentary_called(&title, &name).await;
    assert_eq!(commentary.slug().to_string(), slug);
}

// What the tournament's commentaries are afterwards -----------------------------------------------

/// Checks the tournament `name` has the commentary `title`.
///
/// # Panics
///
/// Where it does not, no tournament called `name` was created, or its commentaries cannot be
/// read.
#[then(expr = "the tournament {string} has the commentary {string}")]
async fn has_the_commentary(world: &mut Accounts, name: String, title: String) {
    let titles: Vec<String> = world
        .commentaries_named(&name)
        .await
        .into_iter()
        .map(|listed| listed.title)
        .collect();
    assert!(titles.contains(&title), "It has {titles:?}.");
}

/// Checks the tournament `name` has no commentaries.
///
/// # Panics
///
/// Where it has one, no tournament called `name` was created, or its commentaries cannot be read.
#[then(expr = "the tournament {string} has no commentaries")]
async fn has_no_commentaries(world: &mut Accounts, name: String) {
    let kept = world.commentaries_named(&name).await;
    assert!(kept.is_empty(), "It has {kept:?}.");
}

// The comments a commentary has ------------------------------------------------------------------

/// Checks the commentary `title` of `name` has the comment `text`.
///
/// # Panics
///
/// Where it does not, or the commentary cannot be found, as `Accounts::commentary_called` says.
#[then(expr = "the commentary {string} of {string} has the comment {string}")]
async fn has_the_comment(world: &mut Accounts, title: String, name: String, text: String) {
    let texts = world.texts_in(&title, &name).await;
    assert!(texts.contains(&text), "It has {texts:?}.");
}

/// Checks the commentary `title` of `name` does not have the comment `text`.
///
/// # Panics
///
/// Where it does, or the commentary cannot be found, as `Accounts::commentary_called` says.
#[then(expr = "the commentary {string} of {string} does not have the comment {string}")]
async fn does_not_have_the_comment(
    world: &mut Accounts,
    title: String,
    name: String,
    text: String,
) {
    let texts = world.texts_in(&title, &name).await;
    assert!(!texts.contains(&text), "It has {texts:?}.");
}

/// Checks the commentary `title` of `name` has no comments.
///
/// # Panics
///
/// Where it has one, or the commentary cannot be found, as `Accounts::commentary_called` says.
#[then(expr = "the commentary {string} of {string} has no comments")]
async fn has_no_comments(world: &mut Accounts, title: String, name: String) {
    assert_eq!(world.texts_in(&title, &name).await, Vec::<String>::new());
}
