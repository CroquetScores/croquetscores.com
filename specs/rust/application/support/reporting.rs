// The steps of telling the administrator a service the site needs cannot be reached, over the world
// of the application's features about accounts: reports sent through the mediator reporting is
// stood up in, and what was sent read out of the email queue. Included by the steps of reporting.
use croquetscores_application::operations::accounts::report_unreachable_service::ReportUnreachableService;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, SeenEmail};

impl Accounts {
    async fn report(&mut self, service: &str) {
        let website = self
            .confirmations
            .asking_from
            .clone()
            .unwrap_or_else(|| "croquetscores.com".to_owned());
        let command = ReportUnreachableService::new(service, &website, Some(self.moment()))
            .expect("a report");
        let outcome = self.mediator().send(command).await;
        self.answered_or_refused(outcome);
    }

    async fn the_one_email_for(&self, address: &str) -> SeenEmail {
        let queued: Vec<SeenEmail> = self
            .emails()
            .await
            .into_iter()
            .filter(|email| email.to.as_deref() == Some(address))
            .collect();
        assert_eq!(
            queued.len(),
            1,
            "{} emails are queued for {address}.",
            queued.len()
        );
        queued.into_iter().next().expect("an email")
    }
}

#[when(expr = "{string} is reported unreachable")]
async fn reported(world: &mut Accounts, service: String) {
    world.report(&service).await;
}

#[given(expr = "{string} has been reported unreachable")]
async fn has_been_reported(world: &mut Accounts, service: String) {
    world.report(&service).await;
    assert_eq!(world.failure, None, "Reporting was refused.");
}

#[then(expr = "the email queued for {string} names the service {string}")]
async fn names_the_service(world: &mut Accounts, address: String, service: String) {
    let email = world.the_one_email_for(&address).await;
    assert_eq!(email.fill.get("service"), Some(&service));
}

#[then(expr = "the email queued for {string} says it was found at {string}")]
async fn says_when(world: &mut Accounts, address: String, at: String) {
    let email = world.the_one_email_for(&address).await;
    // As the moment is written down, milliseconds and all, as the TypeScript site writes it, and
    // not made again the way the handler makes it.
    assert_eq!(email.fill.get("when"), Some(&at));
}
