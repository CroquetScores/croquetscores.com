//! The steps of asking for a sport's world ranking players for an app, over the world of the
//! application's features about the world rankings (`support/world_rankings.rs`): askings sent
//! through the mediator the application's world ranking players for apps are stood up in, with
//! nobody signed in, what was answered, and the players changed straight in what keeps them, as an
//! import would have left them, since what is answered of them is the scenario's subject and not
//! how they came to be so. They are put in by the steps of finding them by name
//! (`support/finding_world_ranking_players.rs`). Included by the steps of asking for a sport's
//! world ranking players for an app.
use std::str::FromStr;

use croquetscores_application::operations::world_rankings::world_ranking_players_for_apps::{
    WorldRankingPlayersForApps, WorldRankingPlayersForAppsPage,
};
use croquetscores_application::world_ranking_players::KeptWorldRankingPlayer;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use cucumber::{given, then, when};

use crate::accounts::{Accounts, moment};
use crate::world_rankings::sport_called;

impl Accounts {
    /// Asks for page `page` of the world ranking players for apps of the sport called `sport`, and
    /// keeps what was answered or why it was refused.
    ///
    /// # Panics
    ///
    /// Where `sport` names no sport with a world ranking list, no part of the application has been
    /// stood up, or the mediator panics on the asking.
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

    /// The page the last asking answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_players_page(&self) -> &WorldRankingPlayersForAppsPage {
        self.world_rankings
            .players_for_apps
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    /// The names of the players the last asking answered, in the order answered.
    ///
    /// # Panics
    ///
    /// Where nothing has been asked yet, or the last asking was refused.
    fn the_players_answered(&self) -> Vec<&str> {
        self.the_players_page()
            .players
            .iter()
            .map(|player| player.name.as_str())
            .collect()
    }

    /// The one player called `name` the last asking answered.
    ///
    /// # Panics
    ///
    /// Where `name` is answered other than once, nothing has been asked yet, or the last asking was
    /// refused.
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

/// A moment as a scenario writes it, to the millisecond where it says one, which the world's own
/// reading of a moment does not take.
///
/// # Panics
///
/// Where `written` cannot be read as a moment.
fn moment_to_the_millisecond(written: &str) -> ReadOnlyDate {
    if written.contains('.') {
        ReadOnlyDate::from_str(written).expect("a moment")
    } else {
        moment(written)
    }
}

/// The first or the second, as a step says it.
fn place(which: &str) -> usize {
    usize::from(which == "second")
}

// Players ---------------------------------------------------------------------------------------

/// Puts a golf croquet player called `name` from `country` straight into what keeps them.
///
/// # Panics
///
/// Where the application's world ranking players are not stood up, or the database cannot be
/// reached or does not take the change.
#[given(regex = r#"^the golf croquet players include "([^"]*)" from "([^"]*)"$"#)]
async fn players_include_from(world: &mut Accounts, name: String, country: String) {
    world
        .world_ranking_players_kept()
        .put_in_from(&name, &country)
        .await;
}

/// Changes when the player of `sport` called `name` last changed, straight in what keeps them.
///
/// # Panics
///
/// Where `name` is not kept just once, or the application's world ranking players are not stood up,
/// or the database cannot be reached or does not take the change.
#[given(
    regex = r#"^the (association croquet|golf croquet) player "([^"]*)" last changed at "([^"]*)"$"#
)]
async fn player_last_changed_at(world: &mut Accounts, sport: String, name: String, at: String) {
    world
        .world_ranking_players_kept()
        .last_changed_at(sport_called(&sport), &name, &at)
        .await;
}

/// Changes when the player of `sport` called `name` was archived, straight in what keeps them.
///
/// # Panics
///
/// Where `name` is not kept just once, or the application's world ranking players are not stood up,
/// or the database cannot be reached or does not take the change.
#[given(
    regex = r#"^the (association croquet|golf croquet) player "([^"]*)" was archived at "([^"]*)"$"#
)]
async fn player_archived_at(world: &mut Accounts, sport: String, name: String, at: String) {
    world
        .world_ranking_players_kept()
        .archived_at(sport_called(&sport), &name, &at)
        .await;
}

