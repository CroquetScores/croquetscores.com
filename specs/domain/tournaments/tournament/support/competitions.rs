//! The steps of the tournament's features about its blocks, knockouts and Swisses: what a
//! competition is to be added as and what an update of one says, what happened to the stream's
//! competitions, what is asked of a competition, and what the competitions are and what the
//! tournament recorded of them, a test's being added or updated among them.

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::events::{
    BlockAdded, CompetitionArchived, CompetitionMoved, CompetitionsSpacedOut, Event, KnockoutAdded,
    Maybe, Number, SwissAdded,
};
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape, KindToMake,
    KnockoutRoundsPlayed, TestPlayed, Tournament,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::knockout_draw::KnockoutDraw;
use croquetscores_domain::tournaments::value_objects::rounds::{Rounds, RoundsCode};
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::validation::ValidationError;
use cucumber::{given, then, when};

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

// What an update says -----------------------------------------------------------------

#[given(expr = "the update calls the competition {string}")]
fn the_update_calls_the_competition(world: &mut Tournaments, name: String) {
    world.competition_update.name = Some(name);
}

#[given(expr = "the update makes the competition the best of {int}")]
fn the_update_makes_the_competition_the_best_of(world: &mut Tournaments, games: f64) {
    world.competition_update.best_of = Some(games);
}

#[given(expr = "the update makes the competition played in {int} rounds")]
fn the_update_makes_the_competition_played_in_rounds(world: &mut Tournaments, rounds: f64) {
    world.competition_update.rounds = Some(rounds);
}

#[given(expr = "the update makes the block go by the tie break {string}")]
fn the_update_makes_the_block_go_by_the_tie_break(world: &mut Tournaments, code: String) {
    world.competition_update.tie_break = Some(code);
}

#[given(regex = r"^the update makes the competition an? (block|knockout|Swiss)$")]
fn the_update_makes_the_competition_a(world: &mut Tournaments, kind: String) {
    world.competition_update.kind = Some(kind);
}

#[given("the update plays the competition under handicap")]
fn the_update_plays_the_competition_under_handicap(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).handicap = Some(true);
}

#[given("the update allows drawn results in the competition")]
fn the_update_allows_drawn_results_in_the_competition(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).draws_allowed = Some(true);
}

#[given("the update says the competition counts towards the world rankings")]
fn the_update_says_the_competition_counts_towards_the_world_rankings(world: &mut Tournaments) {
    rules_said(&mut world.competition_update).world_rankings = Some(true);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the update says the competition is (not )?Advantage$")]
fn the_update_says_the_competition_is_advantage(world: &mut Tournaments, not: String) {
    rules_said(&mut world.competition_update).advantage = Some(not.is_empty());
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r"^the update says the competition has a maximum of (-?\d+(?:\.\d+)?) hoops$")]
fn the_update_says_the_competition_has_a_maximum_of_hoops(world: &mut Tournaments, most: String) {
    rules_said(&mut world.competition_update).maximum_hoops = Maybe::Value(hoops(&most));
}

#[given("the update moves a player who has games")]
fn the_update_moves_a_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = true;
}

#[given("the update moves no player who has games")]
fn the_update_moves_no_player_who_has_games(world: &mut Tournaments) {
    world.update_moves_a_player_with_games = false;
}

#[given(expr = "the knockout {string} has games")]
fn the_knockout_has_games(world: &mut Tournaments, name: String) {
    world.competitions_with_games.insert(name);
}

#[given(expr = "the competition {string} has a game kept")]
fn the_competition_has_a_game_kept(world: &mut Tournaments, name: String) {
    world.competitions_with_games_kept.insert(name);
}

/// Says the knockout `name` has a decided match in its `ordinal` round.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout {string} has a decided match in its {word} round")]
fn the_knockout_has_a_decided_match_in_its_round(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
) {
    world
        .rounds_with_decided_match
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}

/// Says the knockout `name` has a game in its `ordinal` round.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout {string} has a game in its {word} round")]
fn the_knockout_has_a_game_in_its_round(world: &mut Tournaments, name: String, ordinal: String) {
    world
        .rounds_with_games
        .entry(name)
        .or_default()
        .push(position_of(&ordinal) as u64);
}

// What happened to the stream's competitions -----------------------------------------------

/// Adds the block, knockout or Swiss `name` to the stream's tournament, as the scenario said it is
/// to be.
///
/// # Panics
///
/// Where the id said of the competition is not a competition id, or the tournament refuses to add
/// it; or where the scenario has begun no stream that makes a tournament, or has named no account
/// or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the (block|knockout|Swiss) "([^"]*)" was added to it$"#)]
fn the_competition_was_added_to_it(world: &mut Tournaments, kind: String, name: String) {
    let said = std::mem::take(&mut world.competition);
    world.happened(|tournament, by, at| add_competition(&kind, &name, tournament, by, at, &said));
}

/// Adds to the stream's tournament the losers knockout `name`, taking the losers of the `ordinal`
/// round of the knockout `from`.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `from`, `name` is not a
/// competition name, `ordinal` is not "first", "second", "third", "fourth" or "fifth", or the
/// tournament refuses the losers knockout; or where the scenario has begun no stream that makes a
/// tournament, or has named no account or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the losers knockout "([^"]*)" (?:was )?added for the losers of the (\w+) round of "([^"]*)"$"#
)]
fn the_losers_knockout_was_added(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    let source = world.competition_of(&from).reference.id().clone();
    let name = name_of(&name).expect("a name");
    world.happened(|tournament, by, at| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a round's index is at most 4, which a float holds exactly"
        )]
        let round = position_of(&ordinal) as f64;
        tournament
            .add_losers_knockout(&CompetitionId::mint(), &name, &source, round, None, by, at)
            .map_err(code_of)
    });
}

