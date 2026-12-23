//! The steps of searching a website, over the world of the application's features about accounts
//! and tournaments: the search sent through the mediator the application's tournaments are stood up
//! in, with nobody signed in, of the website the request came to, and what it found, each
//! tournament, player and competition by its name. The names a limit is filled with are put in
//! here too: the tournaments created as any is, and the players and the blocks through the domain,
//! as `support/ports/tournaments/asking_games.rs` puts them in, a hundred at a time in one change.
//! Included by the steps of searching a website.
use std::str::FromStr;

use croquetscores_application::operations::tournaments::websites::search::Search;
use croquetscores_application::operations::tournaments::websites::searching::{
    CompetitionFound, PlayerFound, SearchFound, TournamentFoundByName,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament_player::{
    TournamentPlayerDetails, TournamentPlayerId,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use cucumber::{given, then, when};

use crate::accounts::Accounts;
use crate::tournaments::done_before::has_created_the_tournament;

impl Accounts {
    /// What the search found, once it was not refused: a step reading it from a refused search
    /// would say nothing was found when the truth is that nobody was told.
    ///
    /// # Panics
    ///
    /// Where the search was refused, or none was sent.
    fn the_search_found(&self) -> &SearchFound {
        self.tournaments
            .search_found
            .as_ref()
            .unwrap_or_else(|| panic!("Nothing was answered: {:?}", self.failure))
    }

    /// The tournament called `name` the search found.
    ///
    /// # Panics
    ///
    /// Where no tournament called `name` was found, or the search was refused or none was sent.
    fn tournament_found(&self, name: &str) -> &TournamentFoundByName {
        let found = self.the_search_found();
        found
            .tournaments
            .iter()
            .find(|each| each.tournament.name == name)
            .unwrap_or_else(|| panic!("{name} is not found: {:?}", found.tournaments))
    }

    /// The player called `name` the search found.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was found, or the search was refused or none was sent.
    fn player_found(&self, name: &str) -> &PlayerFound {
        let found = self.the_search_found();
        found
            .players
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} is not found: {:?}", found.players))
    }

    /// The competition called `name` the search found.
    ///
    /// # Panics
    ///
    /// Where no competition called `name` was found, or the search was refused or none was sent.
    fn competition_found(&self, name: &str) -> &CompetitionFound {
        let found = self.the_search_found();
        found
            .competitions
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} is not found: {:?}", found.competitions))
    }

    /// The names of what was found of `kind`, in the order they were answered.
    ///
    /// # Panics
    ///
    /// Where the search was refused, or none was sent.
    fn names_found_of_kind(&self, kind: &str) -> Vec<&str> {
        let found = self.the_search_found();
        match kind {
            "tournament" => found
                .tournaments
                .iter()
                .map(|each| each.tournament.name.as_str())
                .collect(),
            "player" => found
                .players
                .iter()
                .map(|each| each.name.as_str())
                .collect(),
            _ => found
                .competitions
                .iter()
                .map(|each| each.name.as_str())
                .collect(),
        }
    }
}

// What a limit is filled with ---------------------------------------------------------------------

// Each as the scenario has said the next tournament is to be, and called `name` and its number,
// counting from 1.
/// Creates `count` tournaments called `name` and a number, as the account registered at
/// `organiser`.
///
/// # Panics
///
/// Where creating any of them fails, as `has_created_the_tournament` says.
#[given(expr = "{string} has created {int} tournaments called {string} followed by a number")]
async fn so_many_tournaments(world: &mut Accounts, organiser: String, count: usize, name: String) {
    for each in 1..=count {
        has_created_the_tournament(world, organiser.clone(), format!("{name} {each}")).await;
    }
}

// Of the tournament looked at, added in one change, since nothing here turns on how they came.
/// Adds `count` players called `name` and a number to the tournament looked at.
///
/// # Panics
///
/// Where adding a player is refused, as it is where the tournament already has a player of that
/// name; or where the tournament cannot be read back or kept, or it has no manager. Otherwise never
/// in practice: only where `Tournament::add_player` does, and it says why it does not.
#[given(expr = "{int} players are called {string} followed by a number")]
async fn so_many_players(world: &mut Accounts, count: usize, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            for each in 1..=count {
                let name = format!("{name} {each}");
                let details = TournamentPlayerDetails {
                    name: &name,
                    representing: None,
                    handicap: None,
                    flag: None,
                    world_ranking_name: None,
                    world_ranking_player_id: None,
                };
                tournament
                    .add_player(TournamentPlayerId::mint(), &details, by, at)
                    .expect("added");
            }
        })
        .await;
}