/// Changes where the player of `sport` called `name` is from, straight in what keeps them.
///
/// # Panics
///
/// Where `name` is not kept just once, or the application's world ranking players are not stood up,
/// or the database cannot be reached or does not take the change.
#[given(regex = r#"^the (association croquet|golf croquet) player "([^"]*)" is from "([^"]*)"$"#)]
async fn player_is_from(world: &mut Accounts, sport: String, name: String, country: String) {
    world
        .world_ranking_players_kept()
        .is_from(sport_called(&sport), &name, &country)
        .await;
}

/// Changes the world ranking number of the player of `sport` called `name`, straight in what keeps
/// them.
///
/// # Panics
///
/// Where `name` is not kept just once, or the application's world ranking players are not stood up,
/// or the database cannot be reached or does not take the change.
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

/// Notes the moment only the world ranking players changed since are to be asked for.
///
/// # Panics
///
/// Where `written` cannot be read as a moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Asks for the first page of the world ranking players for apps of `sport`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(regex = r"^the (association croquet|golf croquet) players for apps are asked for$")]
async fn asked_for(world: &mut Accounts, sport: String) {
    world.ask_for_the_players_for_apps(&sport, 1.0).await;
}

// Any number is a page for this step, so that one that cannot be asked for can be asked for and
// refused.
/// Asks for page `page` of the world ranking players for apps of `sport`.
///
/// # Panics
///
/// Where no part of the application has been stood up, or the mediator panics on the asking.
#[when(
    regex = r"^page (-?[\d.]+) of the (association croquet|golf croquet) players for apps is asked for$"
)]
async fn page_asked_for(world: &mut Accounts, page: f64, sport: String) {
    world.ask_for_the_players_for_apps(&sport, page).await;
}

// What was answered -----------------------------------------------------------------------------

/// Checks the world ranking player `name` is answered.
///
/// # Panics
///
/// Where `name` is not answered, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered")]
fn is_answered(world: &mut Accounts, name: String) {
    let names = world.the_players_answered();
    assert!(names.contains(&name.as_str()), "Answered {names:?}.");
}

/// Checks the world ranking player `name` is not answered.
///
/// # Panics
///
/// Where `name` is answered, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is not answered")]
fn is_not_answered(world: &mut Accounts, name: String) {
    let names = world.the_players_answered();
    assert!(!names.contains(&name.as_str()), "Answered {names:?}.");
}

/// Checks which player is answered in the place `which` names.
///
/// # Panics
///
/// Where another player or none is answered there, nothing has been asked yet, or the last asking
/// was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the (first|second) world ranking player answered is "([^"]*)"$"#)]
fn answered_in_place(world: &mut Accounts, which: String, name: String) {
    assert_eq!(
        world.the_players_answered().get(place(&which)).copied(),
        Some(name.as_str())
    );
}

/// Checks where the player answered in the place `which` names is from.
///
/// # Panics
///
/// Where they are answered as from another country or none, no player is answered there, nothing
/// has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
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

/// Checks how many world ranking players are answered.
///
/// # Panics
///
/// Where another number are answered, nothing has been asked yet, or the last asking was refused.
#[then(regex = r"^(\d+) world ranking players? (?:is|are) answered$")]
fn so_many_answered(world: &mut Accounts, count: usize) {
    assert_eq!(world.the_players_page().players.len(), count);
}

// Read from both sports' tables, since the scenario does not say which was asked for: the
// identifier answered has to be one the site keeps for a player of that name.
/// Checks the world ranking player `name` is answered with an identifier the site keeps for them.
///
/// # Panics
///
/// Where it is answered with one the site does not keep for a player called `name`, `name` is
/// answered other than once, nothing has been asked yet, or the last asking was refused; or where
/// the application's world ranking players are not stood up, or the database cannot be reached or
/// does not take the query.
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

/// Checks the world ranking number the world ranking player `name` is answered with.
///
/// # Panics
///
/// Where it is answered with another, `name` is answered other than once, nothing has been asked
/// yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered with the world ranking number {int}")]
fn answered_with_number(world: &mut Accounts, name: String, number: i64) {
    assert_eq!(world.the_player_answered(&name).world_ranking_id, number);
}

