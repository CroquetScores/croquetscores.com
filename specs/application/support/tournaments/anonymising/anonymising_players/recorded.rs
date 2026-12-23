//! The steps of anonymising players, in `support/tournaments/anonymising/anonymising_players.rs`:
//! the record of each anonymising.

use crate::accounts::{Accounts, moment};
use croquetscores_domain::anonymisings::anonymising::{Anonymising, AnonymisingId};
use croquetscores_domain::events::Event;
use cucumber::{given, then};
use std::str::FromStr;

// A feature's text cannot hold a line break, so a comment of more than one line says each as `\n`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the comment given is {string}")]
fn the_comment_given_is(world: &mut Accounts, comment: String) {
    world.tournaments.comment = comment.replace("\\n", "\n");
}

#[given(expr = "the comment given is {int} characters long")]
fn the_comment_given_is_long(world: &mut Accounts, count: usize) {
    world.tournaments.comment = "x".repeat(count);
}

impl Accounts {
    /// The last anonymising kept, rebuilt from its stream.
    ///
    /// # Panics
    ///
    /// Where none is kept, or its stream does not make one, or nothing keeps tournaments.
    pub(super) async fn last_anonymising(&self) -> Anonymising {
        let kept = self.tournaments_keeping().anonymisings_kept().await;
        let stream = kept.last().expect("an anonymising is kept");
        let events = self.tournaments_keeping().stream_events(stream).await;
        let id = AnonymisingId::from_str(stream).expect("an anonymising's id");
        Anonymising::from_stream(id, &events).expect("an anonymising")
    }
}

/// Checks `count` anonymisings are kept.
///
/// # Panics
///
/// Where some other number is, or nothing keeps tournaments.
#[then(regex = r"^(no|\d+) anonymisings? (?:is|are) recorded$")]
async fn anonymisings_recorded(world: &mut Accounts, count: String) {
    let expected = if count == "no" {
        0
    } else {
        count.parse().expect("a count")
    };
    assert_eq!(
        world.tournaments_keeping().anonymisings_kept().await.len(),
        expected
    );
}

/// Checks the last anonymising kept has `comment`, exactly.
///
/// # Panics
///
/// Where it has another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded has the comment {string}")]
async fn last_anonymising_has_the_comment(world: &mut Accounts, comment: String) {
    assert_eq!(world.last_anonymising().await.comment(), comment);
}

/// Checks the last anonymising kept chose the tournament's own player chosen as `name`.
///
/// # Panics
///
/// Where it did not, or as `last_anonymising`, `tournament_called` and `chosen_in` say.
#[then(expr = "the last anonymising recorded chose {string} of {string}")]
async fn last_anonymising_chose(world: &mut Accounts, name: String, tournament: String) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let anonymising = world.last_anonymising().await;
    assert!(
        anonymising
            .players()
            .iter()
            .any(|kept| kept.team().is_none()
                && kept.tournament().value() == chosen.tournament
                && kept.player() == chosen.player),
        "{:?}",
        anonymising.players()
    );
}

/// Checks the last anonymising kept chose the team's player chosen as `name`.
///
/// # Panics
///
/// Where it did not, or as `last_anonymising`, `tournament_called` and `chosen_in` say.
#[then(
    expr = "the last anonymising recorded chose the team's player {string} of {string} in {string}"
)]
async fn last_anonymising_chose_the_team_player(
    world: &mut Accounts,
    name: String,
    team: String,
    tournament: String,
) {
    let read = world.tournament_called(&tournament).await;
    let chosen = world.chosen_in(&name, &read);
    let written = chosen.team.clone().expect("a team's player was chosen");
    let anonymising = world.last_anonymising().await;
    assert!(
        anonymising.players().iter().any(|kept| kept
            .team()
            .is_some_and(|kept| kept.value() == written)
            && kept.tournament().value() == chosen.tournament
            && kept.player() == chosen.player),
        "{team}: {:?}",
        anonymising.players()
    );
}

/// Checks the last anonymising kept was caused by the account registered for `address`.
///
/// # Panics
///
/// Where it was caused by another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded was caused by the account for {string}")]
async fn last_anonymising_caused_by(world: &mut Accounts, address: String) {
    let account = world.account_id_for(&address);
    let anonymising = world.last_anonymising().await;
    let kept = world
        .tournaments_keeping()
        .stream_events(anonymising.id().value())
        .await;
    assert_eq!(
        kept.first().and_then(Event::created_by),
        Some(account.value())
    );
}

/// Checks the last anonymising kept was recorded at `moment`.
///
/// # Panics
///
/// Where it was recorded at another, or as `last_anonymising` says.
#[then(expr = "the last anonymising recorded happened at {string}")]
async fn last_anonymising_happened_at(world: &mut Accounts, at: String) {
    assert_eq!(world.last_anonymising().await.recorded_at(), moment(&at));
}
