//! The steps of reading the players' lists, over the world of the application's features about
//! accounts, since the reading is what the import and the refresh of names are made with: the list
//! is read through what stands in for the rankings' site, as the application asks for it, and what
//! it answered or was refused with is looked at. Included by the steps of the feature about reading
//! the lists.
use std::sync::Arc;

use croquetscores_application::ports::world_rankings::world_ranking_lists::{
    ListRefused, ListedPlayer, Refusal, WorldRankingLists,
};
use cucumber::{then, when};

use crate::accounts::Accounts;
use crate::world_rankings::sport_called;

impl Accounts {
    /// What stands in for the rankings' site, which the lists are read through.
    ///
    /// # Panics
    ///
    /// Where there is no fake of the world rankings: no part of the application that reads the
    /// lists has been stood up.
    pub fn lists(&self) -> Arc<dyn WorldRankingLists> {
        Arc::clone(
            &self
                .world_rankings
                .lists
                .as_ref()
                .expect("There is no fake of the world rankings.")
                .0,
        )
    }

    /// The players the last reading of a list read.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, or the reading was refused.
    fn players_read(&self) -> &[ListedPlayer] {
        match self
            .world_rankings
            .read
            .as_ref()
            .expect("Nothing has been read.")
        {
            Ok(players) => players,
            Err(refused) => panic!("The reading was refused: {refused:?}."),
        }
    }

    /// What the last reading of a list was refused with.
    ///
    /// # Panics
    ///
    /// Where nothing has been read yet, the reading was not refused, or it failed with something
    /// other than a refusal of the list.
    fn reading_refused(&self) -> &ListRefused {
        match self
            .world_rankings
            .read
            .as_ref()
            .expect("Nothing has been read.")
        {
            Ok(players) => panic!("Expected a refusal, and read {players:?}."),
            Err(refused) => refused
                .downcast_ref::<ListRefused>()
                .unwrap_or_else(|| panic!("Expected a refusal, and got {refused:?}.")),
        }
    }

    /// The duplicate names the last reading of a list was refused for.
    ///
    /// # Panics
    ///
    /// Where the last reading was not refused, as `reading_refused` says, or it was refused for
    /// something other than duplicate names.
    fn duplicates_named(
        &self,
    ) -> &[croquetscores_application::ports::world_rankings::world_ranking_lists::DuplicateName]
    {
        match self.reading_refused().refusal() {
            Refusal::DuplicateNames(duplicates) => duplicates,
            other => panic!("Expected duplicate names, and got {other:?}."),
        }
    }
}

/// Reads the list of `sport`, keeping what it read or was refused with.
///
/// # Panics
///
/// Where there is no fake of the world rankings.
#[when(regex = r"^the (association croquet|golf croquet) list is read$")]
async fn the_list_is_read(world: &mut Accounts, sport: String) {
    let lists = world.lists();
    let read = match sport_called(&sport) {
        croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport::AssociationCroquet => {
            lists.association_croquet_players().await
        }
        croquetscores_application::ports::world_rankings::world_ranking_lists::WorldRankingSport::GolfCroquet => {
            lists.golf_croquet_players().await
        }
    };
    world.world_rankings.read = Some(read);
}

/// Checks the full name of the first player read.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or the first player read is someone
/// else, or nobody is read.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player read is {string}")]
fn the_first_player_read_is(world: &mut Accounts, full_name: String) {
    assert_eq!(
        world
            .players_read()
            .first()
            .map(|player| player.name.as_str()),
        Some(full_name.as_str())
    );
}

/// Checks the first player read has no country.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, nobody is read, or the first player
/// read has a country.
#[then(expr = "the first player read has no country")]
fn the_first_player_has_no_country(world: &mut Accounts) {
    assert_eq!(
        world
            .players_read()
            .first()
            .map(|player| player.country.clone()),
        Some(None)
    );
}

/// Checks the country of the first player read.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, nobody is read, or the first player
/// read is from another country, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the first player read is from {string}")]
fn the_first_player_is_from(world: &mut Accounts, country: String) {
    assert_eq!(
        world
            .players_read()
            .first()
            .and_then(|player| player.country.as_deref()),
        Some(country.as_str())
    );
}

/// Checks the world ranking number of the first player read.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, nobody is read, or the first player
/// read has another number.
#[then(expr = "the first player read has the world ranking number {int}")]
fn the_first_player_has_the_number(world: &mut Accounts, number: i32) {
    assert_eq!(
        world
            .players_read()
            .first()
            .map(|player| player.world_ranking_id),
        Some(number)
    );
}

/// Checks how many players are read.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was refused, or another number of players are read.
#[then(regex = r"^(\d+) players? (?:is|are) read$")]
fn so_many_players_are_read(world: &mut Accounts, count: usize) {
    let players = world.players_read();
    assert_eq!(players.len(), count, "Read {players:?}.");
}

/// Checks the reading was not refused.
///
/// # Panics
///
/// Where nothing has been read yet, or the reading was refused.
#[then(expr = "the reading is not refused")]
fn the_reading_is_not_refused(world: &mut Accounts) {
    world.players_read();
}

/// Checks the code the reading was refused with.
///
/// # Panics
///
/// Where nothing has been read yet, the reading was not refused, or was refused with another code.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the reading is refused with {string}")]
fn the_reading_is_refused_with(world: &mut Accounts, code: String) {
    assert_eq!(world.reading_refused().code(), code);
}

/// Checks the refusal names a duplicate called `name`.
///
/// # Panics
///
/// Where the reading was not refused for duplicate names, as `duplicates_named` says, or no
/// duplicate it names is called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the refusal names {string}")]
fn the_refusal_names(world: &mut Accounts, name: String) {
    assert!(
        world
            .duplicates_named()
            .iter()
            .any(|duplicate| duplicate.name == name)
    );
}

/// Checks the refusal names a duplicate with the world ranking number `number`.
///
/// # Panics
///
/// Where the reading was not refused for duplicate names, as `duplicates_named` says, or no
/// duplicate it names has the world ranking number `number`.
#[then(expr = "the refusal names the world ranking number {int}")]
fn the_refusal_names_the_number(world: &mut Accounts, number: i32) {
    assert!(
        world
            .duplicates_named()
            .iter()
            .any(|duplicate| duplicate.world_ranking_ids.contains(&number))
    );
}