// Of the tournament looked at, each the best of 1 and played once, added in one change.
/// Adds `count` blocks called `name` and a number to the tournament looked at.
///
/// # Panics
///
/// Where `name` and a number is not a competition's name, or adding a block is refused, as it is
/// where the tournament already has a competition of that name; or where the tournament cannot be
/// read back or kept, or it has no manager. Otherwise never in practice: only where
/// `CompetitionName::new` or `Tournament::add_block` does, and each says why it does not.
#[given(expr = "{int} blocks are called {string} followed by a number")]
async fn so_many_blocks(world: &mut Accounts, count: usize, name: String) {
    world
        .change_the_tournament(|tournament, by, at| {
            for each in 1..=count {
                tournament
                    .add_block(
                        &CompetitionId::mint(),
                        &CompetitionName::new(&format!("{name} {each}")).expect("a name"),
                        BestOf::new(1.0).expect("a best-of"),
                        Rounds::new(1.0).expect("rounds"),
                        None,
                        Some(TieBreak::from_str("who-beat-who").expect("a tie-break")),
                        by,
                        at,
                    )
                    .expect("added");
            }
        })
        .await;
}

// Searching ---------------------------------------------------------------------------------------

/// Searches the website the request came to for `text`, with nobody signed in.
///
/// # Panics
///
/// Where no part of the application has been stood up, or a behaviour or the handler panics on the
/// query, as `Mediator::query` says.
#[when(expr = "the website is searched for {string}")]
async fn searched_for(world: &mut Accounts, text: String) {
    let outcome = world
        .mediator()
        .query(Search {
            website: world.website_asked_from(),
            text,
        })
        .await;
    world.tournaments.search_found = world.answered_or_refused(outcome);
}

// What was found ----------------------------------------------------------------------------------

/// Checks the search found the tournament `name`.
///
/// # Panics
///
/// Where no tournament called `name` was found, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is found")]
fn tournament_is_found(world: &mut Accounts, name: String) {
    world.tournament_found(&name);
}

/// Checks the search did not find the tournament `name`.
///
/// # Panics
///
/// Where it did, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is not found")]
fn tournament_is_not_found(world: &mut Accounts, name: String) {
    let names = world.names_found_of_kind("tournament");
    assert!(
        !names.contains(&name.as_str()),
        "{name} is found: {names:?}"
    );
}

/// Checks the day the tournament `name` the search found starts on.
///
/// # Panics
///
/// Where it starts on another day; or where no tournament called `name` was found, or the search
/// was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is found starting on {string}")]
fn tournament_found_starting_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.tournament_found(&name).tournament.starts, day);
}

/// Checks the day the tournament `name` the search found finishes on.
///
/// # Panics
///
/// Where it finishes on another day; or where no tournament called `name` was found, or the search
/// was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is found finishing on {string}")]
fn tournament_found_finishing_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.tournament_found(&name).tournament.finishes, day);
}

/// Checks the country of the tournament `name` the search found.
///
/// # Panics
///
/// Where it is in another; or where no tournament called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is found in the country {string}")]
fn tournament_found_in_the_country(world: &mut Accounts, name: String, country: String) {
    assert_eq!(world.tournament_found(&name).tournament.country, country);
}

/// Checks the sport of the tournament `name` the search found.
///
/// # Panics
///
/// Where it is for another; or where no tournament called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament {string} is found for the sport {string}")]
fn tournament_found_for_the_sport(world: &mut Accounts, name: String, sport: String) {
    assert_eq!(world.tournament_found(&name).tournament.sport, sport);
}

/// Checks whether the tournament `name` the search found is national, or international.
///
/// # Panics
///
/// Where it is not as the step says; or where no tournament called `name` was found, or the search
/// was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament "(.*)" is (not )?found as (national|international)$"#)]
fn tournament_found_as(world: &mut Accounts, name: String, not: String, which: String) {
    let found = world.tournament_found(&name);
    let is = if which == "national" {
        found.national
    } else {
        found.international
    };
    assert_eq!(is, not.is_empty(), "{found:?}");
}

/// Checks the search found the player `name`.
///
/// # Panics
///
/// Where no player called `name` was found, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is found")]
fn player_is_found(world: &mut Accounts, name: String) {
    world.player_found(&name);
}

