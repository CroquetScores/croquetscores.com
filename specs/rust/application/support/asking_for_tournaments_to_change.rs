// The steps of asking for a tournament to change, over the world of the application's features
// about tournaments: askings sent through the mediator the application's tournaments are stood up
// in, about the tournament found at the address the scenario names, and what they answered.
// Included by the steps of asking for a tournament to change.
use croquetscores_application::operations::tournaments::tournament_to_change::{
    ChangingTournament, TournamentToChange,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    async fn ask_for_a_tournament_to_change(&mut self, account: String, address: String) {
        let outcome = self
            .mediator()
            .query(TournamentToChange { account, address })
            .await;
        self.tournaments.to_change = self.answered_or_refused(outcome);
    }

    fn the_tournament_to_change(&self) -> &ChangingTournament {
        self.tournaments
            .to_change
            .as_ref()
            .unwrap_or_else(|| panic!("It was not answered: {:?}", self.failure))
    }
}

#[when(
    expr = "the reader signed in to the account for {string} asks to change the tournament at {string}"
)]
async fn asks(world: &mut Accounts, address: String, at: String) {
    let account = world.account_id_for(&address).value().to_owned();
    world.ask_for_a_tournament_to_change(account, at).await;
}

#[when(expr = "the reader signed in to that account asks to change the tournament at {string}")]
async fn that_account_asks(world: &mut Accounts, at: String) {
    let account = world.account_held();
    world.ask_for_a_tournament_to_change(account, at).await;
}

#[then(expr = "the tournament to change is {string}")]
fn is(world: &mut Accounts, name: String) {
    assert_eq!(
        world.the_tournament_to_change().id,
        world.tournament_named(&name).value()
    );
}

#[then(expr = "the tournament to change is found at {string}")]
fn is_found_at(world: &mut Accounts, address: String) {
    assert_eq!(world.the_tournament_to_change().address, address);
}

#[then(expr = "the tournament to change is called {string}")]
fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_tournament_to_change().name, name);
}

#[then(expr = "the tournament to change starts on {string}")]
fn starts_on(world: &mut Accounts, day: String) {
    assert_eq!(world.the_tournament_to_change().starts, day);
}

#[then(expr = "the tournament to change finishes on {string}")]
fn finishes_on(world: &mut Accounts, day: String) {
    assert_eq!(world.the_tournament_to_change().finishes, day);
}

#[then(expr = "the tournament to change is played in the format {string}")]
fn is_played_in_the_format(world: &mut Accounts, format: String) {
    assert_eq!(world.the_tournament_to_change().format, format);
}

#[then(regex = r"^a test of the tournament to change may (not )?be put in a group$")]
fn may_be_put_in_a_group(world: &mut Accounts, not: String) {
    assert_eq!(world.the_tournament_to_change().has_groups, not.is_empty());
}

#[then(expr = "the tournament to change is played in the sport {string}")]
fn is_played_in_the_sport(world: &mut Accounts, sport: String) {
    assert_eq!(world.the_tournament_to_change().sport, sport);
}

#[then(expr = "the tournament to change is played in the country {string}")]
fn is_played_in_the_country(world: &mut Accounts, country: String) {
    assert_eq!(world.the_tournament_to_change().country, country);
}

#[then(expr = "the tournament to change is played in the region {string}")]
fn is_played_in_the_region(world: &mut Accounts, region: String) {
    assert_eq!(
        world.the_tournament_to_change().region.as_deref(),
        Some(region.as_str())
    );
}

#[then(expr = "the tournament to change is played in no region")]
fn is_played_in_no_region(world: &mut Accounts) {
    assert_eq!(world.the_tournament_to_change().region, None);
}

#[then(expr = "the tournament to change has the subtitle {string}")]
fn has_the_subtitle(world: &mut Accounts, subtitle: String) {
    assert_eq!(
        world.the_tournament_to_change().subtitle.as_deref(),
        Some(subtitle.as_str())
    );
}

#[then(expr = "the tournament to change has no subtitle")]
fn has_no_subtitle(world: &mut Accounts) {
    assert_eq!(world.the_tournament_to_change().subtitle, None);
}

#[then(expr = "the tournament to change draws a level test")]
fn draws_a_level_test(world: &mut Accounts) {
    assert!(world.the_tournament_to_change().level_tests_drawn);
}

#[then(expr = "the tournament to change draws no level test")]
fn draws_no_level_test(world: &mut Accounts) {
    assert!(!world.the_tournament_to_change().level_tests_drawn);
}

#[then(regex = r"^the tournament to change is (not )?(national|international)$")]
fn is_national_or_international(world: &mut Accounts, not: String, kind: String) {
    let tournament = world.the_tournament_to_change();
    let is = if kind == "national" {
        tournament.national
    } else {
        tournament.international
    };
    assert_eq!(is, not.is_empty());
}
