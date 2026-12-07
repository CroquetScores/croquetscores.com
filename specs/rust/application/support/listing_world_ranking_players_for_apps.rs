// The steps of asking for a sport's world ranking players for an app, over the world of the
// application's features about the world rankings (support/world_rankings.rs): askings sent through
// the mediator the application's world ranking players for apps are stood up in, with nobody signed
// in, what was answered, and the players changed straight in what keeps them, as an import would
// have left them, since what is answered of them is the scenario's subject and not how they came to
// be so. They are put in by the steps of finding them by name
// (support/finding_world_ranking_players.rs). Included by the steps of asking for a sport's world
// ranking players for an app.
use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::{
    WorldRankingPlayersForApps, WorldRankingPlayersForAppsPage,
};
use croquetscores_application::world_ranking_players::KeptWorldRankingPlayer;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};
use crate::world_rankings::sport_called;

impl Accounts {
    async fn ask_for_the_players_for_apps(&mut self, sport: &str, page: f64) {
        let outcome = self
            .mediator()
            .query(WorldRankingPlayersForApps {
                sport: sport_called(sport),
                changed_since: self.world_rankings.players_changed_since_asked,
                page,
                // A page of 100 where the scenario says nothing, as the feature says, and not the
                // handler's most: the feature is what the scenarios are held to.
                page_size: self.world_rankings.players_page_size_asked.unwrap_or(100.0),
            })
            .await;
        self.world_rankings.players_for_apps = self.answered_or_refused(outcome);
    }

    fn the_players_page(&self) -> &WorldRankingPlayersForAppsPage {
        self.world_rankings
            .players_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    fn the_players_answered(&self) -> Vec<&str> {
        self.the_players_page()
            .players
            .iter()
            .map(|player| player.name.as_str())
            .collect()
    }

    fn the_player_answered(&self, name: &str) -> &KeptWorldRankingPlayer {
        let called: Vec<&KeptWorldRankingPlayer> = self
            .the_players_page()
            .players
            .iter()
            .filter(|player| player.name == name)
            .collect();
        assert_eq!(called.len(), 1, "{} are called {name}.", called.len());
        called[0]
    }
}

// A moment as a scenario writes it, to the millisecond where it says one, which the world's own
// reading of a moment does not take.
fn moment_to_the_millisecond(written: &str) -> ReadOnlyDate {
    if written.contains('.') {
        ReadOnlyDate::from_iso_string(written).expect("a moment")
    } else {
        moment(written)
    }
}

// The first or the second, as a step says it.
fn place(which: &str) -> usize {
    usize::from(which == "second")
}

// Players ---------------------------------------------------------------------------------------

#[given(regex = r#"^the golf croquet players include "([^"]*)" from "([^"]*)"$"#)]
async fn players_include_from(world: &mut Accounts, name: String, country: String) {
    world
        .world_ranking_players_kept()
        .put_in_from(&name, &country)
        .await;
}

#[given(
    regex = r#"^the (association croquet|golf croquet) player "([^"]*)" last changed at "([^"]*)"$"#
)]
async fn player_last_changed_at(world: &mut Accounts, sport: String, name: String, at: String) {
    world
        .world_ranking_players_kept()
        .last_changed_at(sport_called(&sport), &name, &at)
        .await;
}

#[given(
    regex = r#"^the (association croquet|golf croquet) player "([^"]*)" was archived at "([^"]*)"$"#
)]
async fn player_archived_at(world: &mut Accounts, sport: String, name: String, at: String) {
    world
        .world_ranking_players_kept()
        .archived_at(sport_called(&sport), &name, &at)
        .await;
}

#[given(regex = r#"^the (association croquet|golf croquet) player "([^"]*)" is from "([^"]*)"$"#)]
async fn player_is_from(world: &mut Accounts, sport: String, name: String, country: String) {
    world
        .world_ranking_players_kept()
        .is_from(sport_called(&sport), &name, &country)
        .await;
}

#[given(
    regex = r#"^the (association croquet|golf croquet) player "([^"]*)" has the world ranking number (\d+)$"#
)]
async fn player_numbered(world: &mut Accounts, sport: String, name: String, number: i64) {
    world
        .world_ranking_players_kept()
        .numbered(sport_called(&sport), &name, number)
        .await;
}

// Asking ----------------------------------------------------------------------------------------

#[given(expr = "only the world ranking players changed since {string} are to be asked for")]
fn changed_since(world: &mut Accounts, written: String) {
    world.world_rankings.players_changed_since_asked = Some(moment_to_the_millisecond(&written));
}

// Any number is a size for this step, so that one that cannot be asked for can be asked for and
// refused.
#[given(regex = r"^pages of (-?[\d.]+) world ranking players? are to be asked for$")]
fn pages_of(world: &mut Accounts, size: f64) {
    world.world_rankings.players_page_size_asked = Some(size);
}

