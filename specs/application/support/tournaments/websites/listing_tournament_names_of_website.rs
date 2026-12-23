//! The steps of asking for the names of a website's tournaments, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, with nobody signed in, and what they answered.
//! Included by the steps of asking for the names.
use croquetscores_application::operations::tournaments::websites::tournament_names_of_website::TournamentNamesOfWebsite;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the names of the tournaments on `website`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_names(&mut self, website: &str) {
        let outcome = self
            .mediator()
            .query(TournamentNamesOfWebsite {
                website: website.to_owned(),
            })
            .await;
        self.tournaments.names_answered = self.answered_or_refused(outcome);
    }

    /// The names answered, once asking was not refused: a step reading them from a refused request
    /// would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or asking was refused.
    fn the_names_answered(&self) -> &[String] {
        self.tournaments
            .names_answered
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

// Of croquetscores.com, and not of the website the request came to, since a scenario says that to
// make a tournament on another website and still asks about this one.
/// Asks for the names of the tournaments on croquetscores.com.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the names of the tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world.ask_for_the_names("croquetscores.com").await;
}

/// Asks for the names of the tournaments on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the names of the tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_names(&website).await;
}

/// Checks `name` is among the names answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `name` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    assert!(
        world.the_names_answered().contains(&name),
        "The names answered are {:?}.",
        world.the_names_answered()
    );
}

/// Checks `name` is not among the names answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `name` is answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the name {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(
        !world.the_names_answered().contains(&name),
        "The names answered are {:?}.",
        world.the_names_answered()
    );
}

/// Checks the name answered in `place` is `name`.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another name, or none, is answered in
/// that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second|third) name answered is "([^"]*)"$"#)]
fn the_place_answered_is(world: &mut Accounts, place: String, name: String) {
    let at = ["first", "second", "third"]
        .iter()
        .position(|each| *each == place)
        .expect("a place");
    assert_eq!(world.the_names_answered().get(at), Some(&name));
}

/// Checks how many names are answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another number are answered.
#[then(regex = r"^(\d+) names? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_names_answered().len(),
        count,
        "The names answered are {:?}.",
        world.the_names_answered()
    );
}

/// Checks no name is answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or any name is answered.
#[then(expr = "no name is answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.the_names_answered(), &[] as &[String]);
}
