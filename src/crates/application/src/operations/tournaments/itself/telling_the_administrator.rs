//! Telling the site's administrator of a tournament they would want to know of: one that is
//! national or international, which is the more notable, and one whose name suggests it was only
//! a test. Each is queued in the transaction that keeps the tournament, so that they are told if
//! and only if it is kept, and in English whatever language the reader who made the change was
//! using: the administrator reads the site's own language, as when a service cannot be reached
//! (`report_unreachable_service`).
//!
//! Nothing is told of a tournament on a try website, which is decided here, by the website the
//! tournament was created on, rather than by each handler, so that creating and updating cannot
//! disagree: a try website is for learning the system, what is entered there may be removed, and a
//! reader is sent there to make test tournaments, so a tournament there is practice and not news.

use std::collections::BTreeMap;

use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::tournament::Tournament;

use crate::mediator::failure::Failure;
use crate::ports::email::email_queue::{EmailQueue, EmailToQueue};

/// What a change to a notable tournament was, as the email says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// It was created.
    Added,
    /// It was updated.
    Edited,
}

impl Change {
    fn written(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Edited => "edited",
        }
    }
}

/// Which level `tournament` is notable at, or nothing where it is neither. The one place that says
/// it, since the tournament refuses to be both and a reader of either must agree on which wins.
///
/// # Panics
///
/// Never in practice: only where `Tournament::international` or `Tournament::national` does, and
/// each says why it does not.
#[must_use]
pub fn notable_level_of(tournament: &Tournament) -> Option<&'static str> {
    if tournament.international() {
        Some("international")
    } else if tournament.national() {
        Some("national")
    } else {
        None
    }
}

/// Telling the administrator, at `administrator_email_address`, that `tournament` was changed as
/// `change` says, where it is notable and not on a try website.
///
/// # Errors
///
/// The queue's own failure.
///
/// # Panics
///
/// Where `EmailQueue::queue` does, as it says an implementation may. Otherwise never in practice:
/// only where `Tournament::address`, `Tournament::international`, `Tournament::name`,
/// `Tournament::national` or `Tournament::website` does, and each says why it does not.
pub async fn tell_of_notable_tournament(
    queue: &dyn EmailQueue,
    administrator_email_address: &str,
    tournament: &Tournament,
    change: Change,
    at: ReadOnlyDate,
) -> Result<(), Failure> {
    if tournament.website().is_try() {
        return Ok(());
    }
    let Some(level) = notable_level_of(tournament) else {
        return Ok(());
    };
    queue
        .queue(to_the_administrator(
            "Email.NotableTournament",
            administrator_email_address,
            tournament,
            [("level", level), ("change", change.written())],
            at,
        ))
        .await
}

/// Telling the administrator, at `administrator_email_address`, of `tournament` where its name
/// suggests it was only a test, with what the writer links to its page in the admin by, to look at
/// and remove it from, and where it is not on a try website, which is where a reader is sent to
/// make test tournaments.
///
/// Only creating asks it: a tournament renamed afterwards is not looked at, since somebody who has
/// been through a name once chose it.
///
/// # Errors
///
/// The queue's own failure.
///
/// # Panics
///
/// Where `EmailQueue::queue` does, as it says an implementation may. Otherwise never in practice:
/// only where `Tournament::address`, `Tournament::name` or `Tournament::website` does, and each
/// says why it does not.
pub async fn tell_of_possible_test_tournament(
    queue: &dyn EmailQueue,
    administrator_email_address: &str,
    tournament: &Tournament,
    at: ReadOnlyDate,
) -> Result<(), Failure> {
    if tournament.website().is_try() || !looks_like_a_test(tournament.name().as_str()) {
        return Ok(());
    }
    queue
        .queue(to_the_administrator(
            "Email.PossibleTestTournament",
            administrator_email_address,
            tournament,
            [],
            at,
        ))
        .await
}

// An email of `kind` about `tournament`, filled with its name and address and with `more`.
fn to_the_administrator<const N: usize>(
    kind: &str,
    administrator_email_address: &str,
    tournament: &Tournament,
    more: [(&str, &str); N],
    at: ReadOnlyDate,
) -> EmailToQueue {
    let mut fill = BTreeMap::from([
        ("tournament".to_owned(), tournament.name().to_string()),
        ("address".to_owned(), tournament.address().to_string()),
    ]);
    fill.extend(
        more.into_iter()
            .map(|(name, value)| (name.to_owned(), value.to_owned())),
    );
    EmailToQueue {
        kind: kind.to_owned(),
        to: administrator_email_address.to_owned(),
        account: None,
        reply_to: None,
        language: "en".to_owned(),
        website: tournament.website().host().to_owned(),
        fill,
        link_works_until: None,
        queued_at: at,
    }
}

// Whether `name` holds "test", "fake" or "dummy" as a whole word, in any capitals, so that "Contest
// Open" and "Fakeland Cup" are left alone: a name that merely holds the letters is far more often a
// real tournament than a test one. The issue spelled the third word "dumy", which is taken as a
// slip for "dummy" and not looked for as written. Names are the manager's own words in any
// language, but only the English ones are looked for: they are what somebody learning the site
// types.
//
// A word ends where one of English's letters or digits, or an underscore, is next to anything else,
// as a pattern's `\b` finds the end of one, so a letter of another alphabet ends a word as a space
// does. Compared a byte at a time, which comes to the same: every byte of a character that is not
// one of ASCII's is not one of those.
fn looks_like_a_test(name: &str) -> bool {
    let bytes = name.as_bytes();
    let in_a_word = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'_';
    ["test", "fake", "dummy"].iter().any(|word| {
        (0..bytes.len()).any(|at| {
            let end = at + word.len();
            bytes
                .get(at..end)
                .is_some_and(|found| found.eq_ignore_ascii_case(word.as_bytes()))
                && (at == 0 || !in_a_word(&bytes[at - 1]))
                && !bytes.get(end).is_some_and(in_a_word)
        })
    })
}
