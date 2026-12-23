//! The steps of the tournament's features about its competitions, in `support/competitions.rs`: what
//! happened to the stream's competitions before the scenario's command.

use std::str::FromStr;

use croquetscores_domain::events::{
    BlockAdded, CompetitionArchived, CompetitionMoved, CompetitionsSpacedOut, Event, KnockoutAdded,
    Maybe, Number, SwissAdded,
};
use croquetscores_domain::tournaments::competition::CompetitionId;
use croquetscores_domain::tournaments::tournament::{
    CompetitionInTournament, CompetitionShape, KnockoutRoundsPlayed,
};
use croquetscores_domain::tournaments::value_objects::best_of::BestOf;
use croquetscores_domain::tournaments::value_objects::rounds::Rounds;
use croquetscores_domain::tournaments::value_objects::tie_break::TieBreak;
use cucumber::given;

use super::{Tournaments, best_of_of, code_of, played_of, position_of};

use super::asked::rounds_of;
use super::{add_competition, name_of};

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
