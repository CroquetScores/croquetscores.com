//! The steps of asking for the tournaments at some addresses, over the world of the application's
//! features about accounts and tournaments: the addresses the scenario said are asked about, and
//! the asking sent through the mediator the application's tournaments are stood up in, with nobody
//! signed in, to the website the request came to. What was answered is said in the words every list
//! of a website's tournaments shares
//! (`support/tournaments/websites/listing_tournaments_of_website.rs`). Included by the steps of
//! asking for the tournaments at some addresses.
use croquetscores_application::operations::tournaments::websites::tournaments_at_addresses::TournamentsAtAddresses;
use cucumber::{given, when};

use crate::accounts::Accounts;

#[given(expr = "the address {string} is asked about")]
fn address_asked_about(world: &mut Accounts, address: String) {
    world.tournaments.addresses_asked_about.push(address);
}

/// Asks for the tournaments at the addresses asked about.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the tournaments at the addresses are asked for")]
async fn asked_for(world: &mut Accounts) {
    let outcome = world
        .mediator()
        .query(TournamentsAtAddresses {
            website: world.website_asked_from(),
            addresses: world.tournaments.addresses_asked_about.clone(),
        })
        .await;
    world.tournaments.listed_of_website = world.answered_or_refused(outcome);
}
