//! The steps of asking for the names of a website's competitions, to suggest one from, over the
//! world of the application's features about accounts and tournaments: askings sent through the
//! mediator the application's tournaments are stood up in, with nobody signed in, and what they
//! answered. What was answered is asked about by the steps of the names of a website's tournaments,
//! in `support/tournaments/websites/listing_tournament_names_of_website.rs`, which read it from the
//! same place. Included by the steps of asking for the names.
use croquetscores_application::operations::tournaments::websites::competition_names_of_website::CompetitionNamesOfWebsite;
use croquetscores_domain::tournaments::tournament::TournamentId;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    // Of the website the request came to.
    /// Asks for the names of the website's competitions, to name one in `tournament`, and keeps
    /// what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_competition_names(&mut self, tournament: &TournamentId) {
        let outcome = self
            .mediator()
            .query(CompetitionNamesOfWebsite {
                website: self.website_asked_from(),
                tournament: tournament.value().to_owned(),
            })
            .await;
        self.tournaments.names_answered = self.answered_or_refused(outcome);
    }
}

/// Asks for the names of competitions, to name one in the tournament called `name`.
///
/// # Panics
///
/// Where no tournament called `name` was created, no part of the application has been stood up, or
/// the mediator panics on the asking.
#[when(expr = "the names of competitions are asked for, to name one in {string}")]
async fn asked_for(world: &mut Accounts, name: String) {
    let tournament = world.tournament_named(&name);
    world.ask_for_the_competition_names(&tournament).await;
}

/// Asks for the names of competitions, to name one in a tournament there is not.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the names of competitions are asked for, to name one in a tournament there is not")]
async fn asked_for_in_none(world: &mut Accounts) {
    world
        .ask_for_the_competition_names(&TournamentId::mint())
        .await;
}
