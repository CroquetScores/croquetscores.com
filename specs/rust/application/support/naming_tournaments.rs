// The steps of asking what tournaments are called, over the world of the application's features
// about accounts and tournaments: the ids the scenario said are asked about, the asking sent
// through the mediator the application's tournaments are stood up in, with nobody signed in, and
// what was answered. Included by the steps of asking what tournaments are called.
use croquetscores_application::operations::tournaments::tournaments_named::{
    TournamentNamed, TournamentsNamed,
};
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::{given, then, when};

use crate::accounts::Accounts;

impl Accounts {
    fn the_tournaments_named(&self) -> &[TournamentNamed] {
        self.tournaments
            .named
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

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

#[then(regex = r"^(\d+) tournaments? (?:is|are) named$")]
fn so_many_named(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_tournaments_named().len(),
        count,
        "{:?}",
        world.the_tournaments_named()
    );
}

#[then(expr = "no tournaments are named")]
fn none_named(world: &mut Accounts) {
    assert_eq!(world.the_tournaments_named(), &[] as &[TournamentNamed]);
}