/// Archives the competition `name` in the stream's tournament.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, or refuses to archive
/// it; or where the scenario has begun no stream that makes a tournament, or has named no account
/// or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the competition {string} was archived")]
fn the_competition_was_archived(world: &mut Tournaments, name: String) {
    let id = world.competition_of(&name).reference.id().clone();
    let played = played_of(world, &name);
    world.happened(|tournament, by, at| {
        tournament
            .archive_competition(&id, &played, by, at)
            .map_err(code_of)
    });
}

/// Restores the competition `name` in the stream's tournament.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, or refuses to restore
/// it; or where the scenario has begun no stream that makes a tournament, or has named no account
/// or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the competition {string} was restored")]
fn the_competition_was_restored(world: &mut Tournaments, name: String) {
    let id = world.competition_of(&name).reference.id().clone();
    world.happened(|tournament, by, at| {
        tournament.restore_competition(&id, by, at).map_err(code_of)
    });
}

/// Calls the knockout `name` in the stream's tournament `called`, leaving its draw as it is.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, it is not a knockout,
/// `called` is not a competition name, or the tournament refuses the update; or where the scenario
/// has begun no stream that makes a tournament, or has named no account or moment, as `happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the knockout {string} was updated to be called {string}")]
fn the_knockout_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_of(&name);
    let draw = match &found.shape {
        CompetitionShape::Knockout { draw, .. } => draw.clone(),
        other => panic!("{name} is {other:?}"),
    };
    let called = name_of(&called).expect("a name");
    world.happened(|tournament, by, at| {
        tournament
            .update_knockout(
                found.reference.id(),
                &called,
                &draw,
                false,
                &KnockoutRoundsPlayed::default(),
                false,
                None,
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Calls the Swiss `name` in the stream's tournament `called`, leaving it the best of what it was.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, it is not a Swiss,
/// `called` is not a competition name, or the tournament refuses the update; or where the scenario
/// has begun no stream that makes a tournament, or has named no account or moment, as `happened`
/// says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the Swiss {string} was updated to be called {string}")]
fn the_swiss_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_of(&name);
    let best_of = match &found.shape {
        CompetitionShape::Swiss { best_of } => *best_of,
        other => panic!("{name} is {other:?}"),
    };
    let called = name_of(&called).expect("a name");
    world.happened(|tournament, by, at| {
        tournament
            .update_swiss(found.reference.id(), &called, best_of, false, None, by, at)
            .map_err(code_of)
    });
}

/// Calls the block `name` in the stream's tournament `called`, played in the rounds the scenario's
/// update says where it says any.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, `called` is not a
/// competition name, the rounds the update says cannot be rounds, or the tournament refuses the
/// update; or where the scenario has begun no stream that makes a tournament, or has named no
/// account or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the block {string} was updated to be called {string}")]
fn the_block_was_updated_to_be_called(world: &mut Tournaments, name: String, called: String) {
    let found = world.competition_of(&name);
    let called = name_of(&called).expect("a name");
    let (best_of, rounds) = block_as_updated(world, &found);
    world.happened(|tournament, by, at| {
        tournament
            .update_block(
                found.reference.id(),
                &called,
                best_of,
                rounds,
                false,
                None,
                None,
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Updates the block `name` in the stream's tournament with the rounds and the tie break the
/// scenario's update says, keeping the rest as it is.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, the rounds the update
/// says cannot be rounds, the tie break it says is not a tie break, or the tournament refuses the
/// update; or where the scenario has begun no stream that makes a tournament, or has named no
/// account or moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the block {string} was updated")]
fn the_block_was_updated(world: &mut Tournaments, name: String) {
    let found = world.competition_of(&name);
    let (best_of, rounds) = block_as_updated(world, &found);
    let tie_break = world
        .competition_update
        .tie_break
        .as_deref()
        .map(|code| TieBreak::from_str(code).expect("a tie break"));
    let called = found.reference.name().clone();
    world.happened(|tournament, by, at| {
        tournament
            .update_block(
                found.reference.id(),
                &called,
                best_of,
                rounds,
                false,
                None,
                tie_break,
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// What the block `found` is the best of, as it is, and the rounds the scenario's update says it
/// is played in, or else the rounds it is played in. A competition that is not a block is the best
/// of 1 in 1 round, as a block added with nothing said is.
///
/// # Panics
///
/// Where the rounds the update says cannot be rounds.
fn block_as_updated(world: &Tournaments, found: &CompetitionInTournament) -> (BestOf, Rounds) {
    let best_of = match found.shape {
        CompetitionShape::Block { best_of, .. } => best_of,
        _ => best_of_of(1.0).expect("a best-of"),
    };
    (best_of, rounds_of(world, Some(found)).expect("rounds"))
}

/// Keeps the competition `name` as moved to the order `order`.
///
/// # Panics
///
/// Where the scenario's stream does not make a tournament, as `stream` and `rebuilt` say, or the
/// tournament it makes has no competition called `name`; or where the scenario has named no account
/// or moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the competition {string} was moved to the order {int}")]
fn the_competition_was_moved_to_the_order(world: &mut Tournaments, name: String, order: i64) {
    let id = world.competition_of(&name).reference.id().to_string();
    let (by, at) = world.kept_by();
    world.push_kept(Event::CompetitionMoved(CompetitionMoved {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        order: Number::from(order),
    }));
}

/// Keeps the competitions of the stream's tournament as spaced out.
///
/// # Panics
///
/// Where the scenario's stream does not make a tournament, as `stream` and `rebuilt` say, or the
/// scenario has named no account or moment.
#[given("the competitions were spaced out")]
fn the_competitions_were_spaced_out(world: &mut Tournaments) {
    let tournament = world.rebuilt().expect("a stream that makes a tournament");
    let competition_ids = tournament
        .competitions()
        .iter()
        .map(|competition| competition.reference.id().to_string())
        .collect();
    let (by, at) = world.kept_by();
    world.push_kept(Event::CompetitionsSpacedOut(CompetitionsSpacedOut {
        created_by: by,
        occurred_at: at,
        competition_ids,
    }));
}

/// The event as it was kept before archiving renamed what it archived.
///
/// # Panics
///
/// Where the scenario's stream does not make a tournament, as `stream` and `rebuilt` say, or the
/// tournament it makes has no competition called `name`; or where the scenario has named no account
/// or moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the competition {string} was archived before archiving renamed it")]
fn the_competition_was_archived_before_archiving_renamed_it(world: &mut Tournaments, name: String) {
    let id = world.competition_of(&name).reference.id().to_string();
    let (by, at) = world.kept_by();
    world.push_kept(Event::CompetitionArchived(CompetitionArchived {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        name: None,
        // Past every order the tournament has, as archiving puts it.
        order: Number::from(1_000_000),
    }));
}

/// Competitions with every slug from `from` to `to`, each with a name of its own that makes none of
/// them, so that the next competition is refused each of those slugs and nothing else. They are
/// recorded as they would have been had the tournament given them those slugs, since no name it
/// could be given would make them all.
///
/// # Panics
///
/// Where `to` is not `from` followed by a hyphen and a number, or the scenario has named no account
/// or moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a competition was added to it with every slug from {string} to {string}")]
fn a_competition_was_added_to_it_with_every_slug(
    world: &mut Tournaments,
    from: String,
    to: String,
) {
    let (stem, last) = to.rsplit_once('-').expect("a numbered slug");
    assert_eq!(stem, from, "{to} is not {from} numbered");
    let count: usize = last.parse().expect("digits");
    let slugs: Vec<String> = std::iter::once(from.clone())
        .chain((1..=count).map(|number| format!("{from}-{number:02}")))
        .collect();
    let (by, at) = world.kept_by();
    for (index, slug) in slugs.into_iter().enumerate() {
        world.push_kept(Event::BlockAdded(BlockAdded {
            created_by: by.clone(),
            occurred_at: at.clone(),
            competition_id: CompetitionId::mint().to_string(),
            name: format!("Taken {}", index + 1),
            slug,
            order: Number::from((index + 1) * 10_000),
            best_of: Number::from(1),
            rounds: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: true,
            tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
            // Not said, so the usual for its sport, as the slugs are all that matters.
            maximum_hoops: Maybe::Absent,
            advantage: None,
        }));
    }
}

/// Competitions added by the events kept before Advantage could be said, which say nothing of it.
/// No request to the tournament records one of these, so the events are made as they were kept.
///
/// # Panics
///
/// Where the scenario has named no account or moment.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(
    regex = r#"^the (block|knockout|Swiss) "([^"]*)" was added to it by an event that says nothing of Advantage$"#
)]
fn the_competition_was_added_by_an_event_that_says_nothing_of_advantage(
    world: &mut Tournaments,
    kind: String,
    name: String,
) {
    let (by, at) = world.kept_by();
    let (id, slug, order) = (
        CompetitionId::mint().to_string(),
        "competition-a".to_owned(),
        Number::from(10_000),
    );
    let event = match kind.as_str() {
        "block" => Event::BlockAdded(BlockAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            order,
            best_of: Number::from(1),
            rounds: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
        "knockout" => Event::KnockoutAdded(KnockoutAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            losers_of_competition_id: None,
            order,
            places: Number::from(4),
            losers_of_round: None,
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            rounds: vec![Number::from(1), Number::from(1)],
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
        _ => Event::SwissAdded(SwissAdded {
            created_by: by,
            occurred_at: at,
            competition_id: id,
            name,
            slug,
            order,
            best_of: Number::from(1),
            handicap: false,
            draws_allowed: false,
            world_rankings: false,
            maximum_hoops: Maybe::Value(Number::from(13)),
            advantage: None,
        }),
    };
    world.push_kept(event);
}

/// Keeps the block `name` as added, known by `id`.
///
/// # Panics
///
/// Where the scenario has named no account or moment.
#[given(expr = "the block {string} was kept as added as {string}")]
fn the_block_was_kept_as_added_as(world: &mut Tournaments, name: String, id: String) {
    let (by, at) = world.kept_by();
    world.push_kept(Event::BlockAdded(BlockAdded {
        created_by: by,
        occurred_at: at,
        competition_id: id,
        name,
        slug: "a-competition".to_owned(),
        order: Number::from(50_000),
        best_of: Number::from(1),
        rounds: Number::from(1),
        handicap: false,
        draws_allowed: false,
        world_rankings: true,
        tie_break: TieBreak::UNLESS_TOLD.code().to_owned(),
        maximum_hoops: Maybe::Absent,
        advantage: None,
    }));
}

/// What was kept, written over after the fact, said of a competition's events.
///
/// # Panics
///
/// Where the scenario has begun no stream, as `stream` says, or nothing has been kept; where what
/// `thing` names is a number and `kept` is not one, or is not one an event can hold; or where the
/// last thing kept is not an event of a competition that says `thing`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(regex = r#"^the last thing kept has the competition's ([a-z ]+) "([^"]*)"$"#)]
fn the_last_thing_kept_has_the_competitions(world: &mut Tournaments, thing: String, kept: String) {
    let mut stream = world.stream();
    let last = stream.last_mut().expect("nothing has been kept");
    let number = || {
        let written: f64 = kept.parse().expect("a number");
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a kept order or number is a small whole number here, which an i64 holds exactly"
        )]
        if written.fract() == 0.0 {
            Number::from(written as i64)
        } else {
            Number::from_f64(written).expect("a number")
        }
    };
    match (last, thing.as_str()) {
        (Event::BlockAdded(event), "id") => event.competition_id = kept,
        (Event::BlockAdded(event), "name") => event.name = kept,
        (Event::BlockAdded(event), "slug") => event.slug = kept,
        (Event::BlockAdded(event), "order") => event.order = number(),
        (Event::BlockAdded(event), "best of") => event.best_of = number(),
        (Event::BlockAdded(event), "rounds") => event.rounds = number(),
        (Event::BlockAdded(event), "tie break") => event.tie_break = kept,
        (Event::BlockAdded(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutAdded(event), "places") => event.places = number(),
        (Event::KnockoutAdded(event), "name") => event.name = kept,
        (Event::KnockoutAdded(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutAdded(event), "losers of competition") => {
            event.losers_of_competition_id = Some(kept);
        }
        (Event::SwissAdded(event), "best of") => event.best_of = number(),
        (Event::SwissAdded(event), "name") => event.name = kept,
        (Event::SwissAdded(event), "moment") => event.occurred_at = kept,
        (Event::BlockUpdated(event), "name") => event.name = kept,
        (Event::BlockUpdated(event), "best of") => event.best_of = number(),
        (Event::BlockUpdated(event), "rounds") => event.rounds = number(),
        (Event::BlockUpdated(event), "tie break") => event.tie_break = kept,
        (Event::BlockUpdated(event), "moment") => event.occurred_at = kept,
        (Event::KnockoutUpdated(event), "moment") => event.occurred_at = kept,
        (Event::SwissUpdated(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionsSpacedOut(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionArchived(event), "order") => event.order = number(),
        (Event::CompetitionArchived(event), "name") => event.name = Some(kept),
        (Event::CompetitionArchived(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionRestored(event), "moment") => event.occurred_at = kept,
        (Event::CompetitionMoved(event), "order") => event.order = number(),
        (Event::CompetitionMoved(event), "moment") => event.occurred_at = kept,
        (other, thing) => panic!("no {thing} to say of {other:?}"),
    }
    world.kept = Some(stream);
}

/// Has the last thing kept be of a competition the tournament does not have.
///
/// # Panics
///
/// Where the scenario has begun no stream, as `stream` says, or nothing has been kept; or where the
/// last thing kept is not of a competition, or is the competitions being spaced out with none of
/// them.
#[given("the last thing kept is of a competition the tournament does not have")]
fn the_last_thing_kept_is_of_a_competition_the_tournament_does_not_have(world: &mut Tournaments) {
    let mut stream = world.stream();
    let nobody = CompetitionId::mint().to_string();
    match stream.last_mut().expect("nothing has been kept") {
        Event::BlockUpdated(event) => event.competition_id = nobody,
        Event::KnockoutUpdated(event) => event.competition_id = nobody,
        Event::SwissUpdated(event) => event.competition_id = nobody,
        Event::CompetitionArchived(event) => event.competition_id = nobody,
        Event::CompetitionRestored(event) => event.competition_id = nobody,
        Event::CompetitionMoved(event) => event.competition_id = nobody,
        Event::CompetitionsSpacedOut(event) => event.competition_ids[0] = nobody,
        other => panic!("not what is kept of a competition: {other:?}"),
    }
    world.kept = Some(stream);
}

// What it is asked of a competition -----------------------------------------------------------

/// Asks the tournament to add the block, knockout or Swiss `name`, as the scenario said it is to
/// be.
///
/// # Panics
///
/// Where the id said of the competition is not a competition id; where the scenario has no
/// tournament, or has named no moment or nobody to ask, as `ask` says; or where the domain panics
/// on adding it, which `Tournament::add_block` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the (block|knockout|Swiss) "([^"]*)" is added$"#)]
fn the_competition_is_added(world: &mut Tournaments, kind: String, name: String) {
    let said = std::mem::take(&mut world.competition);
    world.ask(|tournament, by, at| add_competition(&kind, &name, tournament, by, at, &said));
}

/// Asks the tournament to add the losers knockout `name`, taking the losers of the `ordinal` round
/// of `from`.
///
/// # Panics
///
/// Where `ordinal` is not "first", "second", "third", "fourth" or "fifth", or as
/// `losers_knockout_added` says: where the scenario has no tournament, or has named no moment or
/// nobody to ask, as `ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the losers knockout "([^"]*)" is added for the losers of the (\w+) round of "([^"]*)"$"#
)]
fn the_losers_knockout_is_added(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a round's index is at most 4, which a float holds exactly"
    )]
    let round = position_of(&ordinal) as f64;
    losers_knockout_added(world, &name, &from, round);
}

/// Asks the tournament to add the losers knockout `name`, taking the losers of the round `round` of
/// `from`, as the feature writes the round.
///
/// # Panics
///
/// As `losers_knockout_added` says: where the scenario has no tournament, or has named no moment or
/// nobody to ask, as `ask` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the losers knockout "([^"]*)" is added for the losers of round "(-?[0-9]+(?:\.[0-9]+)?)" of "([^"]*)"$"#
)]
fn the_losers_knockout_is_added_for_round(
    world: &mut Tournaments,
    name: String,
    round: String,
    from: String,
) {
    losers_knockout_added(world, &name, &from, round.parse().expect("a number"));
}

/// A losers knockout asked of the tournament, taking the losers of the round `round` of the
/// knockout named `from`.
///
/// # Panics
///
/// Where the scenario has no tournament, or has named no moment or nobody to ask, as `ask` says; or
/// where the domain panics on adding it, which `Tournament::add_losers_knockout` says never happens
/// in practice.
fn losers_knockout_added(world: &mut Tournaments, name: &str, from: &str, round: f64) {
    // A competition the tournament does not have is found by a name it has none of, and so by
    // an id it has none of.
    let (_, source) = found_or_new(world, from);
    let said = world.competition.rules.clone();
    world.ask(|tournament, by, at| {
        let name = name_of(name)?;
        tournament
            .add_losers_knockout(
                &CompetitionId::mint(),
                &name,
                &source,
                round,
                said.as_ref(),
                by,
                at,
            )
            .map_err(code_of)
    });
}

fn rules_update(world: &Tournaments) -> Option<CompetitionRulesSaid> {
    world.competition_update.rules.clone()
}

/// The name and best-of the scenario's update says, and otherwise what `found` already is.
///
/// # Panics
///
/// Never in practice, as `CompetitionName::new` says.
fn name_and_best_of(
    world: &Tournaments,
    found: Option<&CompetitionInTournament>,
) -> Result<(CompetitionName, BestOf), String> {
    let said = &world.competition_update;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of games is small, which a float holds exactly"
    )]
    let best_of = match found.map(|found| &found.shape) {
        Some(CompetitionShape::Block { best_of, .. } | CompetitionShape::Swiss { best_of }) => {
            best_of.count() as f64
        }
        _ => 1.0,
    };
    let name = said
        .name
        .clone()
        .or_else(|| found.map(|found| found.reference.name().to_string()))
        .unwrap_or_else(|| "Block A".to_owned());
    Ok((
        name_of(&name)?,
        best_of_of(said.best_of.unwrap_or(best_of))?,
    ))
}

/// The rounds the scenario's update says, and otherwise the rounds `found` is played in where it
/// is a block, or 1. Refused as the domain refuses it, so that a step that asks keeps the refusal's
/// code and a step that says what happened panics with the refusal.
fn rounds_of(
    world: &Tournaments,
    found: Option<&CompetitionInTournament>,
) -> Result<Rounds, ValidationError<RoundsCode>> {
    match (
        world.competition_update.rounds,
        found.map(|found| &found.shape),
    ) {
        (Some(said), _) => Rounds::new(said),
        (None, Some(CompetitionShape::Block { rounds, .. })) => Ok(*rounds),
        (None, _) => Rounds::new(1.0),
    }
}

/// Asks the tournament to update the block known by `id` as the scenario's update says, and as
/// `found` is where the update says nothing; `key` is what the scenario says whether it has games
/// kept by.
///
/// # Panics
///
/// Where the scenario has no tournament, or has named no moment or nobody to ask, as `ask` says; or
/// where the domain panics on updating it, which `Tournament::update_block` says never happens in
/// practice.
fn update_block(
    world: &mut Tournaments,
    found: Option<&CompetitionInTournament>,
    id: &CompetitionId,
    key: &str,
) {
    let has_games = world.competitions_with_games_kept.contains(key);
    let rules = rules_update(world);
    let tie_break = world
        .competition_update
        .tie_break
        .as_deref()
        .map(|code| TieBreak::from_str(code).map_err(code_of));
    let details = name_and_best_of(world, found)
        .and_then(|(name, best_of)| Ok((name, best_of, rounds_of(world, found).map_err(code_of)?)));
    world.ask(|tournament, by, at| {
        let (name, best_of, rounds) = details?;
        let tie_break = tie_break.transpose()?;
        tournament
            .update_block(
                id,
                &name,
                best_of,
                rounds,
                has_games,
                rules.as_ref(),
                tie_break,
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// The tournament's competition called `name` and its id, or nothing and a new id where it has
/// none.
///
/// # Panics
///
/// Where the scenario has no tournament.
fn found_or_new(
    world: &Tournaments,
    name: &str,
) -> (Option<CompetitionInTournament>, CompetitionId) {
    let found = world
        .tournament()
        .competitions()
        .into_iter()
        .find(|competition| competition.reference.name().as_str() == name)
        .cloned();
    let id = found
        .as_ref()
        .map_or_else(CompetitionId::mint, |found| found.reference.id().clone());
    (found, id)
}

/// Asks the tournament to update the block `name` as the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`; or as
/// `update_block` says, where the scenario has named no moment or nobody to ask.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the block {string} is updated")]
fn the_block_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    update_block(world, Some(&found), found.reference.id(), &name);
}

/// Asks the tournament to update the block known by `id` as the scenario's update says.
///
/// # Panics
///
/// Where `id` is not a competition id, or as `update_block` says: where the scenario has no
/// tournament, or has named no moment or nobody to ask.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the block {string} is updated by its id")]
fn the_block_is_updated_by_its_id(world: &mut Tournaments, id: String) {
    update_block(world, None, &competition_id(&id), &id);
}

/// Asks the tournament to update the knockout `name` as the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`; where the scenario
/// has named no moment or nobody to ask, as `ask` says; or where the domain panics on updating it,
/// which `Tournament::update_knockout` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the knockout {string} is updated")]
fn the_knockout_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let id = found.reference.id().clone();
    let said = world.competition_update.clone();
    let was = match &found.shape {
        CompetitionShape::Knockout { draw, .. } => Some(draw.clone()),
        _ => None,
    };
    let called = said
        .name
        .clone()
        .unwrap_or_else(|| found.reference.name().to_string());
    let moves =
        world.competitions_with_games.contains(&name) && world.update_moves_a_player_with_games;
    let played = KnockoutRoundsPlayed {
        rounds_with_decided_match: world
            .rounds_with_decided_match
            .get(&name)
            .cloned()
            .unwrap_or_default(),
        rounds_with_games: world
            .rounds_with_games
            .get(&name)
            .cloned()
            .unwrap_or_default(),
    };
    let has_games = world.competitions_with_games_kept.contains(&name);
    world.ask(|tournament, by, at| {
        let draw = draw_of(&said, was)?;
        let called = name_of(&called)?;
        tournament
            .update_knockout(
                &id,
                &called,
                &draw,
                moves,
                &played,
                has_games,
                said.rules.as_ref(),
                by,
                at,
            )
            .map_err(code_of)
    });
}

/// Asks the tournament to update the Swiss `name` as the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`; where the scenario
/// has named no moment or nobody to ask, as `ask` says; or where the domain panics on updating it,
/// which `Tournament::update_swiss` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the Swiss {string} is updated")]
fn the_swiss_is_updated(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let id = found.reference.id().clone();
    let has_games = world.competitions_with_games_kept.contains(&name);
    let rules = rules_update(world);
    let details = name_and_best_of(world, Some(&found));
    world.ask(|tournament, by, at| {
        let (called, best_of) = details?;
        tournament
            .update_swiss(&id, &called, best_of, has_games, rules.as_ref(), by, at)
            .map_err(code_of)
    });
}

/// The kind and shape the scenario's update makes a competition: a Swiss where it says no kind,
/// and otherwise each part of the shape as it says, or as adding one begins it where it does not.
fn kind_to_make(said: &CompetitionSaid) -> Result<KindToMake, String> {
    let best_of = best_of_of(said.best_of.unwrap_or(1.0))?;
    Ok(match said.kind.as_deref() {
        Some("block") => KindToMake::Block {
            best_of,
            rounds: Rounds::new(said.rounds.unwrap_or(1.0)).map_err(code_of)?,
            tie_break: said
                .tie_break
                .as_deref()
                .map(|code| TieBreak::from_str(code).map_err(code_of))
                .transpose()?,
        },
        Some("knockout") => KindToMake::Knockout {
            draw: draw_of(said, None)?,
        },
        _ => KindToMake::Swiss { best_of },
    })
}

/// Asks `tournament` to make its competition `found` the kind the update `said` says, the
/// competition having a game kept where `has_games` says.
fn change_kind(
    tournament: &mut Tournament,
    found: &CompetitionInTournament,
    said: &CompetitionSaid,
    has_games: bool,
    by: &Asker,
    at: ReadOnlyDate,
) -> Result<(), String> {
    let called = said
        .name
        .clone()
        .unwrap_or_else(|| found.reference.name().to_string());
    let name = name_of(&called)?;
    let to = kind_to_make(said)?;
    tournament
        .change_competition_kind(
            found.reference.id(),
            &name,
            &to,
            has_games,
            said.rules.as_ref(),
            by,
            at,
        )
        .map_err(code_of)
}

/// Asks the tournament to make the competition `name` the kind the scenario's update says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`; where the scenario
/// has named no moment or nobody to ask, as `ask` says; or where the domain panics on changing it,
/// which `Tournament::change_competition_kind` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the kind of the competition {string} is changed")]
fn the_kind_of_the_competition_is_changed(world: &mut Tournaments, name: String) {
    let found = competition_named(world.tournament(), &name);
    let said = world.competition_update.clone();
    let has_games = world.competitions_with_games_kept.contains(&name);
    world.ask(|tournament, by, at| change_kind(tournament, &found, &said, has_games, by, at));
}

/// Makes the competition `name` in the stream's tournament the kind the scenario's update says.
///
/// # Panics
///
/// Where the tournament the stream makes has no competition called `name`, or refuses the change;
/// or where the scenario has begun no stream that makes a tournament, or has named no account or
/// moment, as `happened` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the kind of the competition {string} was changed")]
fn the_kind_of_the_competition_was_changed(world: &mut Tournaments, name: String) {
    let found = world.competition_of(&name);
    let said = std::mem::take(&mut world.competition_update);
    world.happened(|tournament, by, at| change_kind(tournament, &found, &said, false, by, at));
}

/// Asks the tournament to archive the competition `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or has named no moment or nobody to ask, as `ask` says; or
/// where the domain panics on archiving it, which `Tournament::archive_competition` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the competition {string} is archived")]
fn the_competition_is_archived(world: &mut Tournaments, name: String) {
    let (_, id) = found_or_new(world, &name);
    let played = played_of(world, &name);
    world.ask(|tournament, by, at| {
        tournament
            .archive_competition(&id, &played, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to archive the competition known by `id`.
///
/// # Panics
///
/// Where `id` is not a competition id; where the scenario has no tournament, or has named no moment
/// or nobody to ask, as `ask` says; or where the domain panics on archiving it, which
/// `Tournament::archive_competition` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the competition {string} is archived by its id")]
fn the_competition_is_archived_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .archive_competition(&id, &TestPlayed::default(), by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to restore the competition `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or has named no moment or nobody to ask, as `ask` says; or
/// where the domain panics on restoring it, which `Tournament::restore_competition` says never
/// happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the competition {string} is restored")]
fn the_competition_is_restored(world: &mut Tournaments, name: String) {
    let (_, id) = found_or_new(world, &name);
    world.ask(|tournament, by, at| tournament.restore_competition(&id, by, at).map_err(code_of));
}

/// Asks the tournament to restore the competition known by `id`.
///
/// # Panics
///
/// Where `id` is not a competition id; where the scenario has no tournament, or has named no moment
/// or nobody to ask, as `ask` says; or where the domain panics on restoring it, which
/// `Tournament::restore_competition` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the competition {string} is restored by its id")]
fn the_competition_is_restored_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| tournament.restore_competition(&id, by, at).map_err(code_of));
}

/// Asks the tournament to move the competition `name` up or down.
///
/// # Panics
///
/// Where the scenario has no tournament, or has named no moment or nobody to ask, as `ask` says; or
/// where the domain panics on moving it, which `Tournament::move_competition` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(regex = r#"^the competition "([^"]*)" is moved (up|down)$"#)]
fn the_competition_is_moved(world: &mut Tournaments, name: String, direction: String) {
    let (_, id) = found_or_new(world, &name);
    let direction = direction_of(&direction);
    world.ask(|tournament, by, at| {
        tournament
            .move_competition(&id, direction, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to put the competition `name` in the place `ordinal` names among those in
/// use.
///
/// # Panics
///
/// Where `ordinal` names no place; where the scenario has no tournament, or has named no moment or
/// nobody to ask, as `ask` says; or where the domain panics on it, which
/// `Tournament::place_competition` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    regex = r#"^the competition "([^"]*)" is put in the (first|second|third|fourth|fifth) place$"#
)]
fn the_competition_is_put_in_the_place(world: &mut Tournaments, name: String, ordinal: String) {
    let (_, id) = found_or_new(world, &name);
    let place = i64::try_from(position_of(&ordinal) + 1).expect("five places fit");
    world.ask(|tournament, by, at| {
        tournament
            .place_competition(&id, place, by, at)
            .map_err(code_of)
    });
}

/// Asks the tournament to move the competition known by `id` up.
///
/// # Panics
///
/// Where `id` is not a competition id; where the scenario has no tournament, or has named no moment
/// or nobody to ask, as `ask` says; or where the domain panics on moving it, which
/// `Tournament::move_competition` says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the competition {string} is moved up by its id")]
fn the_competition_is_moved_up_by_its_id(world: &mut Tournaments, id: String) {
    let id = competition_id(&id);
    world.ask(|tournament, by, at| {
        tournament
            .move_competition(&id, Direction::Up, by, at)
            .map_err(code_of)
    });
}

// What it recorded, and what the competitions are ------------------------------------------------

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

/// That the second thing the tournament recorded is a competition being moved.
///
/// # Panics
///
/// Where the scenario has no tournament, or the second thing it recorded is not a competition being
/// moved.
#[then("the second thing it recorded is a competition being moved")]
fn the_second_thing_it_recorded_is_a_competition_being_moved(world: &mut Tournaments) {
    let recorded = world.tournament().recorded();
    assert!(
        matches!(recorded.get(1), Some(Event::CompetitionMoved(_))),
        "{recorded:?}"
    );
}

/// That the tournament has no competitions.
///
/// # Panics
///
/// Where the scenario has no tournament, or the tournament has a competition.
#[then("the tournament has no competitions")]
fn the_tournament_has_no_competitions(world: &mut Tournaments) {
    assert!(world.tournament().competitions().is_empty());
}

/// That the tournament has a competition called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has the competition {string}")]
fn the_tournament_has_the_competition(world: &mut Tournaments, name: String) {
    competition_named(world.tournament(), &name);
}

/// That the tournament has no competition called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has a competition called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament does not have the competition {string}")]
fn the_tournament_does_not_have_the_competition(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .competitions()
            .iter()
            .all(|competition| competition.reference.name().as_str() != name)
    );
}

/// That the tournament's competition at `index` in its order, counting from nought, is called
/// `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition there or the one there is not
/// called `name`.
fn nth_competition_is(world: &Tournaments, index: usize, name: &str) {
    let competitions = world.tournament().competitions();
    assert_eq!(
        competitions
            .get(index)
            .map(|competition| competition.reference.name().as_str()),
        Some(name)
    );
}

/// That the tournament's first competition is called `name`.
///
/// # Panics
///
/// As `nth_competition_is` says: where the scenario has no tournament, or it has no first
/// competition or its first is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's first competition is {string}")]
fn the_tournaments_first_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 0, &name);
}

/// That the tournament's second competition is called `name`.
///
/// # Panics
///
/// As `nth_competition_is` says: where the scenario has no tournament, or it has no second
/// competition or its second is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's second competition is {string}")]
fn the_tournaments_second_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 1, &name);
}

/// That the tournament's third competition is called `name`.
///
/// # Panics
///
/// As `nth_competition_is` says: where the scenario has no tournament, or it has no third
/// competition or its third is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's third competition is {string}")]
fn the_tournaments_third_competition_is(world: &mut Tournaments, name: String) {
    nth_competition_is(world, 2, &name);
}

/// That the tournament's competition `name` has the slug `slug`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition has another slug.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} has the slug {string}")]
fn the_tournaments_competition_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .slug()
            .as_str(),
        slug
    );
}

/// That the tournament's competition `name` has the order `order`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition has another order.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} has the order {int}")]
fn the_tournaments_competition_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .order(),
        order
    );
}

/// That the tournament's competition `name` is known by the id `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is known by another id.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} is known by {string}")]
fn the_tournaments_competition_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .id()
            .value(),
        id
    );
}

/// That the tournament's competition `name` is archived, or is not where the step says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is archived where the step says it is not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_competition_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .reference
            .archived(),
        not.is_empty()
    );
}

