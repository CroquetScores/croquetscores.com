// The steps of asking for the tournaments in a year, over the world of the application's features
// about accounts and tournaments: askings sent through the mediator the application's tournaments
// are stood up in, with nobody signed in and the filter the scenario chose. What was answered is
// said in the words every list of a website's tournaments shares
// (support/listing_tournaments_of_website.rs). Included by the steps of asking for a year's
// tournaments.
use croquetscores_application::operations::tournaments::tournaments_in_year::TournamentsInYear;
use cucumber::when;

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_the_tournaments_in(&mut self, website: &str, year: f64, month: Option<f64>) {
        let outcome = self
            .mediator()
            .query(TournamentsInYear {
                website: website.to_owned(),
                year,
                chose: self.tournaments.filter_chosen.clone(),
                month,
            })
            .await;
        self.tournaments.listed_of_website = self.answered_or_refused(outcome);
    }
}

// Any number is a year for these steps, so that one a tournament cannot start in can be asked for
// and refused.
#[when(expr = "the tournaments in {float} are asked for")]
async fn asked_for(world: &mut Accounts, year: f64) {
    world
        .ask_for_the_tournaments_in("croquetscores.com", year, None)
        .await;
}

#[when(expr = "the tournaments on {string} in {float} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String, year: f64) {
    world.ask_for_the_tournaments_in(&website, year, None).await;
}

#[when(expr = "the tournaments in month {float} of {float} are asked for")]
async fn asked_for_the_month(world: &mut Accounts, month: f64, year: f64) {
    world
        .ask_for_the_tournaments_in("croquetscores.com", year, Some(month))
        .await;
}
