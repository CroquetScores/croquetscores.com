//! The steps of the tournament's features about its teams, in `support/teams.rs`: what its teams
//! are, and who plays for them.

use cucumber::then;

use super::{Tournaments, position_of, team_player_named};

use super::team_named;

/// Checks that the tournament has the team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has no team called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has the team {string}")]
fn the_tournament_has_the_team(world: &mut Tournaments, name: String) {
    team_named(world.tournament(), &name);
}

/// Checks that the tournament has no team called `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, or it has a team called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament has no team {string}")]
fn the_tournament_has_no_team(world: &mut Tournaments, name: String) {
    assert!(
        world
            .tournament()
            .teams()
            .iter()
            .all(|team| team.name().to_string() != name)
    );
}

/// Checks which of the tournament's teams comes in the place `ordinal` names.
///
/// # Panics
///
/// Where the scenario has no tournament, or the team in that place is not `name` or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's (first|second|third|fourth|fifth) team is "([^"]*)"$"#)]
fn the_tournaments_nth_team_is(world: &mut Tournaments, ordinal: String, name: String) {
    let teams = world.tournament().teams();
    assert_eq!(
        teams
            .get(position_of(&ordinal))
            .map(|team| team.name().to_string()),
        Some(name)
    );
}

/// Checks that the tournament's team `name` is archived, or with `not`, that it is not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is archived
/// where the step says it is not, or not where it says it is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the tournament's team "([^"]*)" is (not )?archived$"#)]
fn the_tournaments_team_is_archived(world: &mut Tournaments, name: String, not: String) {
    assert_eq!(
        team_named(world.tournament(), &name).archived(),
        not.is_empty()
    );
}

/// Checks the short name of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is not known for
/// short as `short`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} is known for short as {string}")]
fn the_tournaments_team_is_known_for_short_as(
    world: &mut Tournaments,
    name: String,
    short: String,
) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .short_name()
            .to_string(),
        short
    );
}

/// Checks the flag of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team flies no flag,
/// or another than `flag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} flies the flag {string}")]
fn the_tournaments_team_flies_the_flag(world: &mut Tournaments, name: String, flag: String) {
    assert_eq!(
        team_named(world.tournament(), &name)
            .flag()
            .map(ToString::to_string),
        Some(flag)
    );
}

/// Checks the slug of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's slug is not
/// `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the slug {string}")]
fn the_tournaments_team_has_the_slug(world: &mut Tournaments, name: String, slug: String) {
    assert_eq!(team_named(world.tournament(), &name).slug().as_str(), slug);
}

/// Checks the order of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's order is not
/// `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the order {int}")]
fn the_tournaments_team_has_the_order(world: &mut Tournaments, name: String, order: i64) {
    assert_eq!(team_named(world.tournament(), &name).order(), order);
}

/// Checks that the tournament's team `name` has no players.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has a player.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then(expr = "the tournament's team {string} has no players")]
fn the_tournaments_team_has_no_players(world: &mut Tournaments, name: String) {
    assert!(team_named(world.tournament(), &name).players().is_empty());
}

/// Checks that the tournament's team `name` has the player `player`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has no player
/// called `player`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} has the player {string}")]
#[then(expr = "the team {string} has the player {string}")]
fn the_team_has_the_player(world: &mut Tournaments, name: String, player: String) {
    team_player_named(&team_named(world.tournament(), &name), &player);
}

/// Checks that the tournament's team `name` has no player called `player`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team has a player
/// called `player`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team {string} has no player {string}")]
fn the_team_has_no_player(world: &mut Tournaments, name: String, player: String) {
    let team = team_named(world.tournament(), &name);
    assert!(
        team.players()
            .iter()
            .all(|found| found.name().to_string() != player)
    );
}

/// Checks the id of the tournament's team `name`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team is not known by
/// `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the tournament's team {string} is known by {string}")]
fn the_tournaments_team_is_known_by(world: &mut Tournaments, name: String, id: String) {
    assert_eq!(team_named(world.tournament(), &name).id().value(), id);
}

