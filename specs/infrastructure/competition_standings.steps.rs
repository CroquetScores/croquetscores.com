//! The steps of `competition_standings.feature`, carried out against the read models over Postgres
//! that the standings are worked out of and the one that reads them, with the world of the
//! tournaments read models, in `infrastructure/support/held_tournaments.rs`. What a competition's
//! players and games are, and what is done to them, is said in the words the games' read model
//! shares, in `infrastructure/support/kept_games.rs`. What is here is what a block is played as,
//! what a player carries forward, and what is read back of the standings. Not a harness of cargo's:
//! cucumber reads the feature and calls them, and there are no tests besides (AI.md section 1).
#[path = "support/database.rs"]
#[allow(dead_code)]
mod database;
#[path = "support/held_tournaments.rs"]
mod held_tournaments;
#[path = "support/kept_games.rs"]
mod kept_games;

use croquetscores_application::operations::tournaments::competition_standings::{
    CompetitionStandings as _, StandingRead, StandingsKept,
};
use croquetscores_domain::tournaments::competition::value_objects::carry_forward::CarryForwardCounts;
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_infrastructure::competition_standings::CompetitionStandings;
use cucumber::{World, given, then, when};
use held_tournaments::{HeldTournaments, quoted};

// The standings are worked out of what two read models keep: a competition's players and games,
// and what its tournament says it is played as. So both are kept in step with every append.
/// Keeps the read models the standings are worked out of in step with every append, and stands them
/// up.
///
/// # Panics
///
/// Where the database cannot be reached, or the template it is copied from cannot be made, as
/// `HeldTournaments::standing` says.
#[given(expr = "the competition standings read model")]
async fn the_read_model(world: &mut HeldTournaments) {
    world.keeping_contents = true;
    world.games.keeping = true;
    world.standing().await;
}

/// A Swiss whose matches are each the best of 1.
///
/// # Panics
///
/// Where no tournament called `tournament` was created, it refuses the Swiss, or the read models do
/// not take what it records, as `HeldTournaments::done_to` says. Otherwise never in practice: only
/// where `CompetitionName::new` or `Tournament::add_swiss` does, and each says why it does not.
#[given(expr = "a Swiss named {string} is made in {string}")]
async fn swiss_made(world: &mut HeldTournaments, name: String, tournament: String) {
    let id = world.competition_remembered(&name, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            let called = CompetitionName::new(&name).expect("a name");
            let one = BestOf::new(1.0).expect("a best of");
            each.add_swiss(&id, &called, one, None, by, at)
        })
        .await;
}

// Said to have games, though it may have none: a block with games is refused a change to what its
// matches are the best of, which is not changed here.
/// Changes the tie break of the block `competition` of `tournament` to who beat who, leaving the
/// rest of it as it is.
///
/// # Panics
///
/// Where no competition called `competition` was added to `tournament`, the tournament refuses the
/// change, or the read models do not take what it records. Otherwise never in practice: only where
/// `CompetitionName::new` or `Tournament::update_block` does, and each says why it does not.
#[given(expr = "the tie break of {string} of {string} is changed to who beat who")]
async fn tie_break_changed(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    world
        .done_to(&tournament, |each, by, at| {
            each.update_block(
                &id,
                &CompetitionName::new(&competition).expect("a name"),
                BestOf::new(1.0).expect("a best of"),
                Rounds::new(1.0).expect("rounds"),
                true,
                None,
                Some(TieBreak::WHO_BEAT_WHO),
                by,
                at,
            )
        })
        .await;
}

/// Has the player `player` in `competition` of `tournament` carry forward `wins` match wins.
///
/// # Panics
///
/// Where `player` was not entered in `competition` of `tournament`, either cannot be read from what
/// it recorded, the competition refuses the change, or the read models do not take what it records.
/// Otherwise never in practice: only where `Competition::change_carry_forward` does, and it says
/// why it does not.
#[given(expr = "the player {string} in {string} of {string} carries forward {int} match wins")]
async fn carries_forward(
    world: &mut HeldTournaments,
    player: String,
    competition: String,
    tournament: String,
    wins: u32,
) {
    let id = world.the_entry(&player, &competition, &tournament);
    world
        .done_to_competition(&competition, &tournament, |each, with| {
            let counts = CarryForwardCounts {
                match_wins: Some(f64::from(wins)),
                ..CarryForwardCounts::default()
            };
            each.change_carry_forward(&id, counts, with.told, with.by, with.at)
        })
        .await;
}

// As the read models are while the tournaments' is being made again, which no event of the
// scenario's can make.
/// Forgets what kind of competition `competition` of `tournament` is, in the read model of
/// competitions.
///
/// # Panics
///
/// Where no competition called `competition` was added to `tournament`, or the database cannot be
/// reached or does not take the change.
#[given(expr = "what {string} of {string} is, is no longer kept")]
async fn kind_not_kept(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let standing = world.standing().await;
    sqlx::query("update competitions set kind = null where competition_id = $1")
        .bind(id.value())
        .execute(&standing.database.pool())
        .await
        .expect("lost");
}

/// Reads back the standings of `competition` of `tournament`, as the site would.
///
/// # Panics
///
/// Where no competition called `competition` was added to `tournament`, or the database cannot be
/// reached or the read model refuses the reading.
#[when(expr = "the standings of {string} of {string} are read back")]
async fn read_back(world: &mut HeldTournaments, competition: String, tournament: String) {
    let id = world.the_competition_id(&competition, &tournament);
    let standing = world.standing().await;
    let standings = CompetitionStandings::new(std::sync::Arc::clone(&standing.unit_of_work));
    let kept = standing
        .unit_of_work
        .in_transaction(|| async { standings.standings_kept(id.value()).await })
        .await
        .expect("read back");
    world.games.standings = Some(kept);
}

