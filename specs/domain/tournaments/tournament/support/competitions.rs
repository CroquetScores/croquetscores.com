//! The steps of the tournament's features about its blocks, knockouts and Swisses: what a
//! competition is to be added as and what an update of one says, what happened to the stream's
//! competitions, what is asked of a competition, and what the competitions are and what the
//! tournament recorded of them, a test's being added or updated among them.

// The steps of each part of what is said, kept apart so that each can be read alone.
#[path = "competitions/asked.rs"]
mod asked;
#[path = "competitions/happened.rs"]
mod happened;
#[path = "competitions/recorded.rs"]
mod recorded;
#[path = "competitions/update_says.rs"]
mod update_says;

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{Event, Maybe};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{CompetitionRulesSaid, Tournament};
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use cucumber::{given, then};

use super::{
    CompetitionSaid, Tournaments, best_of_of, code_of, competition_id, competition_named,
    direction_of, first_recorded_is, played_of, position_of,
};

/// `name` as a competition name, or the code of the rule it breaks.
///
/// # Panics
///
/// Never in practice, as `CompetitionName::new` says.
fn name_of(name: &str) -> Result<CompetitionName, String> {
    CompetitionName::new(name).map_err(code_of)
}

/// The draw a scenario gave, or `otherwise` when it gave none. A draw given its places and not its
/// rounds has every round the best of 1.
fn draw_of(
    said: &CompetitionSaid,
    otherwise: Option<KnockoutDraw>,
) -> Result<KnockoutDraw, String> {
    let Some(places) = said.draw_places else {
        return Ok(otherwise
            .unwrap_or_else(|| KnockoutDraw::new(4.0, &[1.0, 1.0]).expect("the usual draw")));
    };
    let rounds: Vec<f64> = if said.draw_rounds.is_empty() {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the rounds a draw's places need are at least 1 and few, so they fit"
        )]
        (0..places.log2() as usize).map(|_| 1.0).collect()
    } else {
        said.draw_rounds
            .iter()
            .map(|each| each.unwrap_or(f64::NAN))
            .collect()
    };
    KnockoutDraw::new(places, &rounds).map_err(code_of)
}

fn rules_said(said: &mut CompetitionSaid) -> &mut CompetitionRulesSaid {
    said.rules.get_or_insert_with(CompetitionRulesSaid::default)
}

/// `written` read as a number of hoops.
///
/// # Panics
///
/// Where `written` is not a number.
fn hoops(written: &str) -> f64 {
    written.parse().expect("a number of hoops")
}

/// The block, knockout or Swiss the scenario has said a competition is to be, added as the
/// tournament would add it, for what the stream holds already or for what is asked.
///
/// # Panics
///
/// Where the id the scenario said the competition is to have is not a competition id, or the domain
/// panics on adding it, which `Tournament::add_block` says never happens in practice.
fn add_competition(
    kind: &str,
    name: &str,
    tournament: &mut Tournament,
    by: &Asker,
    at: ReadOnlyDate,
    said: &CompetitionSaid,
) -> Result<(), String> {
    let id = said
        .id
        .as_deref()
        .map_or_else(CompetitionId::mint, competition_id);
    let name = name_of(name)?;
    let rules = said.rules.as_ref();
    match kind {
        "block" => {
            let tie_break = said
                .tie_break
                .as_deref()
                .map(|code| TieBreak::from_str(code).map_err(code_of))
                .transpose()?;
            tournament.add_block(
                &id,
                &name,
                best_of_of(said.best_of.unwrap_or(1.0))?,
                Rounds::new(said.rounds.unwrap_or(1.0)).map_err(code_of)?,
                rules,
                tie_break,
                by,
                at,
            )
        }
        "knockout" => tournament.add_knockout(&id, &name, &draw_of(said, None)?, rules, by, at),
        _ => tournament.add_swiss(
            &id,
            &name,
            best_of_of(said.best_of.unwrap_or(1.0))?,
            rules,
            by,
            at,
        ),
    }
    .map_err(code_of)
}

#[given(expr = "the competition id {string}")]
fn the_competition_id(world: &mut Tournaments, id: String) {
    world.competition.id = Some(id);
}

#[given(regex = r"^the (?:block|Swiss) is to be the best of (\d+)$")]
fn the_competition_is_to_be_the_best_of(world: &mut Tournaments, games: f64) {
    world.competition.best_of = Some(games);
}

#[given(expr = "the block is to go by the tie break {string}")]
fn the_block_is_to_go_by_the_tie_break(world: &mut Tournaments, code: String) {
    world.competition.tie_break = Some(code);
}

#[given(expr = "the block is to be played in {int} rounds")]
fn the_block_is_to_be_played_in_rounds(world: &mut Tournaments, rounds: f64) {
    world.competition.rounds = Some(rounds);
}

#[given(expr = "the knockout is to have a draw of {int} places")]
fn the_knockout_is_to_have_a_draw_of_places(world: &mut Tournaments, places: f64) {
    world.competition.draw_places = Some(places);
}