/// Checks the country the world ranking player `name` is answered as from.
///
/// # Panics
///
/// Where it is answered as from another country or none, `name` is answered other than once,
/// nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered as from {string}")]
fn answered_from(world: &mut Accounts, name: String, country: String) {
    assert_eq!(
        world.the_player_answered(&name).country.as_deref(),
        Some(country.as_str())
    );
}

/// Checks the world ranking player `name` is answered as from no country.
///
/// # Panics
///
/// Where it is answered as from a country, `name` is answered other than once, nothing has been
/// asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered as from no country")]
fn answered_from_no_country(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_answered(&name).country, None);
}

/// Checks the moment the world ranking player `name` is answered as last changed at.
///
/// # Panics
///
/// Where it is answered as another moment, `written` cannot be read as a moment, `name` is answered
/// other than once, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered as last changed at {string}")]
fn answered_last_changed_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_player_answered(&name).changed_at,
        moment_to_the_millisecond(&written)
    );
}

/// Checks the moment the world ranking player `name` is answered as archived at.
///
/// # Panics
///
/// Where it is answered as another moment or as not archived, `written` cannot be read as a moment,
/// `name` is answered other than once, nothing has been asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered as archived at {string}")]
fn answered_archived_at(world: &mut Accounts, name: String, written: String) {
    assert_eq!(
        world.the_player_answered(&name).archived_at,
        Some(moment_to_the_millisecond(&written))
    );
}

/// Checks the world ranking player `name` is answered as not archived.
///
/// # Panics
///
/// Where it is answered as archived, `name` is answered other than once, nothing has been asked
/// yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the world ranking player {string} is answered as not archived")]
fn answered_not_archived(world: &mut Accounts, name: String) {
    assert_eq!(world.the_player_answered(&name).archived_at, None);
}

// What the page says besides its players, in the words a year's tournaments for an app says it in
// (`support/listing_tournaments_for_apps.rs`), which is not included where this is.

/// Checks the total the page answered says.
///
/// # Panics
///
/// Where it says another, nothing has been asked yet, or the last asking was refused.
#[then(expr = "the total answered is {int}")]
fn the_total(world: &mut Accounts, total: usize) {
    assert_eq!(world.the_players_page().total, total);
}

/// Checks the page answered says which page it is.
///
/// # Panics
///
/// Where it says another, nothing has been asked yet, or the last asking was refused.
#[then(expr = "the page answered is {int}")]
fn the_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_players_page().page, page);
}

/// Checks the size of a page the page answered says.
///
/// # Panics
///
/// Where it says another, nothing has been asked yet, or the last asking was refused.
#[then(expr = "the page size answered is {int}")]
fn the_page_size(world: &mut Accounts, size: usize) {
    assert_eq!(world.the_players_page().page_size, size);
}

/// Checks the page answered says which page is next.
///
/// # Panics
///
/// Where it says another or none, nothing has been asked yet, or the last asking was refused.
#[then(expr = "the next page answered is {int}")]
fn the_next_page(world: &mut Accounts, page: usize) {
    assert_eq!(world.the_players_page().next, Some(page));
}

/// Checks the page answered says no page is next.
///
/// # Panics
///
/// Where it says one is, nothing has been asked yet, or the last asking was refused.
#[then(expr = "no next page is answered")]
fn no_next_page(world: &mut Accounts) {
    assert_eq!(world.the_players_page().next, None);
}

/// Checks the moment the page answered says the list last changed at.
///
/// # Panics
///
/// Where it says another moment or none, `written` cannot be read as a moment, nothing has been
/// asked yet, or the last asking was refused.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the list is answered as last changed at {string}")]
fn the_list_last_changed_at(world: &mut Accounts, written: String) {
    assert_eq!(
        world.the_players_page().changed_at,
        Some(moment_to_the_millisecond(&written))
    );
}

/// Checks the page answered says the list never changed.
///
/// # Panics
///
/// Where it says a moment the list last changed at, nothing has been asked yet, or the last asking
/// was refused.
#[then(expr = "the list is answered as never changed")]
fn the_list_never_changed(world: &mut Accounts) {
    assert_eq!(world.the_players_page().changed_at, None);
}
