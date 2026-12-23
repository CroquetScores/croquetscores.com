//! The steps of the features in `modal_dialogs/competition/`, in their `competition.steps.rs`: what
//! was kept.

use crate::support::on_pages::tournament_page::eventually;
use crate::support::running::kept::{KeptCompetition, KeptKind, KeptRules, kept_of};
use crate::support::world::WebWorld;
use cucumber::then;
use playwright_rs::Locator;
use std::fmt::Debug;

use super::OPEN;

pub(super) async fn competitions_of(world: &WebWorld, tournament: &str) -> Vec<KeptCompetition> {
    kept_of(world, tournament).await.competitions
}

// The competition of `tournament` called `name`, as it is kept now.
async fn shape_of(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptCompetition, String> {
    competitions_of(world, tournament)
        .await
        .into_iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no competition {name}."))
}

async fn rules_of(world: &WebWorld, tournament: &str, name: &str) -> Result<KeptRules, String> {
    Ok(shape_of(world, tournament, name).await?.rules)
}

pub(super) fn compared<T: PartialEq + Debug>(
    found: &T,
    wanted: &T,
    what: &str,
) -> Result<(), String> {
    if found == wanted {
        Ok(())
    } else {
        Err(format!("{what} is {found:?}, and not {wanted:?}."))
    }
}

// What the rules of a competition say, once they say what the scenario says: the tab settled, then
// asked again until they do.
async fn rule_is<T: PartialEq + Debug>(
    world: &WebWorld,
    tournament: &str,
    name: &str,
    rule: impl Fn(&KeptRules) -> T,
    wanted: T,
    what: &str,
) {
    eventually(world, || async {
        let rules = rules_of(world, tournament, name).await?;
        compared(&rule(&rules), &wanted, what)
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" (is|is not) played under handicap$"#)]
async fn the_competition_is_played_under_handicap(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    is: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.handicap,
        is == "is",
        "Whether it is played under handicap",
    )
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" (allows|does not allow) drawn results$"#)]
async fn the_competition_allows_drawn_results(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    allows: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.draws_allowed,
        allows == "allows",
        "Whether it allows drawn results",
    )
    .await;
}

#[then(
    regex = r#"^the competition "([^"]*)" of "([^"]*)" (counts|does not count) towards the world rankings$"#
)]
async fn the_competition_counts_towards_the_world_rankings(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    counts: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.world_rankings,
        counts == "counts",
        "Whether it counts towards the world rankings",
    )
    .await;
}

// The kind as the site keeps it, which is how a step names it in lower case.
pub(super) fn kind_name(kind: KeptKind) -> &'static str {
    match kind {
        KeptKind::Block => "block",
        KeptKind::Knockout => "knockout",
        KeptKind::Swiss => "swiss",
        KeptKind::Test => "test",
    }
}

/// A knockout's draw: its places, and each round's best of.
pub(super) struct Draw {
    pub(super) places: Option<i64>,
    pub(super) rounds: Vec<i64>,
}

// A knockout's draw, where the competition is one.
async fn draw_of(world: &WebWorld, tournament: &str, name: &str) -> Result<Draw, String> {
    let shape = shape_of(world, tournament, name).await?;
    if shape.kind != KeptKind::Knockout {
        return Err(format!("{name} is a {}.", kind_name(shape.kind)));
    }
    Ok(Draw {
        places: shape.places,
        rounds: shape.draw_rounds.unwrap_or_default(),
    })
}

#[then(expr = "{string} has the competition {string}")]
async fn has_the_competition(world: &mut WebWorld, tournament: String, name: String) {
    let world = &*world;
    eventually(world, || async {
        shape_of(world, &tournament, &name).await.map(|_| ())
    })
    .await;
}

// Once nothing more can be sent: the dialog closed, or the page settled.
#[then(expr = "{string} has no competitions")]
async fn has_no_competitions(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    eventually(world, || async {
        let all = competitions_of(world, &tournament).await;
        if all.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has {} competitions.", all.len()))
        }
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" is a (block|knockout|Swiss)$"#)]
async fn the_competition_is_a(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    kind: String,
) {
    let world = &*world;
    let wanted = kind.to_lowercase();
    eventually(world, || async {
        let shape = shape_of(world, &tournament, &name).await?;
        compared(&kind_name(shape.kind), &wanted.as_str(), "Its kind")
    })
    .await;
}

#[then(expr = "each match of the competition {string} of {string} is the best of {int}")]
async fn each_match_of_the_competition_is_the_best_of(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    games: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = shape_of(world, &tournament, &name).await?;
        if shape.kind == KeptKind::Knockout {
            return Err(format!("{name} is a knockout."));
        }
        compared(&shape.best_of, &Some(games), "Its best of")
    })
    .await;
}

// A block's shape, where the competition is one.
async fn block_of(
    world: &WebWorld,
    tournament: &str,
    name: &str,
) -> Result<KeptCompetition, String> {
    let shape = shape_of(world, tournament, name).await?;
    if shape.kind == KeptKind::Block {
        Ok(shape)
    } else {
        Err(format!("{name} is a {}.", kind_name(shape.kind)))
    }
}

#[then(expr = "the competition {string} of {string} is played in {int} round(s)")]
async fn the_competition_is_played_in_rounds(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    rounds: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = block_of(world, &tournament, &name).await?;
        compared(&shape.rounds, &Some(rounds), "Its rounds")
    })
    .await;
}

#[then(expr = "the competition {string} of {string} goes by the tie break {string}")]
async fn the_competition_goes_by_the_tie_break(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    code: String,
) {
    let world = &*world;
    eventually(world, || async {
        let shape = block_of(world, &tournament, &name).await?;
        compared(
            &shape.tie_break.as_deref(),
            &Some(code.as_str()),
            "Its tie break",
        )
    })
    .await;
}

#[then(expr = "the knockout {string} of {string} has {int} places")]
async fn the_knockout_has_places(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    places: i64,
) {
    let world = &*world;
    eventually(world, || async {
        let draw = draw_of(world, &tournament, &name).await?;
        compared(&draw.places, &Some(places), "Its places")
    })
    .await;
}

#[then(
    regex = r#"^the (first|second) round of the knockout "([^"]*)" of "([^"]*)" is the best of (\d+)$"#
)]
async fn the_round_of_the_knockout_is_the_best_of(
    world: &mut WebWorld,
    round: String,
    name: String,
    tournament: String,
    games: i64,
) {
    let world = &*world;
    let place = usize::from(round != "first");
    eventually(world, || async {
        let rounds = draw_of(world, &tournament, &name).await?.rounds;
        if rounds.get(place) == Some(&games) {
            Ok(())
        } else {
            Err(format!(
                "The rounds are the best of {}.",
                rounds
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" has a maximum of (\d+) hoops$"#)]
async fn the_competition_has_a_maximum_of_hoops(
    world: &mut WebWorld,
    name: String,
    tournament: String,
    hoops: i64,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.maximum_hoops,
        Some(hoops),
        "Its maximum of hoops",
    )
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" has no maximum number of hoops$"#)]
async fn the_competition_has_no_maximum_number_of_hoops(
    world: &mut WebWorld,
    name: String,
    tournament: String,
) {
    rule_is(
        world,
        &tournament,
        &name,
        |rules| rules.maximum_hoops,
        None,
        "Its maximum of hoops",
    )
    .await;
}

// The dialog that adds a losers knockout, open over this one, which is the last of the open
// dialogs.
pub(super) fn over_of(world: &WebWorld) -> Locator {
    world.page().locator(OPEN).last()
}
