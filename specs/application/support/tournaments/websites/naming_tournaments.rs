//! The steps of asking what tournaments are called, over the world of the application's features
//! about accounts and tournaments: the ids the scenario said are asked about, the asking sent
//! through the mediator the application's tournaments are stood up in, with nobody signed in, and
//! what was answered. Included by the steps of asking what tournaments are called.
use croquetscores_application::operations::tournaments::websites::tournaments_named::{
    TournamentNamed, TournamentsNamed,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// The tournaments the last asking named.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_tournaments_named(&self) -> &[TournamentNamed] {
        self.tournaments
            .named
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

/// Notes the id of the tournament `name` as asked about.
///
/// # Panics
///
/// Where no tournament called `name` was created.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the tournament {string} is asked about")]
fn tournament_asked_about(world: &mut Accounts, name: String) {
    let written = world.tournament_named(&name).value().to_owned();
    world.tournaments.ids_asked_about.push(written);
}

#[given(expr = "a tournament there is not is asked about")]
fn none_asked_about(world: &mut Accounts) {
    world
        .tournaments
        .ids_asked_about
        .push(TournamentId::mint().value().to_owned());
}

#[given(expr = "the id {string} is asked about")]
fn id_asked_about(world: &mut Accounts, written: String) {
    world.tournaments.ids_asked_about.push(written);
}

/// Asks what the tournaments asked about are called.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the names are asked for")]
async fn asked_for(world: &mut Accounts) {
    let outcome = world
        .mediator()
        .query(TournamentsNamed {
            tournaments: world.tournaments.ids_asked_about.clone(),
        })
        .await;
    world.tournaments.named = world.answered_or_refused(outcome);
}

/// Checks what the tournament named in the place `place` names is called.
///
/// # Panics
///
/// Where it is called otherwise, none is named there, or nothing has been asked yet, or the last
/// asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) tournament named is called "(.*)"$"#)]
fn named_is_called(world: &mut Accounts, place: String, name: String) {
    let at = usize::from(place == "second");
    assert_eq!(
        world
            .the_tournaments_named()
            .get(at)
            .map(|named| named.name.as_str()),
        Some(name.as_str()),
        "{:?}",
        world.the_tournaments_named()
    );
}

/// Checks the year the first tournament named starts in.
///
/// # Panics
///
/// Where it starts in another, none is named, or nothing has been asked yet, or the last asking was
/// refused.
#[then(expr = "the first tournament named starts in {int}")]
fn named_starts_in(world: &mut Accounts, year: i64) {
    assert_eq!(
        world
            .the_tournaments_named()
            .first()
            .map(|named| named.year),
        Some(year),
        "{:?}",
        world.the_tournaments_named()
    );
}

/// Checks how many tournaments are named.
///
/// # Panics
///
/// Where another number are named, or nothing has been asked yet, or the last asking was refused.
#[then(regex = r"^(\d+) tournaments? (?:is|are) named$")]
fn so_many_named(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_tournaments_named().len(),
        count,
        "{:?}",
        world.the_tournaments_named()
    );
}

/// Checks no tournaments are named.
///
/// # Panics
///
/// Where any are named, or nothing has been asked yet, or the last asking was refused.
#[then(expr = "no tournaments are named")]
fn none_named(world: &mut Accounts) {
    assert_eq!(world.the_tournaments_named(), &[] as &[TournamentNamed]);
}
