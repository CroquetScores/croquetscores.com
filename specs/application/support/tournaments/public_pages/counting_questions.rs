//! Asking for a tournament's page and counting the questions it asked of the database, over the
//! world of the application's features about accounts and tournaments, with the step that holds the
//! count. What counts them is the infrastructure's, behind `KeepsTournaments`, since only it knows
//! what a question is. Each page is asked for and its questions counted by the steps of reading it,
//! beside this. Included by the steps of the pages that need what is kept of every competition of a
//! tournament.
use croquetscores_application::mediator::failure::Failure;
use croquetscores_application::mediator::query::Query;
use cucumber::then;

use crate::accounts::Accounts;

impl Accounts {
    /// What the mediator answers `page` with, keeping how many questions answering it asked of the
    /// database.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, the application's tournaments are not,
    /// or the asking panics on its way through the mediator, as `Mediator::query` says.
    pub async fn page_asked_for<Q: Query>(&mut self, page: Q) -> Result<Q::Answer, Failure> {
        let keeping = self.tournaments_keeping();
        let mediator = self.mediator();
        let mut answered = None;
        let asked = keeping
            .questions_asked_by(Box::pin(async {
                answered = Some(mediator.query(page).await);
            }))
            .await;
        self.tournaments.questions_asked = Some(asked);
        answered.expect("The page was asked for and nothing was answered.")
    }

    // A page that was refused asked less than one that was answered, and would be no measure of it.
    /// Keeps how many questions the page last asked for asked, for a later asking to be held to.
    ///
    /// # Panics
    ///
    /// Where the page last asked for was refused or asked nothing, or none has been asked for.
    pub fn questions_are_counted(&mut self) {
        assert_eq!(self.failure, None, "The page was refused.");
        let asked = self
            .tournaments
            .questions_asked
            .expect("No page that counts what it asks has been asked for.");
        assert_ne!(asked, 0, "No questions were counted.");
        self.tournaments.questions_counted = Some(asked);
    }
}

/// Checks the page last asked for asked as many questions as were counted before.
///
/// # Panics
///
/// Where it was refused, or asked more or fewer, or none were counted.
#[then(expr = "the database is asked as many questions as were counted")]
fn as_many_as_counted(world: &mut Accounts) {
    assert_eq!(world.failure, None, "The page was refused.");
    let counted = world
        .tournaments
        .questions_counted
        .expect("No questions were counted.");
    assert_eq!(world.tournaments.questions_asked, Some(counted));
}
