// The steps of finding the world ranking players a name typed may be, over the world of the
// application's features about the world rankings (support/world_rankings.rs): the players put
// straight into what keeps them, as an import would have left them, since what is found among them
// is the scenario's subject and not how they came to be there, and what was found, or what finding
// was refused with. Included by the steps of the feature about finding them.
use croquetscores_application::operations::world_rankings::world_ranking_players_matching::{
    PlayersMatching, WorldRankingPlayersMatching,
};
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::world_rankings::sport_called;

impl Accounts {
    async fn find(&mut self, sport: &str, typed: &str) {
        let outcome = self
            .mediator()
            .query(WorldRankingPlayersMatching {
                sport: sport.to_owned(),
                typed: typed.to_owned(),
            })
            .await;
        self.world_rankings.matched = self.answered_or_refused(outcome);
    }

    fn found(&self) -> &PlayersMatching {
        self.world_rankings
            .matched
            .as_ref()
            .unwrap_or_else(|| panic!("Finding them was refused: {:?}.", self.failure))
    }
}

#[given(regex = r#"^the (association croquet|golf croquet) players include "([^"]*)"$"#)]
async fn players_include(world: &mut Accounts, sport: String, name: String) {
    world
        .world_ranking_players_kept()
        .put_in(sport_called(&sport), &name)
        .await;
}

// Each with a first name of its own, so that every one is a different name.
#[given(
    regex = r#"^the (association croquet|golf croquet) players include (\d+) players with the surname "([^"]*)"$"#
)]
async fn players_include_with_surname(
    world: &mut Accounts,
    sport: String,
    count: usize,
    surname: String,
) {
    for each in 1..=count {
        world
            .world_ranking_players_kept()
            .put_in(sport_called(&sport), &format!("Player{each} {surname}"))
            .await;
    }
}

#[when(regex = r#"^the (association croquet|golf croquet) players matching "([^"]*)" are found$"#)]
async fn found_for(world: &mut Accounts, sport: String, typed: String) {
    let code = sport_called(&sport).code();
    world.find(code, &typed).await;
}

#[when(expr = "the players matching {string} are found for the sport {string}")]
async fn found_for_the_sport(world: &mut Accounts, typed: String, sport: String) {
    world.find(&sport, &typed).await;
}

#[then(expr = "{string} is among the players found")]
fn is_among(world: &mut Accounts, name: String) {
    let players = &world.found().players;
    assert!(players.contains(&name), "Found {players:?}.");
}

#[then(expr = "{string} is not among the players found")]
fn is_not_among(world: &mut Accounts, name: String) {
    let players = &world.found().players;
    assert!(!players.contains(&name), "Found {players:?}.");
}

#[then(expr = "nobody is found")]
fn nobody_is_found(world: &mut Accounts) {
    assert_eq!(world.found().players, Vec::<String>::new());
}

#[then(expr = "the first found is {string}")]
fn the_first_found_is(world: &mut Accounts, name: String) {
    assert_eq!(world.found().players.first(), Some(&name));
}

#[then(expr = "{int} are found")]
fn so_many_are_found(world: &mut Accounts, count: usize) {
    assert_eq!(world.found().players.len(), count);
}

#[then(expr = "the name is known")]
fn the_name_is_known(world: &mut Accounts) {
    assert!(world.found().known);
}

#[then(expr = "the name is not known")]
fn the_name_is_not_known(world: &mut Accounts) {
    assert!(!world.found().known);
}

#[then(expr = "finding them is refused with {string}")]
fn finding_them_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.failure.as_deref(), Some(code.as_str()));
}
