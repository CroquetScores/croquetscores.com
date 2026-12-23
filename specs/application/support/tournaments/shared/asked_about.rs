//! The steps the application's features about tournaments share, in `support/tournaments.rs`: which
//! tournament a request is about.

use crate::accounts::Accounts;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::given;

/// Where two tournaments have the one name, the one found at `address` now.
///
/// # Panics
///
/// Where no tournament the scenario created is found at `address`; or where nothing keeps
/// tournaments, or reading one's events fails or they are not a tournament.
#[given(expr = "the tournament asked about is the one found at {string}")]
async fn asked_about_found_at(world: &mut Accounts, address: String) {
    let keeping = world.tournaments_keeping();
    for id in world.tournaments.created.clone() {
        let found = keeping.tournament(&id).await;
        if found.is_some_and(|tournament| tournament.address().to_string() == address) {
            world.tournaments.looking = Some(id);
            return;
        }
    }
    panic!("No tournament created is found at {address}.");
}

#[given(expr = "the tournament asked about is one there is not")]
fn asked_about_none(world: &mut Accounts) {
    world.tournaments.looking = Some(TournamentId::mint());
}

#[given(expr = "the tournament asked about is written as {string}")]
fn asked_about_written_as(world: &mut Accounts, written: String) {
    world.tournaments.written_as = Some(written);
}
