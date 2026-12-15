//! The steps of `team.feature`, carried out against `src/crates/domain/src/tournaments/team.rs`.
//! Not a harness of cargo's: cucumber reads the feature and calls these, and there are no tests
//! besides (`AI.md` section 1).
use std::str::FromStr;

use croquetscores_domain::text::Slug;
use croquetscores_domain::tournaments::team::{Team, TeamDetails, TeamError, TeamId};
use croquetscores_domain::tournaments::team_player::{TeamPlayer, TeamPlayerDetails, TeamPlayerId};
use croquetscores_domain::tournaments::value_objects::flag::Flag;
use cucumber::{World, given, then, when};
use unicode_normalization::UnicodeNormalization;

#[path = "../support/made_or_refused.rs"]
mod made_or_refused;
#[path = "../support/unescape.rs"]
mod unescape;
use made_or_refused::{Called, MadeOrRefused};
use unescape::unescape;

const A_NAME: &str = "Australia";
const AN_ORDER: f64 = 10_000.0;

/// What a team's tests are called by where the scenario says nothing: the first three letters of
/// its name, in capitals.
fn short_name_for(name: &str) -> String {
    name.chars().take(3).collect::<String>().to_uppercase()
}

/// What a scenario says of a team, and the teams it makes.
#[derive(Debug, Default, World)]
struct Teams {
    team: MadeOrRefused<Team, TeamError>,
    other: Option<Team>,
    same: Option<bool>,
    /// Whether the tournament says the team plays in a test.
    in_a_test: bool,
    // What the scenario says the next team is to be, where it says so one thing at a time.
    to_be_named: Option<String>,
    to_be_known_for_short_as: Option<String>,
    to_fly: Option<String>,
    to_be_in_the_order: Option<f64>,
    /// How many of the team's players the scenario has named by their place.
    players_named: usize,
}

impl Called for Team {
    const CALLED: &'static str = "team";
}

/// What a team is made of, where the scenario says something of it.
#[derive(Default)]
struct Said<'a> {
    name: Option<&'a str>,
    short_name: Option<&'a str>,
    flag: Option<&'a str>,
}

/// The team `id` made of what the scenario said, in `order`, or what refused it.
///
/// # Panics
///
/// Where the domain panics on making the team, which `Team::new` says never happens in practice.
fn make(id: TeamId, said: &Said<'_>, order: f64) -> Result<Team, TeamError> {
    let name = said.name.unwrap_or(A_NAME);
    let short_name = said
        .short_name
        .map_or_else(|| short_name_for(name), str::to_owned);
    Team::new(
        id,
        &TeamDetails {
            name,
            short_name: &short_name,
            flag: said.flag,
        },
        Slug::from_str("a-team").expect("a slug"),
        order,
    )
}

/// A team's details as they are, with what the scenario changes.
fn details_changed<'a>(
    team: &'a Team,
    name: Option<&'a str>,
    short_name: Option<&'a str>,
    flag: Option<&'a str>,
) -> TeamDetails<'a> {
    TeamDetails {
        name: name.unwrap_or_else(|| team.name().as_str()),
        short_name: short_name.unwrap_or_else(|| team.short_name().as_str()),
        flag: flag.or_else(|| team.flag().map(Flag::name)),
    }
}