#[when(regex = r"^the (association croquet|golf croquet) players for apps are asked for$")]
async fn asked_for(world: &mut Accounts, sport: String) {
    world.ask_for_the_players_for_apps(&sport, 1.0).await;
}

// Any number is a page for this step, so that one that cannot be asked for can be asked for and
// refused.
#[when(
    regex = r"^page (-?[\d.]+) of the (association croquet|golf croquet) players for apps is asked for$"
)]
async fn page_asked_for(world: &mut Accounts, page: f64, sport: String) {
    world.ask_for_the_players_for_apps(&sport, page).await;
}

// What was answered -----------------------------------------------------------------------------

#[then(expr = "the world ranking player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    let names = world.the_players_answered();
    assert!(names.contains(&name.as_str()), "Answered {names:?}.");
}

#[then(expr = "the world ranking player {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    let names = world.the_players_answered();
    assert!(!names.contains(&name.as_str()), "Answered {names:?}.");
}

#[then(regex = r#"^the (first|second) world ranking player answered is "([^"]*)"$"#)]
fn answered_in_place(world: &mut Accounts, which: String, name: String) {
    assert_eq!(
        world.the_players_answered().get(place(&which)).copied(),
        Some(name.as_str())
    );
}

#[then(regex = r#"^the (first|second) world ranking player answered is from "([^"]*)"$"#)]
fn answered_in_place_from(world: &mut Accounts, which: String, country: String) {
    let players = &world.the_players_page().players;
    assert_eq!(
        players
            .get(place(&which))
            .and_then(|player| player.country.as_deref()),
        Some(country.as_str())
    );
}

#[then(regex = r"^(\d+) world ranking players? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_players_page().players.len(), count);
}

// Read from both sports' tables, since the scenario does not say which was asked for: the
// identifier answered has to be one the site keeps for a player of that name.
#[then(
    expr = "the world ranking player {string} is answered with the identifier the site keeps for them"
)]
async fn answered_with_identifier(world: &mut Accounts, name: String) {
    let answered = world.the_player_answered(&name).id.clone();
    let kept = world.world_ranking_players_kept();
    let mut identifiers = Vec::new();
    for sport in ["association croquet", "golf croquet"] {
        identifiers.extend(kept.identifiers(sport_called(sport), &name).await);
    }
    assert!(identifiers.contains(&answered), "Kept {identifiers:?}.");
}

#[then(expr = "the world ranking player {string} is answered with the world ranking number {int}")]
fn answered_with_number(world: &mut Accounts, name: String, number: i64) {
    assert_eq!(world.the_player_answered(&name).world_ranking_id, number);
}

#[then(expr = "the world ranking player {string} is answered as from {string}")]
fn answered_from(world: &mut Accounts, name: String, country: String) {
    assert_eq!(
        world.the_player_answered(&name).country.as_deref(),
        Some(country.as_str())
    );
}

#[then(expr = "the world ranking player {string} is answered as from no country")]
fn answered_from_no_country(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_answered(&name).country, None);
}

#[then(expr = "the world ranking player {string} is answered as last changed at {string}")]
fn answered_last_changed_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_player_answered(&name).changed_at,
        moment_to_the_millisecond(&written)
    );
}

#[then(expr = "the world ranking player {string} is answered as archived at {string}")]
fn answered_archived_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_player_answered(&name).archived_at,
        Some(moment_to_the_millisecond(&written))
    );
}

#[then(expr = "the world ranking player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_answered(&name).archived_at, None);
}

// What the page says besides its players, in the words a year's tournaments for an app says it in
// (support/listing_tournaments_for_apps.rs), which is not included where this is.

#[then(expr = "the total answered is {int}")]
fn the_total(world: &mut Accounts, total: usize) {
    assert_eq!(world.the_players_page().total, total);
}

#[then(expr = "the page answered is {int}")]
fn the_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_players_page().page, page);
}

#[then(expr = "the page size answered is {int}")]
fn the_page_size(world: &mut Accounts, size: usize) {
    assert_eq!(world.the_players_page().page_size, size);
}

#[then(expr = "the next page answered is {int}")]
fn the_next_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_players_page().next, Some(page));
}

#[then(expr = "no next page is answered")]
fn no_next_page(world: &mut Accounts) {
    assert_eq!(world.the_players_page().next, None);
}

#[then(expr = "the list is answered as last changed at {string}")]
fn the_list_last_changed_at(world: &mut Accounts, written: String) {
    assert_eq!(
        world.the_players_page().changed_at,
        Some(moment_to_the_millisecond(&written))
    );
}

#[then(expr = "the list is answered as never changed")]
fn the_list_never_changed(world: &mut Accounts) {
    assert_eq!(world.the_players_page().changed_at, None);
}
