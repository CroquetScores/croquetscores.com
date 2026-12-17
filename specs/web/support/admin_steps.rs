//! What a scenario says the admin's tournaments already hold, done through the site's own control
//! as the manager who is said to have done it, and what it says they hold afterwards, read from
//! what the site tells of them. Who and what is meant is found by the name the scenario gave: a
//! tournament by its name, and everything in it by its name in the tournament, from what the site
//! says the tournament holds, so that what was made through a page is found as well as what was
//! made through the control.
//!
//! What is looked for in what the site says is said as an error rather than a panic where it is
//! looked for again and again ([`retried`]), so that what was made a moment ago through a page is
//! given the time to be kept.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use cucumber::{given, then};
use serde::Deserialize;
use serde_json::{Map, Number, Value, json};

use super::control::{AccountToMake, Method, accounts_for, call, make_account};
use super::kept::{Kept, KeptCompetition, KeptNote, KeptTeam, competition_held, kept_of, notes_of};
use super::ordinals::ordinal;
use super::tournament_page::retried;
use super::tournaments::create_tournament;
use super::world::{MadeTournament, WebWorld};

// What the site is told, and what it answers with the id of, if it does.
async fn told(what: &str, path: &str, body: Value) -> Option<String> {
    #[derive(Deserialize)]
    struct Made {
        id: String,
    }

    let answer = call(Method::Post, path, Some(body)).await;
    assert!(
        answer.status == 201 || answer.status == 200,
        "The site would not {what}: {} {}",
        answer.status,
        answer.body
    );
    (answer.status == 201).then(|| answer.json::<Made>().id)
}

fn tournament_for<'a>(world: &'a WebWorld, name: &str) -> &'a MadeTournament {
    world
        .tournaments
        .get(name)
        .unwrap_or_else(|| panic!("No tournament called {name} was created."))
}

// What a step looks for in what the site says, or what it found wrong.
type Found<T> = Result<T, String>;

fn player_of(kept: &Kept, tournament: &str, name: &str) -> Found<String> {
    kept.players
        .iter()
        .find(|each| each.name == name)
        .map(|found| found.id.clone())
        .ok_or_else(|| format!("{tournament} has no player {name}."))
}

fn competition_of<'a>(kept: &'a Kept, tournament: &str, name: &str) -> Found<&'a KeptCompetition> {
    kept.competitions
        .iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no competition {name}."))
}

fn team_of<'a>(kept: &'a Kept, tournament: &str, name: &str) -> Found<&'a KeptTeam> {
    kept.teams
        .iter()
        .find(|each| each.name == name)
        .ok_or_else(|| format!("{tournament} has no team {name}."))
}

// What was found, where a step that looks once has no use for an error it cannot look again for.
fn surely<T>(found: Found<T>) -> T {
    found.unwrap_or_else(|failure| panic!("{failure}"))
}

/// A tournament's player as a competition holds them, which is another id, and the competition's
/// id.
struct PlayerIn {
    id: String,
    competition: String,
}

async fn player_in(
    world: &WebWorld,
    tournament: &str,
    competition: &str,
    player: &str,
) -> Found<PlayerIn> {
    let kept = kept_of(world, tournament).await;
    let competition_id = competition_of(&kept, tournament, competition)?.id.clone();
    let held = competition_held(&competition_id).await;
    let wanted = player_of(&kept, tournament, player)?;
    let found = held
        .players
        .iter()
        .find(|each| each.tournament_player == wanted)
        .ok_or_else(|| format!("{competition} has no player {player}."))?;
    Ok(PlayerIn {
        id: found.id.clone(),
        competition: competition_id,
    })
}

// A tournament that is there --------------------------------------------------------------------

#[given(
    expr = "{string} has created the tournament {string} starting at {string} in the sport {string}"
)]
async fn has_created_the_tournament_starting_at_in_the_sport(
    world: &mut WebWorld,
    manager: String,
    name: String,
    starts: String,
    sport: String,
) {
    let Value::Object(changes) = json!({ "starts": starts, "finishes": starts, "sport": sport })
    else {
        unreachable!("the changes written as an object")
    };
    create_tournament(world, &manager, &name, None, &changes).await;
}