/// That the tournament's competition `name` is a block, knockout, Swiss or test, as `kind` says.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a `kind`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is an? (block|knockout|Swiss|test)$"#)]
fn the_tournaments_competition_is_a(world: &mut Tournaments, name: String, kind: String) {
    let found = competition_named(world.tournament(), &name);
    let is = matches!(
        (&found.shape, kind.as_str()),
        (CompetitionShape::Block { .. }, "block")
            | (CompetitionShape::Knockout { .. }, "knockout")
            | (CompetitionShape::Swiss { .. }, "Swiss")
            | (CompetitionShape::Test { .. }, "test")
    );
    assert!(is, "{name} is {:?}", found.shape);
}

/// That the tournament's block or Swiss `name` is the best of `games`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a block or a Swiss, or is not the best of `games`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is the best of (\d+)$"#)]
fn the_tournaments_competition_is_the_best_of(world: &mut Tournaments, name: String, games: u64) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { best_of, .. } | CompetitionShape::Swiss { best_of } => {
            assert_eq!(best_of.count(), games);
        }
        other => panic!("{name} is {other:?}"),
    }
}

/// That the tournament's block `name` is played in `rounds` rounds.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a block, or is played in another number of rounds.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is played in (\d+) rounds?$"#)]
fn the_tournaments_competition_is_played_in_rounds(
    world: &mut Tournaments,
    name: String,
    rounds: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { rounds: played, .. } => assert_eq!(played.count(), rounds),
        other => panic!("{name} is {other:?}"),
    }
}

