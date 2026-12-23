//! The steps of the tournaments read models' world, in `support/read_models/held_tournaments.rs`,
//! about a tournament's fingerprints, and how they change.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use croquetscores_application::operations::tournaments::websites::tournaments_of_website::TournamentsByWebsite as _;
use croquetscores_domain::tournaments::value_objects::website::Website;
use cucumber::{given, then, when};

use super::HeldTournaments;
use super::migrations::the_id_of;

// The fingerprint of each tournament on croquetscores.com, by its id.
async fn fingerprints(world: &mut HeldTournaments) -> HashMap<String, String> {
    let website = Website::from_str("croquetscores.com").expect("a website");
    let standing = world.standing().await;
    let by_website = Arc::clone(&standing.by_website);
    standing
        .unit_of_work
        .in_transaction(|| async { by_website.fingerprints_of(website).await })
        .await
        .expect("asked")
        .into_iter()
        .map(|each| (each.id, each.fingerprint))
        .collect()
}

/// Asks for the fingerprints, and keeps them for those asked for next to be compared with.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or asking for them fails.
#[given(expr = "the fingerprints of the tournaments have been asked for")]
async fn fingerprints_have_been_asked_for(world: &mut HeldTournaments) {
    world.fingerprints_before = Some(fingerprints(world).await);
}

/// Asks for the fingerprints.
///
/// # Panics
///
/// Where the scenario's database cannot be made, or asking for them fails.
#[when(expr = "the fingerprints of the tournaments are asked for")]
async fn fingerprints_are_asked_for(world: &mut HeldTournaments) {
    world.fingerprints = Some(fingerprints(world).await);
}

// The fingerprint of the tournament `name` as it was first asked for, and as it was last.
fn before_and_now(world: &HeldTournaments, name: &str) -> (String, String) {
    let id = the_id_of(world, name);
    let of = |answered: &Option<HashMap<String, String>>, when: &str| {
        answered
            .as_ref()
            .unwrap_or_else(|| panic!("The fingerprints were not asked for {when}."))
            .get(&id)
            .unwrap_or_else(|| panic!("{name} was given no fingerprint {when}."))
            .clone()
    };
    (
        of(&world.fingerprints_before, "before"),
        of(&world.fingerprints, "last"),
    )
}

/// Checks the tournament `name` was given the same fingerprint last as it was before.
///
/// # Panics
///
/// Where the fingerprints were not asked for both times, `name` was not given one either time, or
/// the two differ.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} is as it was")]
fn fingerprint_as_it_was(world: &mut HeldTournaments, name: String) {
    let (before, now) = before_and_now(world, &name);
    assert_eq!(before, now, "The fingerprint of {name} has changed.");
}

/// Checks the tournament `name` was given a different fingerprint last from the one it was given
/// before.
///
/// # Panics
///
/// Where the fingerprints were not asked for both times, `name` was not given one either time, or
/// the two are the same.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the fingerprint of {string} has changed")]
fn fingerprint_changed(world: &mut HeldTournaments, name: String) {
    let (before, now) = before_and_now(world, &name);
    assert_ne!(before, now, "The fingerprint of {name} is as it was.");
}
