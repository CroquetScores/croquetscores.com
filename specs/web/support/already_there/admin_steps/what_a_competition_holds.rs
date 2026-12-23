//! What the admin's scenarios say is already there, in `support/already_there/admin_steps.rs`: what
//! a competition holds.

use super::super::super::browsing::ordinals::ordinal;
use super::super::super::on_pages::tournament_page::retried;
use super::super::super::running::kept::{competition_held, kept_of};
use super::super::super::world::WebWorld;
use cucumber::then;

use super::{Found, competition_of};

async fn names_in(world: &WebWorld, competition: &str, tournament: &str) -> Found<Vec<String>> {
    let kept = kept_of(world, tournament).await;
    let held = competition_held(&competition_of(&kept, tournament, competition)?.id).await;
    Ok(held
        .players
        .iter()
        .flat_map(|each| {
            if each.bye {
                vec!["a bye".to_owned()]
            } else {
                kept.players
                    .iter()
                    .filter(|player| player.id == each.tournament_player)
                    .map(|player| player.name.clone())
                    .collect()
            }
        })
        .collect())
}

#[then(expr = "the competition {string} of {string} has the player {string}")]
async fn the_competition_has_the_player(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    player: String,
) {
    let world = &*world;
    retried(|| async {
        if names_in(world, &competition, &tournament)
            .await?
            .contains(&player)
        {
            Ok(())
        } else {
            Err(format!("{competition} has no player {player}."))
        }
    })
    .await;
}

#[then(expr = "the competition {string} of {string} does not have the player {string}")]
async fn the_competition_does_not_have_the_player(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    player: String,
) {
    let world = &*world;
    retried(|| async {
        if names_in(world, &competition, &tournament)
            .await?
            .contains(&player)
        {
            Err(format!("{competition} has the player {player}."))
        } else {
            Ok(())
        }
    })
    .await;
}

#[then(regex = r#"^the competition "([^"]*)" of "([^"]*)" has (\d+) byes?$"#)]
async fn the_competition_has_byes(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    count: usize,
) {
    let world = &*world;
    retried(|| async {
        let kept = kept_of(world, &tournament).await;
        let held = competition_held(&competition_of(&kept, &tournament, &competition)?.id).await;
        let byes = held.players.iter().filter(|each| each.bye).count();
        if byes == count {
            Ok(())
        } else {
            Err(format!("{competition} has {byes} byes, not {count}."))
        }
    })
    .await;
}

#[then(regex = r#"^the (first|second|third) player of "([^"]*)" of "([^"]*)" is a bye$"#)]
async fn the_nth_player_is_a_bye(
    world: &mut WebWorld,
    place: String,
    competition: String,
    tournament: String,
) {
    let world = &*world;
    retried(|| async {
        let kept = kept_of(world, &tournament).await;
        let held = competition_held(&competition_of(&kept, &tournament, &competition)?.id).await;
        if held
            .players
            .get(ordinal(&place))
            .is_some_and(|each| each.bye)
        {
            Ok(())
        } else {
            Err(format!("The {place} player is not a bye."))
        }
    })
    .await;
}

/// A game of a competition, by the names of those who played it, and its scores as they were
/// kept.
#[derive(Debug)]
pub(super) struct GameBetween {
    winner: Option<String>,
    loser: Option<String>,
    scores: String,
}

// The games of a competition, by the names of those who played them: a player entered in it, or
// in a test, which has nobody entered, a player of a team.
async fn games_between(
    world: &WebWorld,
    competition: &str,
    tournament: &str,
) -> Found<Vec<GameBetween>> {
    let kept = kept_of(world, tournament).await;
    let held = competition_held(&competition_of(&kept, tournament, competition)?.id).await;
    let name_of = |id: &str| -> Option<String> {
        let entered = held
            .players
            .iter()
            .find(|each| each.id == id)
            .map(|each| each.tournament_player.as_str());
        kept.players
            .iter()
            .find(|player| Some(player.id.as_str()) == entered)
            .map(|player| player.name.clone())
            .or_else(|| {
                kept.teams
                    .iter()
                    .flat_map(|team| &team.players)
                    .find(|player| player.id == id)
                    .map(|player| player.name.clone())
            })
    };
    Ok(held
        .games
        .iter()
        .map(|game| GameBetween {
            winner: name_of(&game.winner),
            loser: name_of(&game.loser),
            scores: format!("{} to {}", game.winner_written, game.loser_written),
        })
        .collect())
}

#[then(expr = "{string} of {string} has no scores")]
async fn has_no_scores(world: &mut WebWorld, competition: String, tournament: String) {
    let world = &*world;
    retried(|| async {
        let games = games_between(world, &competition, &tournament).await?;
        if games.is_empty() {
            Ok(())
        } else {
            Err(format!("{competition} has {games:?}."))
        }
    })
    .await;
}

// Whether the competition has the score of `winner` beating `loser`, kept as written, asked again
// until it is `wanted`.
async fn has_the_score(
    world: &WebWorld,
    competition: &str,
    tournament: &str,
    (winner, loser): (&str, &str),
    (winner_score, loser_score): (&str, &str),
    wanted: bool,
) {
    let scores = format!("{winner_score} to {loser_score}");
    retried(|| async {
        let games = games_between(world, competition, tournament).await?;
        let there = games.iter().any(|game| {
            game.winner.as_deref() == Some(winner)
                && game.loser.as_deref() == Some(loser)
                && game.scores == scores
        });
        if there == wanted {
            Ok(())
        } else {
            Err(format!("{competition} has {games:?}."))
        }
    })
    .await;
}

// What a game is kept as, which in an Advantage competition is the text of its scoring fractions,
// as "83% (5/6)".
#[then(
    regex = r#"^"([^"]*)" of "([^"]*)" has the score of "([^"]*)" beating "([^"]*)" kept as "([^"]*)" to "([^"]*)"$"#
)]
async fn has_the_score_kept_as(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    has_the_score(
        world,
        &competition,
        &tournament,
        (&winner, &loser),
        (&winner_score, &loser_score),
        true,
    )
    .await;
}

#[then(
    regex = r#"^"([^"]*)" of "([^"]*)" has the score of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
async fn has_the_score_of(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    has_the_score(
        world,
        &competition,
        &tournament,
        (&winner, &loser),
        (&winner_score, &loser_score),
        true,
    )
    .await;
}

#[then(
    regex = r#"^"([^"]*)" of "([^"]*)" does not have the score of "([^"]*)" beating "([^"]*)" (\S+) to (\S+)$"#
)]
async fn does_not_have_the_score_of(
    world: &mut WebWorld,
    competition: String,
    tournament: String,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
) {
    has_the_score(
        world,
        &competition,
        &tournament,
        (&winner, &loser),
        (&winner_score, &loser_score),
        false,
    )
    .await;
}