/// Makes a team called `name`.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says, or a team cannot be
/// called `name`; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a team named {string}")]
fn a_team_named(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world
        .team
        .keep(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

/// Makes a team called `name` and known for short as `short_name`.
///
/// # Panics
///
/// Where `name` or `short_name` has an escape a scenario cannot write, as `unescape` says, or a
/// team cannot be made of them; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a team named {string} known for short as {string}")]
fn a_team_named_known_for_short_as(world: &mut Teams, name: String, short_name: String) {
    let (name, short_name) = (unescape(&name), unescape(&short_name));
    let said = Said {
        name: Some(&name),
        short_name: Some(&short_name),
        ..Said::default()
    };
    world
        .team
        .keep(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

/// Makes a team called `name` in the order `order`.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says, or a team called `name`
/// cannot be in the order `order`; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a team named {string} in the order {int}")]
fn a_team_named_in_the_order(world: &mut Teams, name: String, order: i32) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world
        .team
        .keep(make(TeamId::mint(), &said, f64::from(order)).expect("a team"));
}

/// Makes a team called `name`, and archives it.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says, or a team called `name`
/// cannot be made or archived; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "a team named {string} that is archived")]
fn a_team_named_that_is_archived(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    let team = make(TeamId::mint(), &said, AN_ORDER).expect("a team");
    world
        .team
        .keep(team.archive(false).expect("an archived team"));
}

/// Gives the team a player called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or a
/// team player cannot be called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is one of the team's")]
fn the_player_is_one_of_the_teams(world: &mut Teams, name: String) {
    let player = a_team_player(&name, AN_ORDER, false);
    world.team.keep(world.team.made().with_player(player));
}

/// A team player called `name` in `order`, archived where `archived` says.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says, or a team player cannot
/// be called `name` or be in `order`, or archiving the player is refused.
fn a_team_player(name: &str, order: f64, archived: bool) -> TeamPlayer {
    let player = TeamPlayer::new(
        TeamPlayerId::mint(),
        &TeamPlayerDetails {
            name: &unescape(name),
            world_ranking_name: None,
            world_ranking_player_id: None,
        },
        Slug::from_str("a-player").expect("a slug"),
        order,
    )
    .expect("a team player");
    if archived {
        player.archive(false).expect("an archived player")
    } else {
        player
    }
}

/// Gives the team a player called `name` in the order `order`.
///
/// # Panics
///
/// Where no team was made; or as `a_team_player` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} is one of the team's in the order {int}")]
fn the_player_is_one_of_the_teams_in_the_order(world: &mut Teams, name: String, order: i32) {
    let team = world.team.made();
    let player = a_team_player(&name, f64::from(order), false);
    world.team.keep(team.with_player(player));
}

/// Gives the team an archived player called `name` in the order `order`.
///
/// # Panics
///
/// Where no team was made; or as `a_team_player` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the player {string} who is archived is one of the team's in the order {int}")]
fn the_archived_player_is_one_of_the_teams_in_the_order(
    world: &mut Teams,
    name: String,
    order: i32,
) {
    let team = world.team.made();
    let player = a_team_player(&name, f64::from(order), true);
    world.team.keep(team.with_player(player));
}

/// Makes another team called `name`, known by the team's id.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or a
/// team cannot be called `name`; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another team with the same id named {string}")]
fn another_team_with_the_same_id(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    let id = world.team.made().id().clone();
    world.other = Some(make(id, &said, AN_ORDER).expect("a team"));
}

/// Makes another team called `name`.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says, or a team cannot be
/// called `name`; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "another team named {string}")]
fn another_team_named(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let said = Said {
        name: Some(&name),
        ..Said::default()
    };
    world.other = Some(make(TeamId::mint(), &said, AN_ORDER).expect("a team"));
}

#[given("the tournament says the team is in a test")]
fn the_tournament_says_the_team_is_in_a_test(world: &mut Teams) {
    world.in_a_test = true;
}

#[given("the tournament says the team is in no test")]
fn the_tournament_says_the_team_is_in_no_test(world: &mut Teams) {
    world.in_a_test = false;
}

/// Says the next team made is to be called `name`.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team is to be named {string}")]
fn the_team_is_to_be_named(world: &mut Teams, name: String) {
    world.to_be_named = Some(unescape(&name));
}

/// Says the next team made is to be known for short as `short_name`.
///
/// # Panics
///
/// Where `short_name` has an escape a scenario cannot write, as `unescape` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[given(expr = "the team is to be known for short as {string}")]
fn the_team_is_to_be_known_for_short_as(world: &mut Teams, short_name: String) {
    world.to_be_known_for_short_as = Some(unescape(&short_name));
}

#[given(expr = "the team is to fly the flag {string}")]
fn the_team_is_to_fly_the_flag(world: &mut Teams, flag: String) {
    world.to_fly = Some(flag);
}

#[given(expr = "the team is to be in the order {float}")]
fn the_team_is_to_be_in_the_order(world: &mut Teams, order: f64) {
    world.to_be_in_the_order = Some(order);
}

/// Makes the team the scenario said it is to be, keeping what refuses it.
///
/// # Panics
///
/// Where the domain panics on making the team, as `make` says.
#[when("the team is made")]
fn the_team_is_made(world: &mut Teams) {
    let said = Said {
        name: world.to_be_named.as_deref(),
        short_name: world.to_be_known_for_short_as.as_deref(),
        flag: world.to_fly.as_deref(),
    };
    let made = make(
        TeamId::mint(),
        &said,
        world.to_be_in_the_order.unwrap_or(AN_ORDER),
    );
    world.team.try_to_make(made);
}

/// Makes a team called `name`, keeping what refuses it.
///
/// # Panics
///
/// Where `name` has an escape a scenario cannot write, as `unescape` says; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a team named {string} is made")]
fn a_team_named_is_made(world: &mut Teams, name: String) {
    let name = unescape(&name);
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.team.try_to_make(made);
}

/// Makes a team known for short as `short_name`, keeping what refuses it.
///
/// # Panics
///
/// Where `short_name` has an escape a scenario cannot write, as `unescape` says; or as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a team known for short as {string} is made")]
fn a_team_known_for_short_as_is_made(world: &mut Teams, short_name: String) {
    let short_name = unescape(&short_name);
    let made = make(
        TeamId::mint(),
        &Said {
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.team.try_to_make(made);
}

/// Makes a team called `name` and known for short as `short_name`, keeping what refuses it.
///
/// # Panics
///
/// Where `name` or `short_name` has an escape a scenario cannot write, as `unescape` says; or as
/// `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a team named {string} known for short as {string} is made")]
fn a_team_named_known_for_short_as_is_made(world: &mut Teams, name: String, short_name: String) {
    let (name, short_name) = (unescape(&name), unescape(&short_name));
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.team.try_to_make(made);
}

// Each accent typed after its letter, which is how some keyboards type it.
/// Makes a team called `name` and known for short as `short_name`, with each accent typed after its
/// letter, keeping what refuses it.
///
/// # Panics
///
/// Where `name` or `short_name` has an escape a scenario cannot write, as `unescape` says; or as
/// `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(
    expr = "a team named {string} known for short as {string} is made with each accent typed after its letter"
)]
fn a_team_is_made_with_each_accent_typed_after_its_letter(
    world: &mut Teams,
    name: String,
    short_name: String,
) {
    let name: String = unescape(&name).nfd().collect();
    let short_name: String = unescape(&short_name).nfd().collect();
    let made = make(
        TeamId::mint(),
        &Said {
            name: Some(&name),
            short_name: Some(&short_name),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.team.try_to_make(made);
}

/// Makes a team flying the flag `flag`, keeping what refuses it.
///
/// # Panics
///
/// Where the domain panics on making the team, as `make` says.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "a team flying the flag {string} is made")]
fn a_team_flying_the_flag_is_made(world: &mut Teams, flag: String) {
    let made = make(
        TeamId::mint(),
        &Said {
            flag: Some(&flag),
            ..Said::default()
        },
        AN_ORDER,
    );
    world.team.try_to_make(made);
}

/// Makes a team flying no flag, keeping what refuses it.
///
/// # Panics
///
/// Where the domain panics on making the team, as `make` says.
#[when("a team flying no flag is made")]
fn a_team_flying_no_flag_is_made(world: &mut Teams) {
    let made = make(TeamId::mint(), &Said::default(), AN_ORDER);
    world.team.try_to_make(made);
}

/// Makes a team in the order `order`, keeping what refuses it.
///
/// # Panics
///
/// Where the domain panics on making the team, as `make` says.
#[when(expr = "a team in the order {float} is made")]
fn a_team_in_the_order_is_made(world: &mut Teams, order: f64) {
    let made = make(TeamId::mint(), &Said::default(), order);
    world.team.try_to_make(made);
}

/// The team's player, said again with another name, as the tournament gives a team a player that
/// was changed.
///
/// # Panics
///
/// Where no team was made, `name` or `renamed` has an escape a scenario cannot write, as `unescape`
/// says, the team has no player called `name`, or a team player cannot be called `renamed`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team's player {string} is given the name {string}")]
fn the_teams_player_is_given_the_name(world: &mut Teams, name: String, renamed: String) {
    let team = world.team.made();
    let name = unescape(&name);
    let player = team
        .players()
        .into_iter()
        .find(|player| player.name().as_str() == name)
        .expect("the team has no such player");
    let changed = player
        .update(&TeamPlayerDetails {
            name: &unescape(&renamed),
            world_ranking_name: None,
            world_ranking_player_id: None,
        })
        .expect("an updated player");
    world.team.keep(team.with_player(changed));
}

/// Gives the team the order `order`, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made.
#[when(expr = "the team is given the order {int}")]
fn the_team_is_given_the_order(world: &mut Teams, order: i32) {
    world
        .team
        .try_to_change(|team| team.with_order(f64::from(order)));
}

/// Updates the team to be called `name`, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made, or `name` has an escape a scenario cannot write, as `unescape` says; or
/// where the domain panics on updating the team, which `Team::update` says never happens in
/// practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team is updated to be called {string}")]
fn the_team_is_updated_to_be_called(world: &mut Teams, name: String) {
    let name = unescape(&name);
    world
        .team
        .try_to_change(|team| team.update(&details_changed(team, Some(&name), None, None)));
}

/// Updates the team to be known for short as `short_name`, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made, or `short_name` has an escape a scenario cannot write, as `unescape`
/// says; or where the domain panics on updating the team, which `Team::update` says never happens
/// in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team is updated to be known for short as {string}")]
fn the_team_is_updated_to_be_known_for_short_as(world: &mut Teams, short_name: String) {
    let short_name = unescape(&short_name);
    world
        .team
        .try_to_change(|team| team.update(&details_changed(team, None, Some(&short_name), None)));
}

/// Updates the team to fly the flag `flag`, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made; or where the domain panics on updating the team, which `Team::update`
/// says never happens in practice.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[when(expr = "the team is updated to fly the flag {string}")]
fn the_team_is_updated_to_fly_the_flag(world: &mut Teams, flag: String) {
    world
        .team
        .try_to_change(|team| team.update(&details_changed(team, None, None, Some(&flag))));
}

/// Archives the team, as the tournament would, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made.
#[when("the tournament archives the team")]
fn the_tournament_archives_the_team(world: &mut Teams) {
    let in_a_test = world.in_a_test;
    world.team.try_to_change(|team| team.archive(in_a_test));
}

/// Restores the team, as the tournament would.
///
/// # Panics
///
/// Where no team was made.
#[when("the tournament restores the team")]
fn the_tournament_restores_the_team(world: &mut Teams) {
    world.team.try_to_change(|team| Ok(team.restore()));
}

/// Asks whether the team can be moved, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made.
#[when("the tournament asks whether the team can be moved")]
fn the_tournament_asks_whether_the_team_can_be_moved(world: &mut Teams) {
    world
        .team
        .try_to_change(|team| team.ensure_movable().map(|()| team.clone()));
}

/// Asks whether the team's players can be changed, keeping what refuses it.
///
/// # Panics
///
/// Where no team was made.
#[when("the tournament asks whether the team's players can be changed")]
fn the_tournament_asks_whether_the_teams_players_can_be_changed(world: &mut Teams) {
    world
        .team
        .try_to_change(|team| team.ensure_in_use().map(|()| team.clone()));
}

/// Compares the team with the other team.
///
/// # Panics
///
/// Where no team or no other team was made.
#[when("the teams are compared")]
fn the_teams_are_compared(world: &mut Teams) {
    let other = world.other.as_ref().expect("no other team was made");
    world.same = Some(world.team.made() == other);
}

/// Checks the team is called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or the
/// team is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's name is {string}")]
fn the_teams_name_is(world: &mut Teams, name: String) {
    assert_eq!(world.team.made().name().as_str(), unescape(&name));
}

/// Checks the team is known for short as `short_name`.
///
/// # Panics
///
/// Where no team was made, `short_name` has an escape a scenario cannot write, as `unescape` says,
/// or the team is not known for short as `short_name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's short name is {string}")]
fn the_teams_short_name_is(world: &mut Teams, short_name: String) {
    assert_eq!(
        world.team.made().short_name().as_str(),
        unescape(&short_name)
    );
}

/// Checks the team flies the flag `flag`.
///
/// # Panics
///
/// Where no team was made, or the team does not fly the flag `flag`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team flies the flag {string}")]
fn the_team_flies_the_flag(world: &mut Teams, flag: String) {
    assert_eq!(
        world.team.made().flag().map(Flag::name),
        Some(flag.as_str())
    );
}

/// Checks the team flies no flag.
///
/// # Panics
///
/// Where no team was made, or the team flies a flag.
#[then("the team flies no flag")]
fn the_team_flies_no_flag(world: &mut Teams) {
    assert!(world.team.made().flag().is_none());
}

/// Checks the team has no players.
///
/// # Panics
///
/// Where no team was made, or the team has a player.
#[expect(
    clippy::assert_is_empty,
    reason = "assert_eq! would print another message when the step fails, which is behaviour"
)]
#[then("the team has no players")]
fn the_team_has_no_players(world: &mut Teams) {
    assert!(world.team.made().players().is_empty());
}

/// Checks the team has a player called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or the
/// team has no player called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team has the player {string}")]
fn the_team_has_the_player(world: &mut Teams, name: String) {
    let names: Vec<String> = world
        .team
        .made()
        .players()
        .iter()
        .map(|player| player.name().to_string())
        .collect();
    assert!(names.contains(&unescape(&name)), "it has {names:?}");
}

/// Checks the team's player at `place`, where the first is at 0, is called `name`, and notes that
/// the scenario has named the players up to it.
///
/// # Panics
///
/// Where no team was made, or the team has no player at `place`, or that player is not called
/// `name`.
fn player_at(world: &mut Teams, place: usize, name: &str) {
    let players = world.team.made().players();
    let found = players.get(place).map(|player| player.name().to_string());
    assert_eq!(found.as_deref(), Some(name));
    world.players_named = place + 1;
}

/// Checks the team's first player is called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or the
/// team's first player is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's first player is {string}")]
fn the_teams_first_player_is(world: &mut Teams, name: String) {
    player_at(world, 0, &unescape(&name));
}

/// Checks the team's second player is called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or the
/// team's second player is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's second player is {string}")]
fn the_teams_second_player_is(world: &mut Teams, name: String) {
    player_at(world, 1, &unescape(&name));
}

/// Checks the team's third player is called `name`.
///
/// # Panics
///
/// Where no team was made, `name` has an escape a scenario cannot write, as `unescape` says, or the
/// team's third player is not called `name`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's third player is {string}")]
fn the_teams_third_player_is(world: &mut Teams, name: String) {
    player_at(world, 2, &unescape(&name));
}

/// Checks the team has no players beyond those the scenario has named by their place.
///
/// # Panics
///
/// Where no team was made, or the team has more players than the scenario has named.
#[then("there are no more players")]
fn there_are_no_more_players(world: &mut Teams) {
    assert_eq!(world.team.made().players().len(), world.players_named);
}

/// Checks the team is found at `slug`.
///
/// # Panics
///
/// Where no team was made, or the team is not found at `slug`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "the team's slug is {string}")]
fn the_teams_slug_is(world: &mut Teams, slug: String) {
    assert_eq!(world.team.made().slug().as_str(), slug);
}

/// Checks the team is archived.
///
/// # Panics
///
/// Where no team was made, or the team is not archived.
#[then("the team is archived")]
fn the_team_is_archived(world: &mut Teams) {
    assert!(world.team.made().archived());
}

/// Checks the team is not archived.
///
/// # Panics
///
/// Where no team was made, or the team is archived.
#[then("the team is not archived")]
fn the_team_is_not_archived(world: &mut Teams) {
    assert!(!world.team.made().archived());
}

/// Checks the team is in the order `order`.
///
/// # Panics
///
/// Where no team was made, or the team is in another order.
#[then(expr = "the team's order is {int}")]
fn the_teams_order_is(world: &mut Teams, order: i64) {
    assert_eq!(world.team.made().order(), order);
}

/// Checks the team is as it was before it was changed.
///
/// # Panics
///
/// Where the team was not changed, or it is not as it was before.
#[then("the team is the same team it was")]
fn the_team_is_the_same_team_it_was(world: &mut Teams) {
    let before = world.team.before().expect("the team was not changed");
    assert_eq!(world.team.made(), before);
}

/// Checks the teams compared are the same team.
///
/// # Panics
///
/// Where the teams were not compared, or they are different teams.
#[then("they are the same team")]
fn they_are_the_same_team(world: &mut Teams) {
    assert_eq!(world.same, Some(true));
}

/// Checks the teams compared are different teams.
///
/// # Panics
///
/// Where the teams were not compared, or they are the same team.
#[then("they are different teams")]
fn they_are_different_teams(world: &mut Teams) {
    assert_eq!(world.same, Some(false));
}

/// Checks nothing was refused.
///
/// # Panics
///
/// Where something was refused.
#[then("it is not refused")]
fn it_is_not_refused(world: &mut Teams) {
    assert_eq!(world.team.refusal(), None);
}

/// Checks what was asked was refused for breaking the rule `code`.
///
/// # Panics
///
/// Where nothing was refused, or it was refused for breaking a rule other than `code`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "cucumber hands a step what it captured by value"
)]
#[then(expr = "it is refused for breaking {string}")]
fn it_is_refused_for_breaking(world: &mut Teams, code: String) {
    let refusal = world.team.refusal().expect("it was not refused");
    assert_eq!(refusal.code(), code);
}

fn main() {
    // Run to the end and say what happened, and fail when a step has no
    // definition, since a scenario that quietly did nothing would read as one
    // that passed.
    futures::executor::block_on(Teams::cucumber().fail_on_skipped().run_and_exit(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../specs/domain/tournaments/team.feature"
    )));
}
