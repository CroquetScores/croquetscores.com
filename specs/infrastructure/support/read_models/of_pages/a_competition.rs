//! The steps of what the public pages of a tournament are told of it, in
//! `support/read_models/of_pages.rs`: a competition as its own page asks for it.

use crate::held_tournaments::{HeldTournaments, Lookup};
use croquetscores_application::operations::tournaments::public_pages::tournament_pages::{
    CompetitionOfPage, PlayerOfPage, TournamentPages as _,
};
use croquetscores_domain::events::Maybe;
use croquetscores_domain::tournaments::tournament::CompetitionRulesSaid;
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use cucumber::{given, then, when};
use std::sync::Arc;

impl HeldTournaments {
    /// A block whose matches are each the best of `best_of`, played in `rounds` rounds as `rules`
    /// say. Not the block the steps of a competition's games make, which is always the best of 1 in
    /// one round: what these scenarios are about is what a block says it is played as.
    ///
    /// # Panics
    ///
    /// Where `name` is not a competition's name, `best_of` not a best of or `rounds` not a number
    /// of rounds, or as `HeldTournaments::done_to` does: no tournament called `tournament` was
    /// created, it refuses the block, or what it records cannot be projected. Otherwise never in
    /// practice: only where `CompetitionName::new` or `Tournament::add_block` does, and each says
    /// why it does not.
    async fn block_made_as(
        &mut self,
        name: &str,
        tournament: &str,
        (best_of, rounds): (f64, f64),
        rules: Option<&CompetitionRulesSaid>,
    ) {
        let id = self.competition_remembered(name, tournament);
        self.done_to(tournament, |each, by, at| {
            each.add_block(
                &id,
                &CompetitionName::new(name).expect("a name"),
                BestOf::new(best_of).expect("a best of"),
                Rounds::new(rounds).expect("rounds"),
                rules,
                None,
                by,
                at,
            )
        })
        .await;
    }

    /// The competition found for its page.
    ///
    /// # Panics
    ///
    /// Where no competition was asked for, or none was found.
    fn the_competition_found(&self) -> &CompetitionOfPage {
        self.of_pages
            .competition
            .expect_found("No competition was asked for.", "No competition was found.")
    }

    /// The players read for a page.
    ///
    /// # Panics
    ///
    /// Where no players were asked for, or reading them failed.
    pub(super) fn the_players_of_the_page(&self) -> &[PlayerOfPage] {
        self.of_pages
            .players
            .as_ref()
            .expect("No players were asked for.")
            .as_deref()
            .unwrap_or_else(|failure| panic!("The players were not read: {failure}"))
    }

    /// The player called `name`, among the players read for a page.
    ///
    /// # Panics
    ///
    /// Where no player called `name` was read, or as `HeldTournaments::the_players_of_the_page`
    /// does.
    pub(super) fn the_player_of_the_page(&self, name: &str) -> &PlayerOfPage {
        self.the_players_of_the_page()
            .iter()
            .find(|each| each.name == name)
            .unwrap_or_else(|| panic!("{name} was not read."))
    }
}

/// Makes a block named `name` in `tournament`, played in `rounds` rounds.
///
/// # Panics
///
/// As `HeldTournaments::block_made_as` does: where `name` is not a competition's name, where no
/// tournament called `tournament` was created, where it refuses the block, or where what it records
/// cannot be projected.
#[given(expr = "a block named {string} played in {int} rounds is made in {string}")]
async fn block_made_in_rounds(
    world: &mut HeldTournaments,
    name: String,
    rounds: u32,
    tournament: String,
) {
    world
        .block_made_as(&name, &tournament, (1.0, f64::from(rounds)), None)
        .await;
}

/// Makes a block named `name` in `tournament`, played as the best of `best_of`.
///
/// # Panics
///
/// As `HeldTournaments::block_made_as` does: where `name` is not a competition's name, where no
/// tournament called `tournament` was created, where it refuses the block, or where what it records
/// cannot be projected.
#[given(expr = "a block named {string} played as the best of {int} is made in {string}")]
async fn block_made_best_of(
    world: &mut HeldTournaments,
    name: String,
    best_of: u32,
    tournament: String,
) {
    world
        .block_made_as(&name, &tournament, (f64::from(best_of), 1.0), None)
        .await;
}

