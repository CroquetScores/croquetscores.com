//! The steps of asking for the recent results, over the world of the application's features about
//! accounts and tournaments: the asking sent through the mediator the application's tournaments are
//! stood up in, with nobody signed in, to the website the request came to, with the filter the
//! scenario chose and at the moment it names. What was answered is said in the words every list of
//! a website's tournaments shares
//! (`support/tournaments/websites/listing_tournaments_of_website.rs`). Included by the steps of
//! asking for the recent results.
use croquetscores_application::operations::tournaments::websites::recent_results::RecentResults;
use cucumber::when;

use crate::accounts::{Accounts, moment};

/// Asks for the recent results at the moment `written`.
///
/// # Panics
///
/// Where no part of the application has been stood up, `written` cannot be read as a moment, or the
/// mediator panics on the asking.
#[when(expr = "the recent results are asked for at {string}")]
async fn asked_for_at(world: &mut Accounts, written: String) {
    let outcome = world
        .mediator()
        .query(RecentResults {
            website: world.website_asked_from(),
            at: moment(&written),
            chose: world.tournaments.filter_chosen.clone(),
        })
        .await;
    world.tournaments.listed_of_website = world.answered_or_refused(outcome);
}