/// Checks the order of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's order is not `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the order (\d+)$"#)]
fn the_player_of_the_team_has_the_order(
    world: &mut Tournaments,
    name: String,
    team: String,
    order: i64,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

/// Checks the slug of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's slug is not `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_player_of_the_team_has_the_slug(
    world: &mut Tournaments,
    name: String,
    team: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}

/// Checks the id of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is not known by `id`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is known by "([^"]*)"$"#)]
fn the_player_of_the_team_is_known_by(
    world: &mut Tournaments,
    name: String,
    team: String,
    id: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).id().value(), id);
}

/// Checks the world ranking name of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player has no world ranking name, or another than `known`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the player "([^"]*)" of the team "([^"]*)" has the world ranking name "([^"]*)"$"#
)]
fn the_player_of_the_team_has_the_world_ranking_name(
    world: &mut Tournaments,
    name: String,
    team: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the player `name` of the team `team` is archived, or with `not`, that they are not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is archived where the step says they are not, or not where it says they
/// are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the player "([^"]*)" of the team "([^"]*)" is (not )?archived$"#)]
fn the_player_of_the_team_is_archived(
    world: &mut Tournaments,
    name: String,
    team: String,
    not: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

/// Checks which of the players of the tournament's team `name` comes in the place `ordinal` names.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `name`, or the team's player in that
/// place is not `player` or there is none.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the (?:tournament's )?team "([^"]*)"'s (first|second|third) player is "([^"]*)"$"#
)]
fn the_teams_nth_player_is(world: &mut Tournaments, name: String, ordinal: String, player: String) {
    let team = team_named(world.tournament(), &name);
    let players = team.players();
    assert_eq!(
        players
            .get(position_of(&ordinal))
            .map(|found| found.name().to_string()),
        Some(player)
    );
}

/// Checks the world ranking name of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player has no world ranking name, or another than `known`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the world ranking name "([^"]*)"$"#)]
fn the_teams_player_has_the_world_ranking_name(
    world: &mut Tournaments,
    team: String,
    name: String,
    known: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name)
            .world_ranking_name()
            .map(ToString::to_string),
        Some(known)
    );
}

/// Checks that the player `name` of the team `team` is tied to the world ranking player `id`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is tied to another world ranking player or to nobody.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(
    regex = r#"^the team "([^"]*)"'s player "([^"]*)" is tied to the world ranking player "([^"]*)"$"#
)]
fn the_teams_player_is_tied_to(world: &mut Tournaments, team: String, name: String, id: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name).world_ranking_player_id(),
        Some(id.as_str())
    );
}

/// Checks that the player `name` of the team `team` is tied to no world ranking player.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is tied to one.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" is tied to no world ranking player$"#)]
fn the_teams_player_is_tied_to_nobody(world: &mut Tournaments, team: String, name: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(
        team_player_named(&team, &name).world_ranking_player_id(),
        None
    );
}

/// Checks that the player `name` of the team `team` is archived, or with `not`, that they are not.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player is archived where the step says they are not, or not where it says they
/// are.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" is (not )?archived$"#)]
fn the_teams_player_is_archived(world: &mut Tournaments, team: String, name: String, not: String) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).archived(), not.is_empty());
}

/// Checks the order of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's order is not `order`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the order (\d+)$"#)]
fn the_teams_player_has_the_order(world: &mut Tournaments, team: String, name: String, order: i64) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).order(), order);
}

/// Checks the slug of the player `name` of the team `team`.
///
/// # Panics
///
/// Where the scenario has no tournament, it has no team called `team` or the team no player called
/// `name`, or the player's slug is not `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(regex = r#"^the team "([^"]*)"'s player "([^"]*)" has the slug "([^"]*)"$"#)]
fn the_teams_player_has_the_slug(
    world: &mut Tournaments,
    team: String,
    name: String,
    slug: String,
) {
    let team = team_named(world.tournament(), &team);
    assert_eq!(team_player_named(&team, &name).slug().as_str(), slug);
}
