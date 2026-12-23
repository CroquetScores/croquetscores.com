//! What the admin's scenarios say is already there, in `support/already_there/admin_steps.rs`: what
//! a competition's players carry forward.

use super::super::super::on_pages::tournament_page::retried;
use super::super::super::running::kept::{competition_held, kept_of};
use super::super::super::world::WebWorld;
use cucumber::{given, then};
use serde_json::{Map, Number, Value, json};
use std::collections::HashMap;

use super::{Found, competition_of, player_in, player_of, surely, told, tournament_for};

// Each count by the words a scenario names it by, and the name the site keeps it by.
fn count_named(words: &str) -> &'static str {
    match words {
        "match wins" => "matchWins",
        "match losses" => "matchLosses",
        "game wins" => "gameWins",
        "game losses" => "gameLosses",
        "hoops for" => "hoopsFor",
        "hoops against" => "hoopsAgainst",
        "net SF%" => "netSf",
        _ => "",
    }
}

// The number as the scenario wrote it, so that a whole number is told as one.
fn number(value: &str) -> Number {
    value
        .parse()
        .unwrap_or_else(|failure| panic!("{value} is not a number: {failure}"))
}

#[given(
    regex = r#"^"([^"]*)" has given the player "([^"]*)" in "([^"]*)" of "([^"]*)" a carry forward of (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"#
)]
async fn has_given_a_carry_forward(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
    count: String,
    value: String,
) {
    let found = surely(player_in(world, &tournament, &competition, &player).await);
    // Every count kept is said again, so a count given in one step is kept beside those given
    // before it, as a manager who opened the dialog again would keep those it began with.
    let mut counts: Map<String, Value> =
        surely(carried_by(world, &player, &competition, &tournament).await)
            .into_iter()
            .map(|(name, carried)| (name, Value::Number(carried.into())))
            .collect();
    counts.insert(
        count_named(&count).to_owned(),
        Value::Number(number(&value)),
    );
    told(
        "change the carry forward",
        "/competitions/players/carry-forward",
        json!({
            "manager": manager,
            "tournament": tournament_for(world, &tournament).id,
            "competition": found.competition,
            "player": found.id,
            "counts": counts,
        }),
    )
    .await;
}

async fn carried_by(
    world: &WebWorld,
    player: &str,
    competition: &str,
    tournament: &str,
) -> Found<HashMap<String, i64>> {
    let kept = kept_of(world, tournament).await;
    let held = competition_held(&competition_of(&kept, tournament, competition)?.id).await;
    let wanted = player_of(&kept, tournament, player)?;
    held.players
        .into_iter()
        .find(|each| each.tournament_player == wanted)
        .map(|found| found.carry_forward)
        .ok_or_else(|| format!("{competition} has no player {player}."))
}

#[then(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%) of (-?\d+(?:\.\d+)?)$"#
)]
async fn carries_forward(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
    count: String,
    value: String,
) {
    let wanted = number(&value).as_f64();
    let world = &*world;
    retried(|| async {
        let carried = carried_by(world, &player, &competition, &tournament).await?;
        let found = carried.get(count_named(&count)).copied();
        if found.and_then(|found| Number::from(found).as_f64()) == wanted {
            Ok(())
        } else {
            Err(format!(
                "{player} carries forward {found:?} {count}, not {value}."
            ))
        }
    })
    .await;
}

#[then(
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against|net SF%)$"#
)]
async fn carries_forward_nothing_in(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
    count: String,
) {
    let world = &*world;
    retried(|| async {
        let carried = carried_by(world, &player, &competition, &tournament).await?;
        match carried.get(count_named(&count)) {
            None => Ok(()),
            Some(found) => Err(format!("{player} carries forward {found} {count}.")),
        }
    })
    .await;
}

#[then(expr = "the player {string} in {string} of {string} carries nothing forward")]
async fn carries_nothing_forward(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    let world = &*world;
    retried(|| async {
        let carried = carried_by(world, &player, &competition, &tournament).await?;
        if carried.is_empty() {
            Ok(())
        } else {
            Err(format!("{player} carries forward {carried:?}."))
        }
    })
    .await;
}