/// The standings that were read back.
///
/// # Panics
///
/// Where the standings have not been read back yet.
fn kept(world: &HeldTournaments) -> &StandingsKept {
    world
        .games
        .standings
        .as_ref()
        .expect("Nothing was read back.")
}

/// The line of the standings read back that is `player`'s.
///
/// # Panics
///
/// Where the standings have not been read back yet, or hold no line for `player`.
fn line_of<'a>(world: &'a HeldTournaments, player: &str) -> &'a StandingRead {
    kept(world)
        .standings
        .iter()
        .find(|each| world.name_of(&each.entry_id) == player)
        .unwrap_or_else(|| panic!("{player} has no standing kept."))
}

/// Checks the standings kept name the players `said` names, in its order.
///
/// # Panics
///
/// Where the standings have not been read back, or name other players or the same in another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r"^the standings kept are (.+)$")]
fn the_standings_kept_are(world: &mut HeldTournaments, said: String) {
    let names: Vec<String> = kept(world)
        .standings
        .iter()
        .map(|each| world.name_of(&each.entry_id))
        .collect();
    assert_eq!(names, quoted(&said));
}

/// Checks the standings read back have no lines.
///
/// # Panics
///
/// Where the standings have not been read back, or have a line.
#[then(expr = "no standings are kept")]
fn no_standings_are_kept(world: &mut HeldTournaments) {
    assert_eq!(kept(world).standings, Vec::new());
}

/// Checks the player `player` has no place.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its place is kept.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} has no place")]
fn has_no_place(world: &mut HeldTournaments, player: String) {
    assert_eq!(line_of(world, &player).place, None);
}

/// Checks the player `player` has the place `place`.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its place is another
/// or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the player {string} has the place {int}")]
fn has_the_place(world: &mut HeldTournaments, player: String, place: i64) {
    assert_eq!(line_of(world, &player).place, Some(place));
}

/// Checks the place of `player` is kept as shared, or not shared where the step says not.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its place is shared
/// where it should not be, or not where it should.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the place of "([^"]*)" is kept as (not )?shared$"#)]
fn place_kept_as_shared(world: &mut HeldTournaments, player: String, not: String) {
    assert_eq!(line_of(world, &player).shared, not.is_empty());
}

/// Checks the player `player` has won `count` matches.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its count of wins is
/// another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has won (\d+) match(?:es)?$"#)]
fn has_won_matches(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).won, count);
}

/// Checks the player `player` has lost `count` matches.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its count of losses
/// is another or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has lost (\d+) match(?:es)?$"#)]
fn has_lost_matches(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).lost, Some(count));
}

/// Checks the player `player` has won `count` games.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its count of games
/// won is another or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has won (\d+) games?$"#)]
fn has_won_games(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).games_won, Some(count));
}

// A Swiss keeps the games each has won where a block keeps its matches won.
/// Checks the player `player` of a Swiss has won `count` games, which a Swiss keeps as its wins.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its count of wins is
/// another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has won (\d+) games? in the Swiss$"#)]
fn has_won_games_in_the_swiss(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).won, count);
}

/// Checks the player `player` has played `count` games.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its count of games
/// played is another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has played (\d+) games?$"#)]
fn has_played_games(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).played, count);
}

/// Checks the player `player` has the net games `count`.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its net games are
/// another or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has the net games (-?\d+)$"#)]
fn has_the_net_games(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).net_games, Some(count));
}

/// Checks the player `player` has the net hoops `count`.
///
/// # Panics
///
/// Where the standings have not been read back, hold no line for `player`, or its net hoops are
/// another.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" has the net hoops (-?\d+)$"#)]
fn has_the_net_hoops(world: &mut HeldTournaments, player: String, count: i64) {
    assert_eq!(line_of(world, &player).net_hoops, count);
}

/// Checks nobody is level on the matches they have won.
///
/// # Panics
///
/// Where the standings have not been read back, or somebody is level.
#[then(expr = "nobody is level on the matches they have won")]
fn nobody_is_level(world: &mut HeldTournaments) {
    assert!(!kept(world).level_on_matches_won);
}

/// Checks somebody is level on the matches they have won.
///
/// # Panics
///
/// Where the standings have not been read back, or nobody is level.
#[then(expr = "somebody is level on the matches they have won")]
fn somebody_is_level(world: &mut HeldTournaments) {
    assert!(kept(world).level_on_matches_won);
}

#[tokio::main]
async fn main() {
    // Run to the end and say what happened, and fail when a step has no definition, since a
    // scenario that quietly did nothing would read as one that passed. Four at a time, each in its
    // own database, as making and dropping them is mostly waiting on the disk. A database is
    // dropped once its scenario is over, whether it passed or not.
    let writer = HeldTournaments::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(4)
        .after(|_, _, _, _, world| {
            Box::pin(async move {
                if let Some(database) = world
                    .and_then(|world| world.standing.take())
                    .map(|standing| standing.database)
                {
                    database.discard().await;
                }
            })
        })
        .run(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../specs/rust/infrastructure/competition_standings.feature"
        ))
        .await;
    database::finish().await;
    if cucumber::writer::Stats::execution_has_failed(&writer) {
        std::process::exit(1);
    }
}
