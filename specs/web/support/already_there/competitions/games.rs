//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: the games played, withdrawn and archived.

use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::json;

use super::{competition_id, entered_id, held, made, made_id, tournament_of, within};

// A game played before the scenario's own steps, entered as the tournament's manager, who created
// it. An Advantage game, said as the hoops each side made "of" its target.
#[given(
    regex = r#"^"([^"]*)" has beaten "([^"]*)" (\S+) of (\S+) to (\S+) of (\S+) in "([^"]*)" of "([^"]*)"$"#
)]
#[expect(clippy::too_many_arguments, reason = "a step takes each thing it says")]
async fn has_beaten_of_to_of_in_of(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_hoops: String,
    winner_target: String,
    loser_hoops: String,
    loser_target: String,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament);
    let body = json!({
        "manager": found.manager,
        "tournament": found.id,
        "competition": competition_id(world, &tournament, &competition),
        "winner": entered_id(world, &tournament, &competition, &winner),
        "winnerHoops": winner_hoops,
        "winnerTarget": winner_target,
        "loser": entered_id(world, &tournament, &competition, &loser),
        "loserHoops": loser_hoops,
        "loserTarget": loser_target,
    });
    let id = made_id("add the game", "/competitions/games", body).await;
    world.games.insert(
        within(
            &within(&tournament, &competition),
            &format!("{winner}>{loser}"),
        ),
        id,
    );
}

#[given(regex = r#"^"([^"]*)" has beaten "([^"]*)" (\S+) to (\S+) in "([^"]*)" of "([^"]*)"$"#)]
async fn has_beaten_to_in_of(
    world: &mut WebWorld,
    winner: String,
    loser: String,
    winner_score: String,
    loser_score: String,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament);
    let body = json!({
        "manager": found.manager,
        "tournament": found.id,
        "competition": competition_id(world, &tournament, &competition),
        "winner": entered_id(world, &tournament, &competition, &winner),
        "winnerScore": winner_score,
        "loser": entered_id(world, &tournament, &competition, &loser),
        "loserScore": loser_score,
    });
    let id = made_id("add the game", "/competitions/games", body).await;
    world.games.insert(
        within(
            &within(&tournament, &competition),
            &format!("{winner}>{loser}"),
        ),
        id,
    );
}

fn game_of(
    world: &WebWorld,
    tournament: &str,
    competition: &str,
    winner: &str,
    loser: &str,
) -> String {
    held(
        &world.games,
        &within(
            &within(tournament, competition),
            &format!("{winner}>{loser}"),
        ),
        &format!("game of {winner} beating {loser}"),
    )
}

#[given(
    expr = "{string} has withdrawn the score of {string} beating {string} in {string} of {string}"
)]
async fn has_withdrawn_the_score_of_beating_in_of(
    world: &mut WebWorld,
    manager: String,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "game": game_of(world, &tournament, &competition, &winner, &loser),
    });
    made("withdraw the score", "/competitions/games/withdraw", body).await;
}

#[given(
    expr = "{string} has archived the score of {string} beating {string} in {string} of {string}"
)]
async fn has_archived_the_score_of_beating_in_of(
    world: &mut WebWorld,
    manager: String,
    winner: String,
    loser: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "game": game_of(world, &tournament, &competition, &winner, &loser),
    });
    made("archive the score", "/competitions/games/archive", body).await;
}