// A manager or a scorer of a tournament, each told to the control at its own path.
async fn has_made(world: &WebWorld, role: &str, manager: &str, made: &str, tournament: &str) {
    told(
        &format!("make {made} a {role}"),
        &format!("/tournaments/{role}s"),
        json!({
            "manager": manager,
            "tournament": tournament_for(world, tournament).id,
            "emailAddress": made,
        }),
    )
    .await;
}

#[given(expr = "{string} has made {string} a manager of {string}")]
async fn has_made_a_manager_of(
    world: &mut WebWorld,
    manager: String,
    made: String,
    tournament: String,
) {
    has_made(world, "manager", &manager, &made, &tournament).await;
}

#[given(expr = "{string} has made {string} a scorer of {string}")]
async fn has_made_a_scorer_of(
    world: &mut WebWorld,
    manager: String,
    made: String,
    tournament: String,
) {
    has_made(world, "scorer", &manager, &made, &tournament).await;
}

// Its players -----------------------------------------------------------------------------------

#[given(expr = "{string} has renamed the player {string} in {string} to {string}")]
async fn has_renamed_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    renamed: String,
) {
    let kept = kept_of(world, &tournament).await;
    let found = kept
        .players
        .iter()
        .find(|each| each.name == player)
        .unwrap_or_else(|| panic!("{tournament} has no player {player}."));
    // Said again as they are but for the name, since an update says everything.
    told(
        "rename the player",
        "/tournaments/players/update",
        json!({
            "manager": manager,
            "tournament": tournament_for(world, &tournament).id,
            "player": found.id,
            "details": {
                "name": renamed,
                "representing": found.representing,
                "flag": found.flag,
            },
        }),
    )
    .await;
}

#[given(regex = r#"^"([^"]*)" has moved the player "([^"]*)" in "([^"]*)" (up|down)$"#)]
async fn has_moved_the_player_in(
    world: &mut WebWorld,
    manager: String,
    player: String,
    tournament: String,
    direction: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the player",
        "/tournaments/players/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "player": surely(player_of(&kept, &tournament, &player)),
            "direction": direction,
        }),
    )
    .await;
}

#[given(expr = "{string} has paired the players {string} and {string} in {string}")]
async fn has_paired_the_players(
    world: &mut WebWorld,
    manager: String,
    first: String,
    second: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "pair the players",
        "/tournaments/pairs",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "first": surely(player_of(&kept, &tournament, &first)),
            "second": surely(player_of(&kept, &tournament, &second)),
        }),
    )
    .await;
}

// A player of the tournament who represents a club, whatever else they are called. Counted over
// the whole run, so that no two are called the same.
static REPRESENTED: AtomicU32 = AtomicU32::new(0);

#[given(expr = "a player of {string} represents {string}")]
async fn a_player_of_represents(world: &mut WebWorld, tournament: String, representing: String) {
    let represented = REPRESENTED.fetch_add(1, Ordering::SeqCst) + 1;
    // A tournament of somebody else's, which the scenario need say no more of.
    if !world.tournaments.contains_key(&tournament) {
        let organiser = "organiser@example.com";
        if accounts_for(organiser).await == 0 {
            make_account(&AccountToMake {
                email_address: organiser.to_owned(),
                ..AccountToMake::default()
            })
            .await;
        }
        create_tournament(world, organiser, &tournament, None, &Map::new()).await;
    }
    let made = tournament_for(world, &tournament);
    told(
        "add the player",
        "/tournaments/players",
        json!({
            "manager": made.manager,
            "tournament": made.id,
            "player": { "name": format!("Member {represented}"), "representing": representing },
        }),
    )
    .await;
}

#[given(expr = "the player is to have the world ranking name {string}")]
async fn the_player_is_to_have_the_world_ranking_name(world: &mut WebWorld, name: String) {
    world
        .of_the_next_player
        .insert("worldRankingName".to_owned(), json!(name));
}

