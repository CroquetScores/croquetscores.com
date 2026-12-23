//! The steps of `scores_tab.feature`, in its `scores_tab.steps.rs`: the scores listed.

use crate::support::on_pages::tournament_page::eventually;
use crate::support::world::WebWorld;
use cucumber::then;

use super::{List, is_score, part_of, place_in, rows, said_in};

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)" is (listed among the archived|not listed among the archived|not listed among those in use)$"#
)]
async fn the_score_of_beating_is_listed_among(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    said: String,
) {
    let world = &*world;
    let (list, expected) = match said.as_str() {
        "listed among the archived" => (List::Archived, true),
        "not listed among the archived" => (List::Archived, false),
        _ => (List::InUse, false),
    };
    eventually(world, || async {
        if place_in(world, &winner, &loser, Some(list))
            .await?
            .is_some()
            == expected
        {
            Ok(())
        } else {
            Err(format!(
                "The {} scores are {:?}.",
                list.name(),
                said_in(world, Some(list)).await?
            ))
        }
    })
    .await;
}

#[then(
    regex = r#"^the score of "([^"]*)" beating "([^"]*)" is listed (after|before) the score of "([^"]*)" beating "([^"]*)"$"#
)]
async fn the_score_of_beating_is_listed_before(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    words: String,
    other_winner: String,
    other_loser: String,
) {
    let world = &*world;
    let earlier = words == "before";
    eventually(world, || async {
        let one = place_in(world, &winner, &loser, None).await?;
        let other = place_in(world, &other_winner, &other_loser, None).await?;
        let (Some(one), Some(other)) = (one, other) else {
            return Err("One is not listed.".to_owned());
        };
        if (one < other) == earlier {
            Ok(())
        } else {
            Err(format!("One is {one} in the list and the other {other}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|last) score listed is of "([^"]*)" beating "([^"]*)"$"#)]
async fn the_first_score_listed_is_of_beating(
    world: &mut WebWorld,
    which: String,
    winner: String,
    loser: String,
) {
    let world = &*world;
    eventually(world, || async {
        let all = said_in(world, Some(List::InUse)).await?;
        let row = if which == "first" {
            all.first()
        } else {
            all.last()
        };
        match row {
            Some(row) if is_score(row, &winner, &loser, None) => Ok(()),
            _ => Err(format!("The scores are {all:?}.")),
        }
    })
    .await;
}

fn part_named(part: &str) -> &str {
    match part {
        "winner's score" => "winner-score",
        "loser's score" => "loser-score",
        part => part,
    }
}

#[then(
    regex = r#"^the first (score listed|archived score) shows "([^"]*)" as its (winner|winner's score|loser|loser's score)$"#
)]
async fn the_first_score_listed_shows_as_its(
    world: &mut WebWorld,
    which: String,
    shown: String,
    part: String,
) {
    let world = &*world;
    let list = if which == "score listed" {
        List::InUse
    } else {
        List::Archived
    };
    eventually(world, || async {
        let found = part_of(&rows(world, Some(list)).first(), part_named(&part)).await?;
        if found == shown {
            Ok(())
        } else {
            Err(format!("It shows {found:?}."))
        }
    })
    .await;
}

#[then(expr = "in the first score listed {string} is shown before {string}")]
async fn in_the_first_score_listed_is_shown_before(
    world: &mut WebWorld,
    one: String,
    other: String,
) {
    let world = &*world;
    eventually(world, || async {
        let row = said_in(world, Some(List::InUse))
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        match (row.find(&one), row.find(&other)) {
            (Some(first), Some(second)) if first < second => Ok(()),
            _ => Err(format!("It says {row}.")),
        }
    })
    .await;
}
