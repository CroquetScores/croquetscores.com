// The steps every list of a website's tournaments shares, over the world of the application's
// features about accounts and tournaments: the filter the scenario chose, and what the last list
// answered, each tournament found by its name. Each list's asking is in its own steps beside this,
// in support/listing_tournaments_in_year.rs and the rest. Included by the steps of every list of a
// website's tournaments.
use croquetscores_application::operations::tournaments::tournaments_of_website::TournamentOfWebsite;
use cucumber::{given, then};

use crate::accounts::Accounts;

impl Accounts {
    // The tournaments answered, once asking was not refused: a step reading them from a refused
    // request would say there are none when the truth is that nobody was told.
    pub fn the_tournaments_listed(&self) -> &[TournamentOfWebsite] {
        self.tournaments
            .listed_of_website
            .as_deref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    fn the_tournament_listed(&self, name: &str) -> &TournamentOfWebsite {
        self.the_tournaments_listed()
            .iter()
            .find(|listed| listed.name == name)
            .unwrap_or_else(|| {
                panic!(
                    "{name} is not answered: {:?}",
                    self.the_tournaments_listed()
                )
            })
    }
}

#[given(expr = "a filter of the country {string}")]
fn a_filter_of_the_country(world: &mut Accounts, country: String) {
    world.tournaments.filter_chosen.country = Some(country);
}

#[given(expr = "a filter of the region {string}")]
fn a_filter_of_the_region(world: &mut Accounts, region: String) {
    world.tournaments.filter_chosen.region = Some(region);
}

#[given(expr = "a filter of the sport {string}")]
fn a_filter_of_the_sport(world: &mut Accounts, sport: String) {
    world.tournaments.filter_chosen.sport = Some(sport);
}

#[then(expr = "{string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    world.the_tournament_listed(&name);
}

#[then(expr = "{string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    assert!(
        world
            .the_tournaments_listed()
            .iter()
            .all(|listed| listed.name != name),
        "{name} is answered: {:?}",
        world.the_tournaments_listed()
    );
}

#[then(regex = r"^(\d+) tournaments? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(
        world.the_tournaments_listed().len(),
        count,
        "{:?}",
        world.the_tournaments_listed()
    );
}

#[then(regex = r#"^the (first|second) tournament answered is "(.*)"$"#)]
fn the_place_answered_is(world: &mut Accounts, place: String, name: String) {
    let at = usize::from(place == "second");
    assert_eq!(
        world
            .the_tournaments_listed()
            .get(at)
            .map(|listed| listed.name.as_str()),
        Some(name.as_str()),
        "{:?}",
        world.the_tournaments_listed()
    );
}

#[then(expr = "{string} is answered as starting on {string}")]
fn answered_as_starting_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.the_tournament_listed(&name).starts, day);
}

#[then(expr = "{string} is answered as finishing on {string}")]
fn answered_as_finishing_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.the_tournament_listed(&name).finishes, day);
}

#[then(expr = "{string} is answered as played in the country {string}")]
fn answered_as_played_in(world: &mut Accounts, name: String, country: String) {
    assert_eq!(world.the_tournament_listed(&name).country, country);
}

#[then(expr = "{string} is answered at the address {string}")]
fn answered_at_the_address(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.the_tournament_listed(&name).address, address);
}
