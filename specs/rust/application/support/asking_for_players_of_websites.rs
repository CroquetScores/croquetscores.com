// The steps of asking for a player of a website, over the world of the application's features
// about accounts and tournaments: the question sent through the mediator the application's
// tournaments are stood up in, with nobody signed in, of the website the request came to, and what
// was answered, each of the player's tournaments by its name. Included by the steps of asking for
// a player of a website.
use croquetscores_application::operations::tournaments::player_of_website::PlayerOfWebsite;
use croquetscores_application::operations::tournaments::searching::{
    PlayerOfWebsiteFound, TournamentOfPlayer,
};
use cucumber::{then, when};

use crate::accounts::Accounts;

impl Accounts {
    // The player answered, once the question was not refused: a step reading it from a refusal
    // would say the player has no tournaments when the truth is that nobody was told.
    fn the_player_of_the_website(&self) -> &PlayerOfWebsiteFound {
        self.tournaments
            .player_of_website
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    fn tournament_of_the_player(&self, name: &str) -> &TournamentOfPlayer {
        let player = self.the_player_of_the_website();
        player
            .tournaments
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("The player is not in {name}: {:?}", player.tournaments))
    }

    // The names of the player's tournaments, in the order they were answered.
    fn tournaments_of_the_player(&self) -> Vec<&str> {
        self.the_player_of_the_website()
            .tournaments
            .iter()
            .map(|each| each.name.as_str())
            .collect()
    }
}

#[when(expr = "the player {string} of the website is asked for")]
async fn asked_for(world: &mut Accounts, slug: String) {
    let outcome = world
        .mediator()
        .query(PlayerOfWebsite {
            website: world.website_asked_from(),
            slug,
        })
        .await;
    world.tournaments.player_of_website = world.answered_or_refused(outcome);
}

#[then(expr = "the player of the website is called {string}")]
fn is_called(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_of_the_website().name, name);
}

#[then(expr = "the player of the website is in the tournament {string}")]
fn is_in(world: &mut Accounts, name: String) {
    world.tournament_of_the_player(&name);
}

#[then(expr = "the player of the website is not in the tournament {string}")]
fn is_not_in(world: &mut Accounts, name: String) {
    let names = world.tournaments_of_the_player();
    assert!(
        !names.contains(&name.as_str()),
        "The player is in {name}: {names:?}"
    );
}

#[then(regex = r"^the player of the website is in (\d+) tournaments?$")]
fn is_in_so_many(world: &mut Accounts, count: usize) {
    let names = world.tournaments_of_the_player();
    assert_eq!(names.len(), count, "{names:?}");
}

#[then(expr = "the player's tournament {string} is found at the address {string}")]
fn tournament_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.tournament_of_the_player(&name).address, address);
}

#[then(expr = "the player's tournament {string} starts on {string}")]
fn tournament_starts_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.tournament_of_the_player(&name).starts, day);
}

#[then(expr = "the player's tournament {string} finishes on {string}")]
fn tournament_finishes_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.tournament_of_the_player(&name).finishes, day);
}

#[then(expr = "the player's page in the tournament {string} is found at the address {string}")]
fn page_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(
        world.tournament_of_the_player(&name).player_address,
        address
    );
}

#[then(regex = r#"^the player's tournament "(.*)" is (not )?(national|international)$"#)]
fn tournament_is(world: &mut Accounts, name: String, not: String, which: String) {
    let tournament = world.tournament_of_the_player(&name);
    let is = if which == "national" {
        tournament.national
    } else {
        tournament.international
    };
    assert_eq!(is, not.is_empty(), "{tournament:?}");
}

#[then(regex = r#"^the (first|second|third) tournament of the player of the website is "(.*)"$"#)]
fn the_place_is(world: &mut Accounts, place: String, name: String) {
    let at = match place.as_str() {
        "first" => 0,
        "second" => 1,
        _ => 2,
    };
    let names = world.tournaments_of_the_player();
    assert_eq!(names.get(at).copied(), Some(name.as_str()), "{names:?}");
}