// Its teams -------------------------------------------------------------------------------------

#[given(expr = "{string} has moved the team {string} in {string} up")]
async fn has_moved_the_team_up(
    world: &mut WebWorld,
    manager: String,
    team: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the team",
        "/tournaments/teams/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "team": surely(team_of(&kept, &tournament, &team)).id,
            "direction": "up",
        }),
    )
    .await;
}

async fn to_team_player(
    world: &WebWorld,
    path: &str,
    manager: &str,
    player: &str,
    team: &str,
    tournament: &str,
    more: Value,
) {
    let kept = kept_of(world, tournament).await;
    let found = surely(team_of(&kept, tournament, team));
    let who = found
        .players
        .iter()
        .find(|each| each.name == player)
        .unwrap_or_else(|| panic!("{team} has no player {player}."));
    let mut body = Map::new();
    body.insert("manager".to_owned(), json!(manager));
    body.insert("tournament".to_owned(), json!(kept.id));
    body.insert("team".to_owned(), json!(found.id));
    body.insert("player".to_owned(), json!(who.id));
    if let Value::Object(more) = more {
        body.extend(more);
    }
    told("change the team's player", path, Value::Object(body)).await;
}

#[given(expr = "{string} has moved the player {string} of the team {string} of {string} up")]
async fn has_moved_the_player_of_the_team_up(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/move",
        &manager,
        &player,
        &team,
        &tournament,
        json!({ "direction": "up" }),
    )
    .await;
}

#[given(expr = "{string} has archived the player {string} of the team {string} of {string}")]
async fn has_archived_the_player_of_the_team(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/archive",
        &manager,
        &player,
        &team,
        &tournament,
        json!({}),
    )
    .await;
}

#[given(
    expr = "{string} has renamed the player {string} of the team {string} of {string} to {string}"
)]
async fn has_renamed_the_player_of_the_team(
    world: &mut WebWorld,
    manager: String,
    player: String,
    team: String,
    tournament: String,
    renamed: String,
) {
    to_team_player(
        world,
        "/tournaments/teams/players/update",
        &manager,
        &player,
        &team,
        &tournament,
        json!({ "details": { "name": renamed } }),
    )
    .await;
}

// Its competitions ------------------------------------------------------------------------------

#[given(expr = "{string} has moved the competition {string} in {string} up")]
async fn has_moved_the_competition_up(
    world: &mut WebWorld,
    manager: String,
    competition: String,
    tournament: String,
) {
    let kept = kept_of(world, &tournament).await;
    told(
        "move the competition",
        "/tournaments/competitions/move",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "competition": surely(competition_of(&kept, &tournament, &competition)).id,
            "direction": "up",
        }),
    )
    .await;
}

#[given(
    expr = "{string} has added the losers knockout {string} to {string} for the losers of the {word} round of {string}"
)]
async fn has_added_the_losers_knockout(
    world: &mut WebWorld,
    manager: String,
    name: String,
    tournament: String,
    round: String,
    from: String,
) {
    let kept = kept_of(world, &tournament).await;
    let id = told(
        "add the losers knockout",
        "/tournaments/losers-knockouts",
        json!({
            "manager": manager,
            "tournament": kept.id,
            "name": name,
            "from": surely(competition_of(&kept, &tournament, &from)).id,
            "round": ordinal(&round),
        }),
    )
    .await
    .expect("The site gave the losers knockout no id.");
    world
        .competitions
        .insert(format!("{tournament}\u{0}{name}"), id);
}

#[given(expr = "{string} has removed the player {string} from {string} of {string}")]
async fn has_removed_the_player_from(
    world: &mut WebWorld,
    manager: String,
    player: String,
    competition: String,
    tournament: String,
) {
    let found = surely(player_in(world, &tournament, &competition, &player).await);
    told(
        "remove the player",
        "/competitions/players/remove",
        json!({
            "manager": manager,
            "tournament": tournament_for(world, &tournament).id,
            "competition": found.competition,
            "player": found.id,
        }),
    )
    .await;
}

