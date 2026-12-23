//! The steps of asking for the years a website has tournaments in, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, with nobody signed in, and what they answered.
//! Included by the steps of asking for the years.
use croquetscores_application::operations::tournaments::itself::tournament_years::TournamentYears;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the years `website` has tournaments in, of `sport` where it is said, and keeps what
    /// was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_years(&mut self, website: &str, sport: Option<String>) {
        let outcome = self
            .mediator()
            .query(TournamentYears {
                website: website.to_owned(),
                sport,
            })
            .await;
        self.tournaments.years = self.answered_or_refused(outcome);
    }

    /// The years answered, once asking was not refused: a step reading them from a refused request
    /// would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or asking was refused.
    fn the_years_answered(&self) -> &[i32] {
        self.tournaments
            .years
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

/// Asks for the years croquetscores.com has tournaments in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the years of tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world.ask_for_the_years("croquetscores.com", None).await;
}

/// Asks for the years `website` has tournaments in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the years of tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_years(&website, None).await;
}

/// Asks for the years croquetscores.com has tournaments of `sport` in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the years of tournaments for the sport {string} are asked for")]
async fn asked_for_the_sport(world: &mut Accounts, sport: String) {
    world
        .ask_for_the_years("croquetscores.com", Some(sport))
        .await;
}

/// Checks `year` is among the years answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `year` is not answered.
#[then(expr = "the year {int} is answered")]
fn is_answered(world: &mut Accounts, year: i32) {
    assert!(
        world.the_years_answered().contains(&year),
        "The years answered are {:?}.",
        world.the_years_answered()
    );
}

/// Checks `year` is not among the years answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `year` is answered.
#[then(expr = "the year {int} is not answered")]
fn is_not_answered(world: &mut Accounts, year: i32) {
    assert!(
        !world.the_years_answered().contains(&year),
        "The years answered are {:?}.",
        world.the_years_answered()
    );
}

/// Checks the year answered in `place` is `year`.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another year, or none, is answered in
/// that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the (first|second|third) year answered is (\d+)$")]
fn the_place_answered_is(world: &mut Accounts, place: String, year: i32) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == place)
        .expect("a place");
    assert_eq!(world.the_years_answered().get(at), Some(&year));
}

/// Checks how many years are answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another number are answered.
#[then(regex = r"^(\d+) years? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_years_answered().len(), count);
}

/// Checks no year is answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or any year is answered.
#[then(expr = "no year is answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.the_years_answered(), &[] as &[i32]);
}
