//! The steps of asking for the addresses of a website's tournaments, over the world of the
//! application's features about accounts and tournaments: askings sent through the mediator the
//! application's tournaments are stood up in, with nobody signed in, and what they answered.
//! Included by the steps of asking for the addresses.
use croquetscores_application::operations::tournaments::websites::addresses_of_website::AddressesOfWebsite;
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    /// Asks for the addresses of the tournaments on `website`, and keeps what was answered.
    ///
    /// # Panics
    ///
    /// Where no part of the application has been stood up, or the mediator panics on the asking.
    async fn ask_for_the_addresses(&mut self, website: &str) {
        let outcome = self
            .mediator()
            .query(AddressesOfWebsite {
                website: website.to_owned(),
            })
            .await;
        self.tournaments.addresses_answered = self.answered_or_refused(outcome);
    }

    /// The addresses answered, once asking was not refused: a step reading them from a refused
    /// request would say there are none when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or asking was refused.
    fn the_addresses_answered(&self) -> &[String] {
        self.tournaments
            .addresses_answered
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }
}

// Of croquetscores.com, and not of the website the request came to, since a scenario says that to
// make a tournament on another website and still asks about this one.
/// Asks for the addresses of the tournaments on croquetscores.com.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the addresses of the tournaments are asked for")]
async fn asked_for(world: &mut Accounts) {
    world.ask_for_the_addresses("croquetscores.com").await;
}

/// Asks for the addresses of the tournaments on `website`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(expr = "the addresses of the tournaments on {string} are asked for")]
async fn asked_for_on(world: &mut Accounts, website: String) {
    world.ask_for_the_addresses(&website).await;
}

/// Checks `address` is among the addresses answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `address` is not answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the address {string} is answered")]
fn is_answered(world: &mut Accounts, address: String) {
    assert!(
        world.the_addresses_answered().contains(&address),
        "The addresses answered are {:?}.",
        world.the_addresses_answered()
    );
}

/// Checks `address` is not among the addresses answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or `address` is answered.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the address {string} is not answered")]
fn is_not_answered(world: &mut Accounts, address: String) {
    assert!(
        !world.the_addresses_answered().contains(&address),
        "The addresses answered are {:?}.",
        world.the_addresses_answered()
    );
}

/// Checks the address answered in `place` is `address`.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another address, or none, is
/// answered in that place.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) address answered is "([^"]*)"$"#)]
fn the_place_answered_is(world: &mut Accounts, place: String, address: String) {
    let at = ["first", "second"]
        .iter()
        .position(|each| *each == place)
        .expect("a place");
    assert_eq!(world.the_addresses_answered().get(at), Some(&address));
}

/// Checks how many addresses are answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or another number are answered.
#[then(regex = r"^(\d+) address(?:es)? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_addresses_answered().len(),
        count,
        "The addresses answered are {:?}.",
        world.the_addresses_answered()
    );
}

/// Checks no address is answered.
///
/// # Panics
///
/// Where nothing has been asked yet, asking was refused, or any address is answered.
#[then(expr = "no address is answered")]
fn none_answered(world: &mut Accounts) {
    assert_eq!(world.the_addresses_answered(), &[] as &[String]);
}