/// That the tournament's block `name` goes by the tie break `code`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a block, or goes by another tie break.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} goes by the tie break {string}")]
fn the_tournaments_competition_goes_by_the_tie_break(
    world: &mut Tournaments,
    name: String,
    code: String,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Block { tie_break, .. } => assert_eq!(tie_break.code(), code),
        other => panic!("{name} is {other:?}"),
    }
}

/// That the tournament's knockout `name` has a draw of `places` places.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a knockout, or its draw has another number of places.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} has a draw of {int} places")]
fn the_tournaments_competition_has_a_draw_of_places(
    world: &mut Tournaments,
    name: String,
    places: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { draw, .. } => assert_eq!(draw.places(), places),
        other => panic!("{name} is {other:?}"),
    }
}

/// That the `ordinal` round of the tournament's knockout `name` is the best of `games`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a knockout; where `ordinal` is not "first", "second", "third", "fourth" or
/// "fifth"; or where its draw has no such round, or that round is not the best of `games`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" has its (\w+) round the best of (\d+)$"#)]
fn the_tournaments_competition_has_its_round_the_best_of(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    games: u64,
) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { draw, .. } => {
            assert_eq!(
                draw.rounds()
                    .get(position_of(&ordinal))
                    .map(|round| round.count()),
                Some(games)
            );
        }
        other => panic!("{name} is {other:?}"),
    }
}