// What a competition's players carry forward ----------------------------------------------------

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
    // before it, as a manager who opened the dialog again would keep the six it asks for. Net SF%
    // is kept the same way here, through the test control; the dialog does not send it back yet.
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
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" carries forward (match wins|match losses|game wins|game losses|hoops for|hoops against) of (-?\d+(?:\.\d+)?)$"#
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
    regex = r#"^the player "([^"]*)" in "([^"]*)" of "([^"]*)" carries forward nothing in (match wins|match losses|game wins|game losses|hoops for|hoops against)$"#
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

// What a competition holds ----------------------------------------------------------------------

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
struct GameBetween {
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

// Its manager notes -----------------------------------------------------------------------------

async fn note_called(world: &WebWorld, title: &str, tournament: &str) -> Found<KeptNote> {
    notes_of(world, tournament)
        .await
        .into_iter()
        .find(|each| each.title == title && !each.deleted)
        .ok_or_else(|| format!("{tournament} has no note {title}."))
}

#[then(expr = "{string} has the manager note {string}")]
async fn has_the_manager_note(world: &mut WebWorld, tournament: String, title: String) {
    let world = &*world;
    retried(|| async { note_called(world, &title, &tournament).await.map(|_| ()) }).await;
}

#[then(expr = "{string} has no manager notes")]
async fn has_no_manager_notes(world: &mut WebWorld, tournament: String) {
    let world = &*world;
    retried(|| async {
        let titles: Vec<String> = notes_of(world, &tournament)
            .await
            .into_iter()
            .filter(|each| !each.deleted)
            .map(|each| each.title)
            .collect();
        if titles.is_empty() {
            Ok(())
        } else {
            Err(format!("{tournament} has the notes {titles:?}."))
        }
    })
    .await;
}

#[then(expr = "the manager note {string} of {string} says {string}")]
async fn the_manager_note_says(
    world: &mut WebWorld,
    title: String,
    tournament: String,
    said: String,
) {
    let world = &*world;
    retried(|| async {
        let note = note_called(world, &title, &tournament).await?;
        if note.description.as_deref() == Some(said.as_str()) {
            Ok(())
        } else {
            Err(format!(
                "{title} says {:?}, not {said:?}.",
                note.description
            ))
        }
    })
    .await;
}

#[then(expr = "the manager note {string} of {string} says nothing more")]
async fn the_manager_note_says_nothing_more(
    world: &mut WebWorld,
    title: String,
    tournament: String,
) {
    let world = &*world;
    retried(|| async {
        let note = note_called(world, &title, &tournament).await?;
        match note.description {
            None => Ok(()),
            Some(said) => Err(format!("{title} says {said:?}.")),
        }
    })
    .await;
}

// Whether a player has been withdrawn from a competition, by their name.
async fn withdrawn_from(
    world: &WebWorld,
    player: &str,
    competition: &str,
    tournament: &str,
    withdrawn: bool,
) {
    retried(|| async {
        let kept = kept_of(world, tournament).await;
        let held = competition_held(&competition_of(&kept, tournament, competition)?.id).await;
        let entered = held
            .players
            .iter()
            .find(|each| {
                kept.players
                    .iter()
                    .find(|one| one.id == each.tournament_player)
                    .is_some_and(|one| one.name == player)
            })
            .ok_or_else(|| format!("{player} is not in {competition}."))?;
        if entered.withdrawn == withdrawn {
            Ok(())
        } else {
            Err(format!(
                "{player} is withdrawn: {}, not {withdrawn}.",
                entered.withdrawn
            ))
        }
    })
    .await;
}

#[then(expr = "{string} is withdrawn from {string} of {string}")]
async fn is_withdrawn_from(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    withdrawn_from(world, &player, &competition, &tournament, true).await;
}

#[then(expr = "{string} is not withdrawn from {string} of {string}")]
async fn is_not_withdrawn_from(
    world: &mut WebWorld,
    player: String,
    competition: String,
    tournament: String,
) {
    withdrawn_from(world, &player, &competition, &tournament, false).await;
}