/// Makes a block named `name` in `tournament`, played to `hoops` hoops.
///
/// # Panics
///
/// As `HeldTournaments::block_made_as` does: where `name` is not a competition's name, where no
/// tournament called `tournament` was created, where it refuses the block, or where what it records
/// cannot be projected.
#[given(expr = "a block named {string} played to {int} hoops is made in {string}")]
async fn block_made_to_hoops(
    world: &mut HeldTournaments,
    name: String,
    hoops: u32,
    tournament: String,
) {
    let rules = CompetitionRulesSaid {
        maximum_hoops: Maybe::Value(f64::from(hoops)),
        ..CompetitionRulesSaid::default()
    };
    world
        .block_made_as(&name, &tournament, (1.0, 1.0), Some(&rules))
        .await;
}

/// Reads back the competition found at `slug` in the tournament `name`, as its page asks for it.
///
/// # Panics
///
/// Where no tournament called `name` was created, the scenario's database cannot be made or
/// reached, or the reading fails.
#[when(expr = "the competition {string} of {string} is read back")]
async fn competition_read_back(world: &mut HeldTournaments, slug: String, name: String) {
    let id = world.the_id_of(&name);
    let standing = world.standing().await;
    let pages = Arc::clone(&standing.pages);
    let found = standing
        .unit_of_work
        .in_transaction(|| async { pages.competition(&id, &slug).await })
        .await
        .expect("read back");
    world.of_pages.competition = found.into();
}

/// Checks no competition was found for the page.
///
/// # Panics
///
/// Where no competition was asked for, or one was found.
#[then(expr = "no competition is found for the page")]
fn no_competition_found(world: &mut HeldTournaments) {
    assert_eq!(world.of_pages.competition, Lookup::NothingFound);
}

/// Checks the competition found is called `name`.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it is called anything else.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the competition found is called {string}")]
fn competition_found_called(world: &mut HeldTournaments, name: String) {
    assert_eq!(world.the_competition_found().name, name);
}

/// Checks the competition found is of the kind `kind`.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it is of another kind.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the competition found is an? (block|test)$")]
fn competition_found_is(world: &mut HeldTournaments, kind: String) {
    assert_eq!(world.the_competition_found().kind, kind);
}

/// Checks the competition found is played as the best of `games`.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it is played as the best of
/// another number, or has no best-of.
#[then(expr = "the competition found is played as the best of {int}")]
fn competition_found_best_of(world: &mut HeldTournaments, games: u32) {
    assert_eq!(world.the_competition_found().best_of, Some(games));
}

/// Checks the competition found has no best-of of its own.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it has one.
#[then(expr = "the competition found has no best-of of its own")]
fn competition_found_no_best_of(world: &mut HeldTournaments) {
    assert_eq!(world.the_competition_found().best_of, None);
}

/// Checks the competition found is played in `rounds` rounds.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it is played in another number
/// of rounds, or says none.
#[then(expr = "the competition found is played in {int} rounds")]
fn competition_found_rounds(world: &mut HeldTournaments, rounds: u32) {
    assert_eq!(world.the_competition_found().rounds, Some(rounds));
}

/// Checks the competition found is played to `hoops` hoops.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it is played to another number
/// of hoops, or does not say.
#[then(expr = "the competition found is played to {int} hoops")]
fn competition_found_hoops(world: &mut HeldTournaments, hoops: u32) {
    assert_eq!(
        world.the_competition_found().maximum_hoops,
        Some(Some(hoops))
    );
}

// Never said, which leaves it to the tournament's sport, and not said to have no most.
/// Checks the competition found does not say its most hoops.
///
/// # Panics
///
/// Where no competition was asked for, or none was found, or where it says them.
#[then(expr = "the competition found does not say its most hoops")]
fn competition_found_says_no_hoops(world: &mut HeldTournaments) {
    assert_eq!(world.the_competition_found().maximum_hoops, None);
}
