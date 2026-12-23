//! The steps of the tournament's features about its competitions, in `support/competitions.rs`: what
//! the tournament recorded, and what its competitions are.

use croquetscores_domain::events::Event;
use croquetscores_domain::tournaments::tournament::CompetitionShape;
use cucumber::then;

use super::{Tournaments, competition_named, position_of};

use super::hoops;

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