/// That the tournament's knockout `name` takes the losers of the `ordinal` round of the competition
/// `from`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `from` or `name`; where
/// `name` takes no losers, or takes them of another competition or another round; or where
/// `ordinal` is not "first", "second", "third", "fourth" or "fifth".
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    expr = "the tournament's competition {string} takes the losers of the {word} round of {string}"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a round's index is at most 4, which a float holds exactly"
)]
fn the_tournaments_competition_takes_the_losers_of(
    world: &mut Tournaments,
    name: String,
    ordinal: String,
    from: String,
) {
    let source = competition_named(world.tournament(), &from)
        .reference
        .id()
        .clone();
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout {
            losers_of: Some(taking),
            ..
        } => {
            assert_eq!(taking.competition_id, source);
            assert!((taking.round - position_of(&ordinal) as f64).abs() < f64::EPSILON);
        }
        other => panic!("{name} takes no losers: {other:?}"),
    }
}

/// That the tournament's knockout `name` takes the losers of no other competition.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is not a knockout, or takes the losers of one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} takes the losers of nothing")]
fn the_tournaments_competition_takes_the_losers_of_nothing(world: &mut Tournaments, name: String) {
    match competition_named(world.tournament(), &name).shape {
        CompetitionShape::Knockout { losers_of, .. } => assert!(losers_of.is_none()),
        other => panic!("{name} is {other:?}"),
    }
}