#[given(expr = "the update gives the knockout a draw of {int} places")]
fn the_update_gives_the_knockout_a_draw_of_places(world: &mut Tournaments, places: f64) {
    world.competition_update.draw_places = Some(places);
}

/// Has the round `ordinal` of the draw `said` gives be the best of `games`, making room for it in
/// the draw's rounds.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
fn set_round(said: &mut CompetitionSaid, ordinal: &str, games: f64) {
    let at = position_of(ordinal);
    if said.draw_rounds.len() <= at {
        said.draw_rounds.resize(at + 1, None);
    }
    said.draw_rounds[at] = Some(games);
}

/// Has the `ordinal` round of the knockout's draw be the best of `games`, in the knockout to be
/// added and in what an update says.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "its {word} round is to be the best of {int}")]
fn its_round_is_to_be_the_best_of(world: &mut Tournaments, ordinal: String, games: f64) {
    // Said of the draw the scenario is giving a knockout, adding or updating it.
    set_round(&mut world.competition, &ordinal, games);
    set_round(&mut world.competition_update, &ordinal, games);
}

#[given("the competition is to be played under handicap")]
fn the_competition_is_to_be_played_under_handicap(world: &mut Tournaments) {
    rules_said(&mut world.competition).handicap = Some(true);
}

#[given("the competition is to allow drawn results")]
fn the_competition_is_to_allow_drawn_results(world: &mut Tournaments) {
    rules_said(&mut world.competition).draws_allowed = Some(true);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the competition is said (not )?to count towards the world rankings$")]
fn the_competition_is_said_to_count_towards_the_world_rankings(
    world: &mut Tournaments,
    not: String,
) {
    rules_said(&mut world.competition).world_rankings = Some(not.is_empty());
}

#[given("the competition is said to be Advantage")]
fn the_competition_is_said_to_be_advantage(world: &mut Tournaments) {
    rules_said(&mut world.competition).advantage = Some(true);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the competition is said to have a maximum of (-?\d+(?:\.\d+)?) hoops$")]
fn the_competition_is_said_to_have_a_maximum_of_hoops(world: &mut Tournaments, most: String) {
    rules_said(&mut world.competition).maximum_hoops = Maybe::Value(hoops(&most));
}

#[given("the competition is said to have no maximum number of hoops")]
fn the_competition_is_said_to_have_no_maximum_number_of_hoops(world: &mut Tournaments) {
    rules_said(&mut world.competition).maximum_hoops = Maybe::Null;
}

#[given("nothing is said of how the competition is played and counted")]
fn nothing_is_said_of_how_the_competition_is_played_and_counted(world: &mut Tournaments) {
    world.competition.rules = None;
}

/// Steps that each check the first thing the tournament recorded is an event of the kind it names.
macro_rules! first_recorded {
    ($($text:literal => $function:ident, $kind:ident;)+) => {$(
        /// That the first thing the tournament recorded is an event of the kind the step names.
        ///
        /// # Panics
        ///
        /// Where the scenario has no tournament, or the first thing it recorded is not an event of
        /// that kind, or it recorded nothing.
        #[then($text)]
        fn $function(world: &mut Tournaments) {
            first_recorded_is(world, |event| matches!(event, Event::$kind(_)));
        }
    )+};
}

first_recorded! {
    "the first thing it recorded is a block being added" => the_first_thing_it_recorded_is_block_added, BlockAdded;
    "the first thing it recorded is a block being updated" => the_first_thing_it_recorded_is_block_updated, BlockUpdated;
    "the first thing it recorded is a knockout being added" => the_first_thing_it_recorded_is_knockout_added, KnockoutAdded;
    "the first thing it recorded is a knockout being updated" => the_first_thing_it_recorded_is_knockout_updated, KnockoutUpdated;
    "the first thing it recorded is a Swiss being added" => the_first_thing_it_recorded_is_swiss_added, SwissAdded;
    "the first thing it recorded is a Swiss being updated" => the_first_thing_it_recorded_is_swiss_updated, SwissUpdated;
    "the first thing it recorded is a competition being archived" => the_first_thing_it_recorded_is_competition_archived, CompetitionArchived;
    "the first thing it recorded is a competition being restored" => the_first_thing_it_recorded_is_competition_restored, CompetitionRestored;
    "the first thing it recorded is a competition being moved" => the_first_thing_it_recorded_is_competition_moved, CompetitionMoved;
    "the first thing it recorded is the competitions being spaced out" => the_first_thing_it_recorded_is_competitions_spaced_out, CompetitionsSpacedOut;
    "the first thing it recorded is a test being added" => the_first_thing_it_recorded_is_test_added, TestAdded;
    "the first thing it recorded is a test being updated" => the_first_thing_it_recorded_is_test_updated, TestUpdated;
    "the first thing it recorded is a competition being made a block" => the_first_thing_it_recorded_is_competition_made_block, CompetitionMadeBlock;
    "the first thing it recorded is a competition being made a knockout" => the_first_thing_it_recorded_is_competition_made_knockout, CompetitionMadeKnockout;
    "the first thing it recorded is a competition being made a Swiss" => the_first_thing_it_recorded_is_competition_made_swiss, CompetitionMadeSwiss;
}
