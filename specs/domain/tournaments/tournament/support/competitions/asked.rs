//! The steps of the tournament's features about its competitions, in `support/competitions.rs`: what is
//! asked of a competition: added, updated, changed in kind, archived, restored and moved.

use std::str::FromStr;

use croquetscores_domain::accounts::asker::Asker;
use croquetscores_domain::read_only_date::ReadOnlyDate;
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::orders::Direction;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionRulesSaid, CompetitionShape, KindToMake,
    KnockoutRoundsPlayed, TestPlayed, Tournament,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::competition_name::CompetitionName;
use croquetscores_domain::tournaments::value_objects::rounds::{Rounds, RoundsCode};
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use croquetscores_domain::validation::ValidationError;
use cucumber::{given, when};

use super::{
    CompetitionSaid, Tournaments, best_of_of, code_of, competition_id, competition_named,
    direction_of, played_of, position_of,
};

use super::{add_competition, draw_of, name_of};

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
pub(super) fn rounds_of(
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
pub(super) fn update_block(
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