/// That the tournament's competition `name` is played under handicap, or is not where the step says
/// so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is played under handicap where the step says it is not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?played under handicap$"#)]
fn the_tournaments_competition_is_played_under_handicap(
    world: &mut Tournaments,
    name: String,
    not: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name).rules.handicap,
        not.is_empty()
    );
}

/// That the tournament's competition `name` allows drawn results, or does not where the step says
/// so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition allows drawn results where the step says it does not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" (allows|does not allow) drawn results$"#)]
fn the_tournaments_competition_allows_drawn_results(
    world: &mut Tournaments,
    name: String,
    allows: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .draws_allowed,
        allows == "allows"
    );
}

/// That the tournament's competition `name` counts towards the world rankings, or does not where
/// the step says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition counts towards the world rankings where the step says it does not, or the other way
/// round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the tournament's competition "([^"]*)" (counts|does not count) towards the world rankings$"#
)]
fn the_tournaments_competition_counts_towards_the_world_rankings(
    world: &mut Tournaments,
    name: String,
    counts: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .world_rankings,
        counts == "counts"
    );
}

/// That the tournament's competition `name` is Advantage, or is not where the step says so.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition is Advantage where the step says it is not, or the other way round.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's competition "([^"]*)" is (not )?Advantage$"#)]
fn the_tournaments_competition_is_advantage(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        competition_named(world.tournament(), &name).rules.advantage,
        not.is_empty()
    );
}

/// That the tournament's competition `name` has a maximum of `most` hoops.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition has another maximum, or none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the tournament's competition "([^"]*)" has a maximum of (-?\d+(?:\.\d+)?) hoops$"#
)]
fn the_tournaments_competition_has_a_maximum_of_hoops(
    world: &mut Tournaments,
    name: String,
    most: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .maximum_hoops,
        Some(hoops(&most))
    );
}

/// That the tournament's competition `name` has no maximum number of hoops.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no competition called `name`, or that
/// competition has a maximum.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's competition {string} has no maximum number of hoops")]
fn the_tournaments_competition_has_no_maximum_number_of_hoops(
    world: &mut Tournaments,
    name: String,
) {
    assert_eq!(
        competition_named(world.tournament(), &name)
            .rules
            .maximum_hoops,
        None
    );
}
