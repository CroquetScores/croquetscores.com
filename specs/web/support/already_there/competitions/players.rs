//! The competitions, players and games a scenario says are already there, in
//! `support/already_there/competitions.rs`: the players of a tournament and of its competitions.

use super::super::super::world::WebWorld;
use cucumber::given;
use serde_json::json;

use super::{
    competition_id, entered_id, held, made, made_id, object, spread, tournament_of, within,
};

#[given(expr = "{string} has added the player {string} to {string}")]
async fn has_added_the_player_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "player": spread(object(json!({ "name": player })), &world.of_the_next_player),
    });
    let id = made_id("add the player", "/tournaments/players", body).await;
    world.players.insert(within(&tournament, &player), id);
}

#[given(expr = "{string} has entered the player {string} in {string} of {string}")]
async fn has_entered_the_player_in_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": held(
            &world.players,
            &within(&tournament, &player),
            &format!("player called {player} in {tournament}"),
        ),
    });
    let id = made_id("enter the player", "/competitions/players", body).await;
    world
        .entered
        .insert(within(&within(&tournament, &competition), &player), id);
}

#[given(expr = "{string} has withdrawn the player {string} from {string} of {string}")]
async fn has_withdrawn_the_player_from_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": entered_id(world, &tournament, &competition, &player),
    });
    made(
        "withdraw the player",
        "/competitions/players/withdraw",
        body,
    )
    .await;
}

#[given(
    regex = r#"^"([^"]*)" has moved the player "([^"]*)" in "([^"]*)" of "([^"]*)" (up|down)$"#
)]
async fn has_moved_the_player_in_of(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
    direction: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "competition": competition_id(world, &tournament, &competition),
        "player": entered_id(world, &tournament, &competition, &player),
        "direction": direction,
    });
    made("move the player", "/competitions/players/move", body).await;
}

// As many players as a scenario needs to fill a competition, when who they are is beside the
// point: each added to the tournament and entered, as its manager, called "Grid Player A", "Grid
// Player B" and so on.
#[given(expr = "{int} players have been entered in {string} of {string}")]
async fn players_have_been_entered_in_of(
    world: &mut WebWorld,
    count: u8,
    competition: String,
    tournament: String,
) {
    let found = tournament_of(world, &tournament).clone();
    for at in 0..count {
        let name = format!("Grid Player {}", char::from(65 + at));
        let player = made_id(
            "add the player",
            "/tournaments/players",
            json!({
                "manager": found.manager,
                "tournament": found.id,
                "player": { "name": name },
            }),
        )
        .await;
        world
            .players
            .insert(within(&tournament, &name), player.clone());
        let entered = made_id(
            "enter the player",
            "/competitions/players",
            json!({
                "manager": found.manager,
                "tournament": found.id,
                "competition": competition_id(world, &tournament, &competition),
                "player": player,
            }),
        )
        .await;
        world
            .entered
            .insert(within(&within(&tournament, &competition), &name), entered);
    }
}

#[given(expr = "the player is to represent {string}")]
async fn the_player_is_to_represent(world: &mut WebWorld, representing: String) {
    world
        .of_the_next_player
        .insert("representing".to_owned(), json!(representing));
}

#[given(expr = "the player is to fly the flag {string}")]
async fn the_player_is_to_fly_the_flag(world: &mut WebWorld, flag: String) {
    world
        .of_the_next_player
        .insert("flag".to_owned(), json!(flag));
}

#[given(expr = "the player is to have the handicap {string}")]
async fn the_player_is_to_have_the_handicap(world: &mut WebWorld, handicap: String) {
    world
        .of_the_next_player
        .insert("handicap".to_owned(), json!(handicap));
}

fn player_in(world: &WebWorld, tournament: &str, player: &str) -> String {
    held(
        &world.players,
        &within(tournament, player),
        &format!("player called {player} in {tournament}"),
    )
}

#[given(expr = "{string} has archived the player {string} in {string}")]
async fn has_archived_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, &tournament).id,
        "player": player_in(world, &tournament, &player),
    });
    made("archive the player", "/tournaments/players/archive", body).await;
}

async fn world_ranking_name_changed(
    world: &WebWorld,
    manager: &str,
    player: &str,
    tournament: &str,
    name: &str,
) {
    let body = json!({
        "manager": manager,
        "tournament": tournament_of(world, tournament).id,
        "player": player_in(world, tournament, player),
        "name": name,
    });
    made(
        "change the name",
        "/tournaments/players/world-ranking-name",
        body,
    )
    .await;
}

#[given(
    expr = "{string} has changed the world ranking name of the player {string} in {string} to {string}"
)]
async fn has_changed_the_world_ranking_name_of_the_player_in_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    name: String,
) {
    world_ranking_name_changed(world, &manager, &player, &tournament, &name).await;
}

#[given(regex = r#"^(\d+) players are called "([^"]*)" followed by a number in "([^"]*)"$"#)]
async fn players_are_called_followed_by_a_number_in(
    world: &mut WebWorld,
    count: usize,
    name: String,
    of: String,
) {
    let found = tournament_of(world, &of).clone();
    for number in 1..=count {
        let called = format!("{name} {number}");
        let id = made_id(
            "add the player",
            "/tournaments/players",
            json!({
                "manager": "organiser@example.com",
                "tournament": found.id,
                "player": { "name": called },
            }),
        )
        .await;
        world.players.insert(within(&of, &called), id);
    }
}

#[given(expr = "{string} has changed the world ranking name of {string} in {string} to {string}")]
async fn has_changed_the_world_ranking_name_of_in_to(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    name: String,
) {
    world_ranking_name_changed(world, &manager, &player, &tournament, &name).await;
}