/// Checks the search did not find the player `name`.
///
/// # Panics
///
/// Where it did, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is not found")]
fn player_is_not_found(world: &mut Accounts, name: String) {
    let names = world.names_found_of_kind("player");
    assert!(
        !names.contains(&name.as_str()),
        "{name} is found: {names:?}"
    );
}

/// Checks the address of the player `name` the search found.
///
/// # Panics
///
/// Where it is found at another; or where no player called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} is found at the address {string}")]
fn player_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.player_found(&name).address, address);
}

/// Checks the search found the competition `name`.
///
/// # Panics
///
/// Where no competition called `name` was found, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found")]
fn competition_is_found(world: &mut Accounts, name: String) {
    world.competition_found(&name);
}

/// Checks the search did not find the competition `name`.
///
/// # Panics
///
/// Where it did, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is not found")]
fn competition_is_not_found(world: &mut Accounts, name: String) {
    let names = world.names_found_of_kind("competition");
    assert!(
        !names.contains(&name.as_str()),
        "{name} is found: {names:?}"
    );
}

/// Checks the tournament of the competition `name` the search found.
///
/// # Panics
///
/// Where it is in another; or where no competition called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found in the tournament {string}")]
fn competition_found_in(world: &mut Accounts, name: String, tournament: String) {
    assert_eq!(world.competition_found(&name).tournament.name, tournament);
}

/// Checks the address of the competition `name` the search found.
///
/// # Panics
///
/// Where it is found at another; or where no competition called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found at the address {string}")]
fn competition_found_at(world: &mut Accounts, name: String, address: String) {
    assert_eq!(world.competition_found(&name).address, address);
}

/// Checks the day the tournament of the competition `name` the search found starts on.
///
/// # Panics
///
/// Where it starts on another day; or where no competition called `name` was found, or the search
/// was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found in a tournament starting on {string}")]
fn competition_found_starting_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.competition_found(&name).tournament.starts, day);
}

/// Checks the day the tournament of the competition `name` the search found finishes on.
///
/// # Panics
///
/// Where it finishes on another day; or where no competition called `name` was found, or the search
/// was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found in a tournament finishing on {string}")]
fn competition_found_finishing_on(world: &mut Accounts, name: String, day: String) {
    assert_eq!(world.competition_found(&name).tournament.finishes, day);
}

/// Checks the country of the tournament of the competition `name` the search found.
///
/// # Panics
///
/// Where it is in another; or where no competition called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found in a tournament in the country {string}")]
fn competition_found_in_the_country(world: &mut Accounts, name: String, country: String) {
    assert_eq!(world.competition_found(&name).tournament.country, country);
}

/// Checks the sport of the tournament of the competition `name` the search found.
///
/// # Panics
///
/// Where it is for another; or where no competition called `name` was found, or the search was
/// refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition {string} is found in a tournament for the sport {string}")]
fn competition_found_for_the_sport(world: &mut Accounts, name: String, sport: String) {
    assert_eq!(world.competition_found(&name).tournament.sport, sport);
}

/// Checks how many of `kind` the search found.
///
/// # Panics
///
/// Where another number were found, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the search found (\d+) (tournament|player|competition)s?$")]
fn found_so_many(world: &mut Accounts, count: usize, kind: String) {
    let names = world.names_found_of_kind(&kind);
    assert_eq!(names.len(), count, "{names:?}");
}

/// Checks what the search found of `kind` in the place `place`.
///
/// # Panics
///
/// Where another, or nothing, was found there; or where the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (first|second|third|fourth) (tournament|player|competition) the search found is "(.*)"$"#
)]
fn the_place_found_is(world: &mut Accounts, place: String, kind: String, name: String) {
    let at = match place.as_str() {
        "first" => 0,
        "second" => 1,
        "third" => 2,
        _ => 3,
    };
    let names = world.names_found_of_kind(&kind);
    assert_eq!(names.get(at).copied(), Some(name.as_str()), "{names:?}");
}

/// Checks whether the search said there are more of `kind` than it answered with.
///
/// # Panics
///
/// Where it did not say as the step says, or the search was refused or none was sent.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r"^the search (said|did not say) there are more (tournaments|players|competitions)$"
)]
fn said_there_are_more(world: &mut Accounts, said: String, kind: String) {
    let found = world.the_search_found();
    let more = match kind.as_str() {
        "tournaments" => found.more_tournaments,
        "players" => found.more_players,
        _ => found.more_competitions,
    };
    assert_eq!(more, said == "said");
}
